use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chromiumoxide::cdp::browser_protocol::dom::SetFileInputFilesParams;
use chromiumoxide::cdp::browser_protocol::page::CaptureScreenshotParams;
use chromiumoxide::cdp::js_protocol::runtime::EvaluateParams;
use chromiumoxide::{Browser, Page};
use futures::StreamExt;
use rand::Rng;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::config::Config;

const BROWSER_CANDIDATES: &[&str] = &[
    r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
    r"C:\Program Files (x86)\BraveSoftware\Brave-Browser\Application\brave.exe",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Opera\Opera GX\launcher.exe",
    r"C:\Program Files (x86)\Opera\Opera GX\launcher.exe",
    r"C:\Program Files\Chromium\Application\chrome.exe",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
    "/usr/bin/microsoft-edge",
];

/// Nome legível de cada browser conhecido (para a UI listar escolhas).
pub fn browser_name(exe: &str) -> &'static str {
    let lower = exe.to_lowercase();
    if lower.contains("operagx") || lower.contains("opera") {
        "Opera"
    } else if lower.contains("brave") {
        "Brave"
    } else if lower.contains("msedge") || lower.contains("edge") {
        "Edge"
    } else if lower.contains("chrome") {
        "Chrome"
    } else {
        "Chromium"
    }
}

/// `Command` para lançar ferramentas de consola sem janela: numa app GUI sem
/// consola própria, o Windows aloca um conhost novo por cada child de
/// subsystem de consola — `reg` (deteção de browser) e `taskkill` (takeover)
/// são, verificado no cabeçalho PE; eram as janelas de terminal do dono. O
/// ajudante cobre todos os launches (o exe do browser é GUI e não abre
/// consola, mas um launcher pode ser diferente). `CREATE_NO_WINDOW` esconde a
/// consola do child e stdin fica nulo (nenhuma destas ferramentas lê do
/// stdin); stdout/stderr ficam ao critério de cada call site — os `reg`
/// capturam com `.output()` (um `Stdio::null()` explícito descartaria essa
/// captura), e os que não capturam nullam-nos. Fora do Windows é um launch
/// normal.
#[cfg(windows)]
fn no_window(program: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = std::process::Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.stdin(std::process::Stdio::null());
    cmd
}

#[cfg(not(windows))]
fn no_window(program: &str) -> std::process::Command {
    std::process::Command::new(program)
}

/// Browsers instalados, por ordem de preferência (para o utilizador escolher).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct BrowserInfo {
    pub name: &'static str,
    pub path: String,
}

/// Acrescenta o executável à lista se ainda não estiver lá.
fn push_unique(out: &mut Vec<BrowserInfo>, exe: String) {
    if !out.iter().any(|b| b.path.eq_ignore_ascii_case(&exe)) {
        let name = browser_name(&exe);
        out.push(BrowserInfo { name, path: exe });
    }
}

pub fn detect_browsers() -> Vec<BrowserInfo> {
    let mut out: Vec<BrowserInfo> = Vec::new();
    // Browser predefinido do Windows primeiro (exe real, qualquer caminho).
    if let Some(progid) = windows_url_progid() {
        if let Some(exe) = exe_from_progid_command(&progid) {
            push_unique(&mut out, exe);
        }
    }
    // Opera GX em localização dinâmica (fora dos caminhos padrão).
    if let Some(exe) = find_opera_gx() {
        push_unique(&mut out, exe);
    }
    for candidate in BROWSER_CANDIDATES {
        if Path::new(candidate).exists() {
            push_unique(&mut out, (*candidate).to_string());
        }
    }
    out
}

/// Nome amigável do browser predefinido do utilizador (Windows), ou `None`.
pub fn default_browser_name() -> Option<String> {
    let progid = windows_url_progid()?;
    exe_from_progid_command(&progid)
        .or_else(find_opera_gx)
        .map(|exe| browser_name(&exe).to_string())
}

/// Extrai o caminho do executável do comando de abertura do registry: aceita
/// a linha crua do `reg query ... /ve`
/// (`(Default)    REG_SZ    "C:\...\brave.exe" -- "%1"`) ou só o valor.
fn parse_open_command_value(value: &str) -> Option<String> {
    let command = value.splitn(2, "REG_SZ").nth(1).unwrap_or(value);
    let command = command.trim();
    // Caminho entre aspas: reservado até à aspa de fecho — espaços dentro das
    // quotes são do caminho (ex.: "C:\Program Files\...").
    let exe = if let Some(rest) = command.strip_prefix('"') {
        rest.split('"').next()?
    } else {
        command.split_whitespace().next()?
    };
    if exe.is_empty() || !exe.to_ascii_lowercase().ends_with(".exe") {
        return None;
    }
    Some(exe.to_string())
}

/// Caminho real do executável do browser predefinido: ProgId do Windows →
/// comando de abertura no registry. Cobre instalações fora dos caminhos
/// padrão (ex.: Opera GX em %LOCALAPPDATA%\Programs).
#[cfg(windows)]
fn exe_from_progid_command(progid: &str) -> Option<String> {
    let key = format!(r"HKCR\{progid}\shell\open\command");
    let output = no_window("reg")
        .args(["query", &key, "/ve"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .find(|l| l.contains("REG_SZ"))
        .or_else(|| stdout.lines().find(|l| l.contains("(Default)")))?;
    let exe = parse_open_command_value(line)?;
    Path::new(&exe).exists().then_some(exe)
}

#[cfg(not(windows))]
fn exe_from_progid_command(_progid: &str) -> Option<String> {
    None
}

/// A automação corre sobre CDP (chromiumoxide): só browsers baseados em
/// Chromium podem ser controlados. Firefox e outros são recusados com
/// mensagem clara em vez de substituídos em silêncio.
fn is_chromium_family(exe: &Path) -> bool {
    match exe
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .as_deref()
    {
        Some("brave.exe" | "chrome.exe" | "msedge.exe" | "opera.exe" | "launcher.exe") => true,
        Some(name) if name.contains("chromium") => true,
        _ => false,
    }
}

/// Extrai o ProgId da saída de `reg query ... /v ProgId`.
fn parse_progid_from_reg_output(output: &str) -> Option<String> {
    output
        .lines()
        .find(|line| line.trim_start().starts_with("ProgId"))
        .and_then(|line| line.split_whitespace().last())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// ProgId de associação URL do Windows (`http\UserChoice`), ou `None`.
#[cfg(windows)]
fn windows_url_progid() -> Option<String> {
    let output = no_window("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\http\UserChoice",
            "/v",
            "ProgId",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_progid_from_reg_output(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(not(windows))]
fn windows_url_progid() -> Option<String> {
    None
}

/// Procura o executável do Opera GX numa instalação válida.
/// O Opera GX pode estar em vários caminhos dependendo do modo de instalação.
#[cfg(windows)]
fn find_opera_gx() -> Option<String> {
    use std::env;

    // Procura na pasta LOCALAPPDATA\\Programs\\Opera GX\\\
    let local_app_data = env::var_os("LOCALAPPDATA")?;
    let opera_gx_dir = PathBuf::from(&local_app_data).join("Programs").join("Opera GX");

    // Primeiro verifica se opera.exe está na raiz da pasta Opera GX
    // (instalação mais nova que coloca o executável na raiz)
    if opera_gx_dir.join("opera.exe").exists() {
        return Some(opera_gx_dir.join("opera.exe").to_string_lossy().to_string());
    }

    // Procura por diretórios de versão dentro de Opera GX
    if let Ok(entries) = std::fs::read_dir(&opera_gx_dir) {
        for entry in entries.flatten() {
            let version_path = entry.path();
            // Opera GX tem opera.exe diretamente na pasta de versão
            if let Some(exe) = find_opera_exe_in_path(&version_path) {
                return Some(exe);
            }
        }
    }

    None
}

/// Helper que procura opera.exe num caminho (versão ou subdirectório).
#[cfg(windows)]
fn find_opera_exe_in_path(path: &Path) -> Option<String> {
    // Primeiro verifica se opera.exe está na raiz do caminho
    if path.join("opera.exe").exists() {
        return Some(path.join("opera.exe").to_string_lossy().to_string());
    }

    // Depois verifica subpastas (padrão Chromium com pasta "Application")
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let sub_path = entry.path();
            if sub_path.join("opera.exe").exists() {
                return Some(sub_path.join("opera.exe").to_string_lossy().to_string());
            }
        }
    }

    None
}

#[cfg(not(windows))]
fn find_opera_gx() -> Option<String> {
    None
}

/// Pasta `User Data` raiz de um browser a partir do executável
/// (ex.: `...\Brave-Browser\Application\brave.exe` → `%LOCALAPPDATA%\BraveSoftware\Brave-Browser\User Data`).
/// A raiz é onde o Chromium escreve `DevToolsActivePort`; o perfil
/// (`Default` etc.) entra por `--profile-directory`. O Opera (GX) guarda o
/// perfil em `%APPDATA%` (Roaming), ao contrário dos outros vendors — apontar
/// para `%LOCALAPPDATA%\OPR\...` criava um perfil fantasma sem as sessões do
/// utilizador (o browser do dono abre na verdade em `Opera Software`).
#[cfg(windows)]
fn vendor_user_data_dir(
    local_app_data: &Path,
    roaming_app_data: &Path,
    exe: &Path,
) -> Option<PathBuf> {
    let name = exe.file_name()?.to_string_lossy().to_lowercase();
    let exe_str = exe.to_string_lossy().to_lowercase();

    let vendor = if name == "brave.exe" {
        "BraveSoftware\\Brave-Browser\\User Data"
    } else if name == "msedge.exe" {
        "Microsoft\\Edge\\User Data"
    } else if name == "chrome.exe" {
        if exe_str.contains("\\chromium\\") {
            "Chromium\\User Data"
        } else {
            "Google\\Chrome\\User Data"
        }
    } else if (name == "launcher.exe" || name == "opera.exe")
        && (exe_str.contains("operagx") || exe_str.contains("opera gx"))
    {
        // Opera GX: raiz do User Data em %APPDATA% (Roaming) — `Default` entra
        // em profile_directory. (Antes devolvia `OPR\Opera GX` em
        // %LOCALAPPDATA%, caminho que o Opera GX não usa: a app criava um
        // perfil fantasma sem as sessões do utilizador.)
        return Some(roaming_app_data.join("Opera Software\\Opera GX Stable"));
    } else {
        return None;
    };
    Some(local_app_data.join(vendor))
}

/// Raiz do User Data real do browser detectado (perfil com as sessões).
fn real_user_data_root(exe: &Path) -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from)?;
    vendor_user_data_dir(&local, &roaming, exe)
}

#[cfg(not(windows))]
fn vendor_user_data_dir(
    _local_app_data: &Path,
    _roaming_app_data: &Path,
    _exe: &Path,
) -> Option<PathBuf> {
    None
}

/// Perfil real do browser escolhido (onde vivem as sessões e passwords).
/// Devolve `None` se o browser não tiver perfil conhecido no Windows.
pub fn real_profile_dir(config: &Config) -> Option<PathBuf> {
    let exe = detect_browser(&config.browser_path).ok()?;
    let exe = PathBuf::from(exe);
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    let roaming_app_data = std::env::var_os("APPDATA").map(PathBuf::from)?;
    let user_data = vendor_user_data_dir(&local_app_data, &roaming_app_data, &exe)?;
    let profile_directory = if config.profile_directory.trim().is_empty() {
        "Default"
    } else {
        config.profile_directory.as_str()
    };
    Some(user_data.join(profile_directory))
}


const JS_FILE_INPUT: &str = r#"(() => {
  const scope = Array.from(document.querySelectorAll('dialog[open]')).filter(el => el.offsetWidth || el.offsetHeight).pop() || Array.from(document.querySelectorAll('div[role="dialog"], .jobs-easy-apply-modal')).pop() || document;
  const inputs = Array.from(scope.querySelectorAll('input[type="file"]'));
  return inputs.find(i => !i.files || i.files.length === 0) || null;
})()"#;

const JS_FILE_INPUT_PENDING: &str = r#"(() => {
  const scope = Array.from(document.querySelectorAll('dialog[open]')).filter(el => el.offsetWidth || el.offsetHeight).pop() || Array.from(document.querySelectorAll('div[role="dialog"], .jobs-easy-apply-modal')).pop() || document;
  return Array.from(scope.querySelectorAll('input[type="file"]')).some(i => !i.files || i.files.length === 0);
})()"#;

/// Caminho do browser a usar: config → predefinido do Windows (exe real) →
/// Opera GX dinâmico → lista de candidatos.
///
/// O predefinido do Windows tem prioridade: é o browser do utilizador, com as
/// sessões dele. Se não for Chromium (ex.: Firefox), a automação não é
/// possível — a app diz isso em vez de substituir o browser em silêncio.
pub fn detect_browser(configured: &str) -> Result<String> {
    if !configured.trim().is_empty() {
        if Path::new(configured).exists() {
            return Ok(configured.to_string());
        }
        bail!("browser_path configurado não existe: {configured}");
    }
    if let Some(progid) = windows_url_progid() {
        if let Some(exe) = exe_from_progid_command(&progid) {
            if is_chromium_family(Path::new(&exe)) {
                return Ok(exe);
            }
            let nome = Path::new(&exe)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| exe.clone());
            bail!(
                "o browser predefinido é {nome} ({exe}) e não é baseado em Chromium — \
                 a automação só funciona com Chrome, Edge, Brave ou Opera GX. \
                 Escolhe outro browser em Definições → Dados → Browser."
            );
        }
    }
    if let Some(exe) = find_opera_gx() {
        return Ok(exe);
    }
    for candidate in BROWSER_CANDIDATES {
        if Path::new(candidate).exists() {
            return Ok((*candidate).to_string());
        }
    }
    bail!("Nenhum Chromium (Chrome/Edge/Brave/Opera GX) encontrado. Ajuste browser_path no config.json")
}


/// Verdadeiro se outra instância do browser está a usar o perfil `udd`.
///
/// Um `user-data-dir` só pode ser usado por uma instância de cada vez: quem o
/// detém mantém o `lockfile` da raiz do perfil aberto em exclusivo. Testar essa
/// abertura detecta o conflito *real* (o mesmo perfil); pelo nome do processo
/// não dá — qualquer janela do browser, com outro perfil ou restos de execuções
/// antigas, faria o app recusar arrancar sem que houvesse conflito nenhum.
#[cfg(windows)]
fn profile_in_use(udd: &Path) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{CloseHandle, ERROR_SHARING_VIOLATION, GENERIC_WRITE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_NONE, OPEN_EXISTING,
    };

    let lockfile = udd.join("lockfile");
    if !lockfile.is_file() {
        return false;
    }
    let file = HSTRING::from(lockfile.to_string_lossy().as_ref());
    let handle = unsafe {
        CreateFileW(
            &file,
            GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };
    match handle {
        Ok(handle) => {
            unsafe {
                let _ = CloseHandle(handle);
            }
            false
        }
        // Só a partilha recusada é conflito real. Outras falhas não bloqueiam
        // o arranque: quem decide se o browser arrancou é o port file que a
        // função de lançamento espera.
        Err(error) => error.code().0 as u32 & 0xffff == ERROR_SHARING_VIOLATION.0,
    }
}

#[cfg(not(windows))]
fn profile_in_use(_udd: &Path) -> bool {
    false
}

/// Sessão ativa: browser (do utilizador, perfil real) e a aba que a app usa.
/// A app NUNCA fecha o browser — só as abas que abriu (ADR-19).
pub struct BrowserSession {
    pub browser: Browser,
    pub page: Page,
}

impl BrowserSession {
    /// Fecha apenas a aba da app. O browser é o do utilizador, com as sessões
    /// reais dele, e continua aberto depois da execução.
    pub async fn shutdown(self) {
        let _ = self.page.close().await;
    }
}

/// Estado do browser para o modo launch, antes de correr a automação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserState {
    /// Instância viva com porta de debug (aberta pela app antes): re-anexa.
    Reusable,
    /// Nada aberto: lança como sempre.
    Free,
    /// Browser aberto com o mesmo perfil mas SEM porta de debug: o CDP não
    /// consegue anexar — é preciso reiniciá-lo pela app (takeover, com a
    /// confirmação do utilizador na UI).
    TakeoverRequired,
}

/// Estado do browser antes de um run (preflight da UI).
pub fn browser_state(config: &Config) -> Result<BrowserState> {
    let exe = detect_browser(&config.browser_path)?;
    let udd = real_user_data_root(Path::new(&exe))
        .with_context(|| format!("não sei onde está o perfil de {}", browser_name(&exe)))?;
    if live_debug_instance(&udd).is_some() {
        return Ok(BrowserState::Reusable);
    }
    if profile_in_use(&udd) {
        return Ok(BrowserState::TakeoverRequired);
    }
    Ok(BrowserState::Free)
}

/// PID do processo que detém o lockfile do `udd` (Restart Manager do
/// Windows — é a forma correta de saber quem tem um ficheiro em exclusivo).
#[cfg(windows)]
fn process_holding_profile(udd: &Path) -> Option<u32> {
    use windows::core::{HSTRING, PCWSTR, PWSTR};
    use windows::Win32::System::RestartManager::{
        RmEndSession, RmGetList, RmRegisterResources, RmStartSession, RM_PROCESS_INFO,
    };

    const ERROR_SUCCESS: u32 = 0;
    const ERROR_MORE_DATA: u32 = 234;
    let lockfile = udd.join("lockfile");
    if !lockfile.is_file() {
        return None;
    }
    // Chave de sessão obrigatória (null dá ERROR_BAD_ARGUMENTS nesta build).
    let key: Vec<u16> = "laa-browser-takeover".encode_utf16().chain(std::iter::once(0)).collect();
    let mut session = 0u32;
    let start =
        unsafe { RmStartSession(&mut session, None, PWSTR::from_raw(key.as_ptr() as *mut u16)) };
    if start.0 != ERROR_SUCCESS {
        return None;
    }

    let found = (|| -> Option<u32> {
        let path = HSTRING::from(lockfile.to_string_lossy().as_ref());
        let paths = [PCWSTR(path.as_ptr())];
        if unsafe { RmRegisterResources(session, Some(&paths), None, None) }.0 != ERROR_SUCCESS {
            return None;
        }

        // 1.ª chamada sem buffer: devolve o nº de processos (ERROR_MORE_DATA).
        let mut needed = 0u32;
        let mut size = 0u32;
        let mut reasons = 0u32;
        let first = unsafe { RmGetList(session, &mut needed, &mut size, None, &mut reasons) };
        if first.0 != ERROR_SUCCESS && first.0 != ERROR_MORE_DATA {
            return None;
        }
        if needed == 0 {
            return None;
        }
        let mut infos = vec![RM_PROCESS_INFO::default(); needed as usize];
        let mut size = needed;
        let second = unsafe {
            RmGetList(session, &mut needed, &mut size, Some(infos.as_mut_ptr()), &mut reasons)
        };
        if second.0 != ERROR_SUCCESS {
            return None;
        }
        infos.first().map(|info| info.Process.dwProcessId)
    })();

    unsafe {
        let _ = RmEndSession(session);
    }
    found
}

/// Reinicia o browser para a app poder assumir a sessão (takeover): mata a
/// instância sem porta de debug — a UI só chega aqui após UMA confirmação
/// explícita do utilizador (o dono rejeitou o passo manual "fecha o browser",
/// D-01) — e espera o perfil libertar. O lançamento seguinte reabre o browser
/// com `--restore-last-session`, trazendo as abas do utilizador de volta.
pub fn take_over_browser(config: &Config) -> Result<()> {
    let exe = detect_browser(&config.browser_path)?;
    let udd = real_user_data_root(Path::new(&exe))
        .with_context(|| format!("não sei onde está o perfil de {}", browser_name(&exe)))?;
    if !profile_in_use(&udd) {
        return Ok(()); // nada para assumir
    }

    #[cfg(windows)]
    {
        let pid = process_holding_profile(&udd).context(
            "não encontrei o processo do browser a usar o perfil (Restart Manager)",
        )?;
        let mut taskkill = no_window("taskkill");
        taskkill.stdout(std::process::Stdio::null());
        taskkill.stderr(std::process::Stdio::null());
        taskkill
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .status()
            .context("falha ao executar taskkill")?;
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline && profile_in_use(&udd) {
            std::thread::sleep(Duration::from_millis(300));
        }
        if profile_in_use(&udd) {
            bail!(
                "o perfil {} continua preso 15s depois de encerrar o browser (PID {pid}).",
                udd.display()
            );
        }
        let _ = crate::paths::write_debug_log(
            "browser-takeover.txt",
            &format!("browser reiniciado para modo de automação (PID {pid})"),
        );
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        let _ = udd;
        bail!("o reinício automático do browser só está disponível no Windows")
    }
}

/// Abre (ou re-anexa) o navegador no modo launch e devolve a URL WebSocket
/// de debug.
fn launch_and_discover(config: &Config, locale: &str) -> Result<String> {
    let exe = detect_browser(&config.browser_path)?;
    // Perfil REAL do browser escolhido: o próprio User Data onde vivem as
    // sessões (LinkedIn, Google, …). O perfil dedicado com cópia falhava
    // (snapshot incompleto; Opera GX nem acertava o caminho) e deixava o
    // utilizador sem sessão no arranque — ADR-19.
    let udd = real_user_data_root(Path::new(&exe)).with_context(|| {
        format!(
            "não sei onde está o perfil de {} ({exe})",
            browser_name(&exe)
        )
    })?;
    // Instância persistente: se a app já abriu o browser e ele continua vivo
    // com porta de debug, re-anexa em vez de lançar outra. O utilizador pode
    // ter-nos aberto links à vontade — a sessão vive no perfil real.
    if let Some(ws) = live_debug_instance(&udd) {
        return Ok(ws);
    }
    // Um `user-data-dir` só suporta uma instância: se outra janela já o detém
    // sem porta de debug, o CDP não consegue anexar — a UI trata isto com
    // `browser_state`/`take_over_browser` antes de chegar aqui.
    if profile_in_use(&udd) {
        bail!(
            "o browser está aberto com o perfil {} mas sem porta de automação. \
             Reinicia-o a partir da app (confirma o diálogo) — as abas voltam.",
            udd.display()
        );
    }
    let _ = crate::paths::write_debug_log(
        "browser-profile-real.txt",
        &format!("{exe} → perfil real {}", udd.display()),
    );
    let profile_dir = if config.profile_directory.trim().is_empty() {
        "Default".to_string()
    } else {
        config.profile_directory.clone()
    };

    // Um DevToolsActivePort de uma execução anterior aponta para uma porta
    // morta: apaga-o ANTES de lançar para a espera abaixo só ver o ficheiro
    // novo (apagá-lo depois do spawn podia apagar o ficheiro fresco).
    let port_file = udd.join("DevToolsActivePort");
    let _ = std::fs::remove_file(&port_file);

    // Sem job object e sem guarda do `Child`: o browser lançado é o browser do
    // utilizador e sobrevive ao fim da app (a app nunca o fecha nem o mata).
    // Sem janela/stdout/stderr: o exe do browser é GUI e não abre consola, mas
    // o mesmo ajudante dos `reg`/`taskkill` garante que nenhum launcher
    // faça piscar um terminal.
    let mut launch = no_window(&exe);
    launch.stdout(std::process::Stdio::null());
    launch.stderr(std::process::Stdio::null());
    let _ = launch
        .arg(format!("--user-data-dir={}", udd.display()))
        .arg(format!("--profile-directory={profile_dir}"))
        .arg("--remote-debugging-port=0")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-notifications")
        .arg("--disable-blink-features=AutomationControlled")
        .arg("--window-size=1440,950")
        .arg(format!("--lang={locale}"))
        .arg(format!("--accept-lang={locale}"))
        // Após um takeover (browser morto à força), o Chromium reabre as
        // abas anteriores em vez de as perder.
        .arg("--restore-last-session")
        .arg("about:blank")
        .spawn()
        .context("falha ao iniciar o navegador")?;

    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Ok(content) = std::fs::read_to_string(&port_file) {
            if let Some((port, _)) = parse_devtools_port_file(&content) {
                // Só conta quando o endpoint CDP responde de facto.
                if let Some(ws) = probe_cdp_port(port) {
                    return Ok(ws);
                }
            }
        }
        // O processo lançado pode morrer de imediato com código 0: o Chromium
        // relança-se noutro processo, que é o browser real. Tratar a morte do
        // processo lançado como falha reprovaria o arranque.
        std::thread::sleep(Duration::from_millis(300));
    }

    // Sem porta de debug: alguém took o perfil entretanto, ou o browser não
    // arrancou.
    if profile_in_use(&udd) {
        bail!(
            "o perfil {} ficou nas mãos de outra instância durante o lançamento. \
             Confirma o reinício do browser na app e tenta de novo.",
            udd.display()
        );
    }
    bail!(
        "o navegador não abriu a porta de debug em 30s. \
         Tenta de novo, ou use launch_browser=false com o navegador já aberto em modo debug."
    )
}

/// Conteúdo do `DevToolsActivePort` → (porta, caminho do browser).
fn parse_devtools_port_file(content: &str) -> Option<(u16, String)> {
    let mut lines = content.lines();
    let port = lines.next()?.trim().parse().ok()?;
    let path = lines.next()?.trim();
    if path.is_empty() {
        return None;
    }
    Some((port, path.to_string()))
}

/// Handshake CDP numa porta local: devolve a `webSocketDebuggerUrl` se houver
/// um browser vivo a escutar (instância persistente re-anexável).
///
/// A resposta vem emoldurada por `Content-Length` e o servidor do browser NÃO
/// fecha a ligação (ignora `Connection: close`): ler até ao EOF — como se
/// fazia — nunca acabava e estourava sempre no timeout de 5s, pelo que o
/// probe falhava mesmo com o browser a escutar. Esse falhare fazia a app
/// desistir do browser (o dono via o browser abrir em `about:blank` e a
/// automação nunca arrancar). Lê-se até ao corpo completo, não até ao EOF.
fn probe_cdp_port(port: u16) -> Option<String> {
    use std::io::{Read, Write};
    let addr = format!("127.0.0.1:{port}");
    let mut stream = std::net::TcpStream::connect(&addr).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    stream
        .write_all(
            format!("GET /json/version HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        )
        .ok()?;

    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 2048];
    loop {
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..end]);
            let content_length = head
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
                .and_then(|(_, value)| value.trim().parse::<usize>().ok());
            if let Some(len) = content_length {
                if buf.len() >= end + 4 + len {
                    let body = String::from_utf8_lossy(&buf[end + 4..end + 4 + len]);
                    let v: serde_json::Value = serde_json::from_str(body.trim()).ok()?;
                    return v["webSocketDebuggerUrl"].as_str().map(str::to_string);
                }
            }
        }
        match stream.read(&mut chunk) {
            Ok(0) => break, // ligação fechada: resposta sem Content-Length
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => return None, // timeout: nada a ouvir nesta porta
        }
    }
    // Sem Content-Length a resposta vem até ao fecho da ligação.
    let body = String::from_utf8_lossy(&buf);
    let body = body.split("\r\n\r\n").nth(1)?;
    let v: serde_json::Value = serde_json::from_str(body.trim()).ok()?;
    v["webSocketDebuggerUrl"].as_str().map(str::to_string)
}

/// Instância viva com porta de debug neste `udd` (a app abriu o browser antes
/// e ele continua aberto): porta do `DevToolsActivePort` + handshake CDP.
fn live_debug_instance(udd: &Path) -> Option<String> {
    let content = std::fs::read_to_string(udd.join("DevToolsActivePort")).ok()?;
    let (port, _) = parse_devtools_port_file(&content)?;
    probe_cdp_port(port)
}

/// Descobre a URL WebSocket de um navegador já aberto com --remote-debugging-port.
fn discover_existing(port: u16) -> Result<String> {
    probe_cdp_port(port).with_context(|| {
        format!(
            "nada escutando em 127.0.0.1:{port}. Abra o navegador com --remote-debugging-port={port}"
        )
    })
}

/// Arranca/conecta ao navegador e devolve a sessão completa.
/// `locale` é aplicado via `--lang`/`--accept-lang` quando a app abre o browser.
pub async fn start_browser(config: &Config, locale: &str) -> Result<BrowserSession> {
    let ws_url = if config.launch_browser {
        let launched = launch_and_discover(config, locale);
        if let Err(ref error) = launched {
            crate::paths::write_debug_log("browser-error.txt", &format!("{error:#}"));
        }
        launched?
    } else {
        let found = discover_existing(config.cdp_port);
        if let Err(ref error) = found {
            crate::paths::write_debug_log("browser-error.txt", &format!("{error:#}"));
        }
        found?
    };

    let (browser, mut handler) = Browser::connect(ws_url)
        .await
        .context("conectando ao navegador via CDP")?;

    // O handler precisa ser drenado para o CDP funcionar.
    //
    // Importante: nunca parar no primeiro erro. Um evento CDP desconhecido
    // (ex.: `Page.frameRequestedNavigation`, do Chrome/Brave recente) faz o
    // parser falhar só nessa mensagem; abortar aqui fecharia a ligação toda e a
    // app perdia o controlo do browser (sintoma: "send failed because receiver
    // is gone") enquanto o browser continuava aberto.
    tokio::spawn(async move {
        let mut reported = 0u32;
        while let Some(ev) = handler.next().await {
            if let Err(err) = ev {
                if reported < 5 {
                    reported += 1;
                    eprintln!("aviso CDP (evento ignorado): {err}");
                }
            }
        }
    });

    let page = browser
        .new_page("about:blank")
        .await
        .context("abrindo aba")?;
    Ok(BrowserSession { browser, page })
}

/// `true` se a ligação CDP ao navegador ainda responde.
pub async fn is_alive(browser: &Browser) -> bool {
    matches!(
        tokio::time::timeout(Duration::from_secs(3), browser.version()).await,
        Ok(Ok(_))
    )
}

/// Avalia uma expressão JS e devolve o resultado como JSON.
pub async fn eval(page: &Page, js: &str) -> Result<serde_json::Value> {
    let res = page.evaluate(js).await.context("falha ao avaliar JS")?;
    Ok(res
        .into_value::<serde_json::Value>()
        .unwrap_or(serde_json::Value::Null))
}

/// Espera (polling) até a expressão JS virar true, ou estoura o timeout.
pub async fn wait_for(page: &Page, js_expr: &str, timeout: Duration) -> Result<bool> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        let v = eval(page, js_expr).await?;
        if v.as_bool().unwrap_or(false) {
            return Ok(true);
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    Ok(false)
}

/// Pausa aleatória — simula ritmo humano e reduz risco de detecção.
pub async fn sleep_rand(min_ms: u64, max_ms: u64) {
    let min = min_ms.min(max_ms);
    let max = max_ms.max(min_ms);
    let ms = rand::thread_rng().gen_range(min..=max);
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

/// `true` se o modal atual tem um input de ficheiro ainda vazio.
pub async fn file_input_pending(page: &Page) -> Result<bool> {
    Ok(eval(page, JS_FILE_INPUT_PENDING)
        .await?
        .as_bool()
        .unwrap_or(false))
}

/// Anexa um ficheiro a um `input[type=file]` via CDP (`DOM.setFileInputFiles`).
///
/// Atribuir `input.value = path` em JavaScript não funciona por segurança do
/// browser; esta é a forma correta e faz o LinkedIn tratar o upload como real.
pub async fn attach_file(page: &Page, path: &Path) -> Result<bool> {
    if !path.is_file() {
        bail!("ficheiro não encontrado: {}", path.display());
    }
    let absolute = std::path::absolute(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string();

    let params = EvaluateParams::builder()
        .expression(JS_FILE_INPUT)
        .return_by_value(false)
        .await_promise(false)
        .build()
        .map_err(|e| anyhow::anyhow!("parâmetros CDP inválidos: {e}"))?;

    let result = page
        .evaluate_expression(params)
        .await
        .context("procurando input[type=file]")?;

    let Some(object_id) = result.object().object_id.clone() else {
        return Ok(false);
    };

    let mut params = SetFileInputFilesParams::new(vec![absolute]);
    params.object_id = Some(object_id);
    page.execute(params)
        .await
        .context("DOM.setFileInputFiles falhou")?;

    // Alguns componentes React só reagem ao evento `change` explícito.
    let _ = eval(
        page,
        r#"(() => {
          const scope = Array.from(document.querySelectorAll('dialog[open]')).filter(el => el.offsetWidth || el.offsetHeight).pop() || Array.from(document.querySelectorAll('div[role="dialog"], .jobs-easy-apply-modal')).pop() || document;
          const input = scope.querySelector('input[type="file"]');
          if (input) input.dispatchEvent(new Event('change', { bubbles: true }));
          return true;
        })()"#,
    )
    .await;

    Ok(true)
}

/// Clica num botão do DOM usando eventos de rato **reais** (CDP `Input`).
///
/// O LinkedIn ignora `element.click()` disparado por JavaScript: os handlers dos
/// botões da UI nova estão em `mouseup`/`click` de confiança, pelo que só eventos
/// sintetizados pelo browser abrem o modal do Easy Apply.
///
/// A escolha do botão é feita **dentro da página** (o matching é sobre o DOM
/// vivo) e devolve o índice em ordem de documento; o Rust só traduz esse índice
/// no elemento correspondente. Fazer o matching no Rust era instável: ler
/// `innerText` por CDP falha intermitentemente e o botão era descartado.
///
/// `needles` são fragmentos (minúsculos) procurados no texto ou no
/// `aria-label` do botão.
pub async fn click_button(page: &Page, needles: &[&str]) -> Result<bool> {
    let wanted = serde_json::to_string(needles)?;
    let js = format!(
        r#"(() => {{
          const needles = {wanted};
          const visible = (el) => !!(el.offsetWidth || el.offsetHeight || el.getClientRects().length);
          const btns = Array.from(document.querySelectorAll('button'));
          const hit = btns.findIndex(b => {{
            const s = ((b.innerText || '') + ' ' + (b.getAttribute('aria-label') || '')).toLowerCase();
            return needles.some(n => s.includes(n)) && visible(b) && !b.disabled;
          }});
          return hit;
        }})()"#
    );
    let found = eval(page, &js).await?;
    let index = match found.as_i64() {
        Some(i) if i >= 0 => i as usize,
        _ => return Ok(false),
    };

    let elements = page.find_elements("button").await.unwrap_or_default();
    let element = match elements.get(index) {
        Some(element) => element,
        None => return Ok(false),
    };
    match element.click().await {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

pub async fn screenshot(page: &Page, prefix: &str) -> Result<()> {
    let resp = page.execute(CaptureScreenshotParams::default()).await?;
    let data: String = resp.data.clone().into();
    let bytes = STANDARD.decode(data)?;
    let dir = crate::paths::debug_dir();
    std::fs::create_dir_all(&dir)?;
    let name = dir.join(format!(
        "{}-{}.png",
        prefix,
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    ));
    std::fs::write(&name, bytes)?;
    println!("📸 screenshot salvo em {}", name.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Perfil que nunca foi aberto: não tem lockfile, logo não está em uso.
    #[test]
    fn untouched_profile_is_not_in_use() {
        let dir = temp_dir("free");
        assert!(!profile_in_use(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// lockfile aberto em exclusivo (o que o browser faz enquanto corre) =
    /// perfil em uso; depois de fechado, livre outra vez.
    #[test]
    #[cfg(windows)]
    fn locked_profile_is_in_use() {
        use windows::core::HSTRING;
        use windows::Win32::Foundation::{CloseHandle, GENERIC_WRITE};
        use windows::Win32::Storage::FileSystem::{
            CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_NONE, OPEN_ALWAYS,
        };

        let dir = temp_dir("locked");
        let lockfile = dir.join("lockfile");
        std::fs::write(&lockfile, b"").unwrap();

        let file = HSTRING::from(lockfile.to_string_lossy().as_ref());
        let handle = unsafe {
            CreateFileW(
                &file,
                GENERIC_WRITE.0,
                FILE_SHARE_NONE,
                None,
                OPEN_ALWAYS,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
        }
        .expect("abrindo lockfile em exclusivo");
        assert!(profile_in_use(&dir));

        unsafe {
            let _ = CloseHandle(handle);
        }
        assert!(!profile_in_use(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_devtools_port_file() {
        assert_eq!(
            parse_devtools_port_file("12345\n/dev/browser/AAAABBBB\n"),
            Some((12345, "/dev/browser/AAAABBBB".to_string()))
        );
        assert_eq!(parse_devtools_port_file("notaport\n/x\n"), None);
        assert_eq!(parse_devtools_port_file("12345\n"), None);
        assert_eq!(parse_devtools_port_file(""), None);
    }

    /// Instância viva só conta com endpoint CDP de facto: sem ficheiro ou com
    /// porta morta, `None` (o launch segue o caminho normal).
    #[test]
    fn live_debug_instance_needs_live_port() {
        let dir = temp_dir("live-debug");
        assert!(live_debug_instance(&dir).is_none());
        std::fs::write(dir.join("DevToolsActivePort"), "1\n/x\n").unwrap();
        assert!(live_debug_instance(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Handshake CDP contra um servidor falso: devolve a webSocketDebuggerUrl.
    #[test]
    fn probe_cdp_port_reads_fake_endpoint() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                use std::io::{Read, Write};
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf);
                let body =
                    r#"{"Browser":"Brave/136","webSocketDebuggerUrl":"ws://127.0.0.1:9/dev/browser/xyz"}"#;
                let _ = stream.write_all(
                    format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{body}")
                        .as_bytes(),
                );
            }
        });
        assert_eq!(
            probe_cdp_port(port).as_deref(),
            Some("ws://127.0.0.1:9/dev/browser/xyz")
        );
    }

    /// O servidor CDP do browser responde com `Content-Length` e NÃO fecha a
    /// ligação (ignora `Connection: close`): o probe tem de ler o corpo
    /// completo sem esperar pelo EOF — era exatamente isto que estourava no
    /// timeout e fazia a app desistir do browser (dono via `about:blank`).
    #[test]
    fn probe_cdp_port_reads_content_length_without_close() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                use std::io::{Read, Write};
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf);
                let body =
                    r#"{"Browser":"Brave/136","webSocketDebuggerUrl":"ws://127.0.0.1:9/dev/browser/xyz"}"#;
                let _ = stream.write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/json\r\n\r\n{body}",
                        body.len()
                    )
                    .as_bytes(),
                );
                // Ligação mantida aberta (como o browser real): o probe não
                // pode depender do fecho para saber que a resposta acabou.
                std::thread::sleep(Duration::from_secs(3));
            }
        });
        assert_eq!(
            probe_cdp_port(port).as_deref(),
            Some("ws://127.0.0.1:9/dev/browser/xyz")
        );
    }

    /// O Restart Manager devolve o PID de quem detém o lockfile em exclusivo
    /// (aqui, o próprio processo de teste — determinístico).
    #[test]
    #[cfg(windows)]
    fn restart_manager_finds_profile_holder() {
        use windows::core::HSTRING;
        use windows::Win32::Foundation::{CloseHandle, GENERIC_WRITE};
        use windows::Win32::Storage::FileSystem::{
            CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_NONE, OPEN_ALWAYS,
        };

        let dir = temp_dir("rm-holder");
        let lockfile = dir.join("lockfile");
        std::fs::write(&lockfile, b"").unwrap();

        let file = HSTRING::from(lockfile.to_string_lossy().as_ref());
        let handle = unsafe {
            CreateFileW(
                &file,
                GENERIC_WRITE.0,
                FILE_SHARE_NONE,
                None,
                OPEN_ALWAYS,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
        }
        .expect("abrindo lockfile em exclusivo");

        let pid = process_holding_profile(&dir);
        unsafe {
            let _ = CloseHandle(handle);
        }
        assert_eq!(pid, Some(std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("laa-profile-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[cfg(windows)]
    #[test]
    fn vendor_user_data_dir_maps_known_browsers() {
        let local = Path::new(r"C:\Users\u\AppData\Local");
        let roaming = Path::new(r"C:\Users\u\AppData\Roaming");
        let brave = vendor_user_data_dir(
            local,
            roaming,
            Path::new(r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe"),
        )
        .unwrap();
        assert!(brave.ends_with(r"BraveSoftware\Brave-Browser\User Data"));
        let edge = vendor_user_data_dir(
            local,
            roaming,
            Path::new(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
        )
        .unwrap();
        assert!(edge.ends_with(r"Microsoft\Edge\User Data"));
        let chrome = vendor_user_data_dir(
            local,
            roaming,
            Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
        )
        .unwrap();
        assert!(chrome.ends_with(r"Google\Chrome\User Data"));
        // Opera GX: raiz do User Data em %APPDATA% (o Default entra em
        // profile_directory) — não em %LOCALAPPDATA%\OPR.
        let opera = vendor_user_data_dir(
            local,
            roaming,
            Path::new(r"C:\Users\u\AppData\Local\Programs\Opera GX\opera.exe"),
        )
        .unwrap();
        assert_eq!(opera, roaming.join(r"Opera Software\Opera GX Stable"));
        assert!(vendor_user_data_dir(local, roaming, Path::new(r"C:\tools\outro.exe")).is_none());
    }

    #[test]
    fn parses_open_command_value() {
        // Saída típica de `reg query HKCR\<ProgId>\shell\open\command /ve`.
        let line = r#"    (Default)    REG_SZ    "C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe" -- "%1""#;
        assert_eq!(
            parse_open_command_value(line).as_deref(),
            Some(r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe")
        );
        // Opera novo (sem args) e caminhos sem aspas.
        assert_eq!(
            parse_open_command_value(r#"(Default)    REG_SZ    C:\Users\u\opera.exe"#).as_deref(),
            Some(r"C:\Users\u\opera.exe")
        );
        assert_eq!(parse_open_command_value(""), None);
        assert_eq!(parse_open_command_value("   "), None);
    }

    #[test]
    fn chromium_family_recognized() {
        assert!(is_chromium_family(Path::new(
            r"C:\Program Files\BraveSoftware\brave.exe"
        )));
        assert!(is_chromium_family(Path::new(
            r"C:\Program Files\Google\Chrome\Application\chrome.exe"
        )));
        assert!(is_chromium_family(Path::new(
            r"C:\Users\u\AppData\Local\Programs\Opera GX\opera.exe"
        )));
        assert!(is_chromium_family(Path::new(
            r"C:\Users\u\AppData\Local\Programs\Opera GX\launcher.exe"
        )));
        assert!(!is_chromium_family(Path::new(
            r"C:\Program Files\Mozilla Firefox\firefox.exe"
        )));
    }

    #[cfg(windows)]
    #[test]
    fn detect_browser_auto_finds_installed() {
        // Sem browser configurado: predefinido do Windows (exe real) ou
        // candidatos instalados. Tem de devolver um Chromium existente.
        let exe = detect_browser("").expect("nenhum browser encontrado neste PC");
        assert!(Path::new(&exe).exists(), "{exe} não existe");
        assert!(is_chromium_family(Path::new(&exe)));
    }

    #[test]
    fn detects_browsers_with_friendly_names() {
        let found = detect_browsers();
        for info in &found {
            assert!(!info.name.is_empty());
            assert!(Path::new(&info.path).exists());
        }
    }

    #[test]
    fn parses_progid_from_reg_query_output() {
        let output = "\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\http\\UserChoice\n    ProgId    REG_SZ    BraveHTML\n\n";
        assert_eq!(
            parse_progid_from_reg_output(output).as_deref(),
            Some("BraveHTML")
        );
        assert_eq!(parse_progid_from_reg_output("ERROR: Invalid syntax."), None);
    }

    #[test]
    fn browser_name_detects_opera() {
        assert_eq!(browser_name("C:\\Program Files\\Opera\\Launcher.exe"), "Opera");
        assert_eq!(browser_name("C:\\Program Files\\Opera GX\\launcher.exe"), "Opera");
    }
}
