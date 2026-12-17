use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chromiumoxide::cdp::browser_protocol::dom::SetFileInputFilesParams;
use chromiumoxide::cdp::browser_protocol::page::CaptureScreenshotParams;
use chromiumoxide::cdp::js_protocol::runtime::EvaluateParams;
use chromiumoxide::{Browser, Page};
use futures::StreamExt;
use rand::Rng;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

use crate::config::Config;

const BROWSER_CANDIDATES: &[&str] = &[
    r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
    r"C:\Program Files (x86)\BraveSoftware\Brave-Browser\Application\brave.exe",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Chromium\Application\chrome.exe",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
    "/usr/bin/microsoft-edge",
];

/// Nome legível de cada browser conhecido (para a UI listar escolhas).
pub fn browser_name(exe: &str) -> &'static str {
    let lower = exe.to_lowercase();
    if lower.contains("brave") {
        "Brave"
    } else if lower.contains("msedge") || lower.contains("edge") {
        "Edge"
    } else if lower.contains("chrome") {
        "Chrome"
    } else {
        "Chromium"
    }
}

/// Browsers instalados, por ordem de preferência (para o utilizador escolher).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct BrowserInfo {
    pub name: &'static str,
    pub path: String,
}

pub fn detect_browsers() -> Vec<BrowserInfo> {
    let mut out: Vec<BrowserInfo> = Vec::new();
    for candidate in BROWSER_CANDIDATES {
        if Path::new(candidate).exists() {
            let name = browser_name(candidate);
            if !out.iter().any(|b| b.path.eq_ignore_ascii_case(candidate)) {
                out.push(BrowserInfo {
                    name,
                    path: (*candidate).to_string(),
                });
            }
        }
    }
    out
}

/// Pasta `User Data` real de um browser a partir do executável
/// (ex.: `...\Brave-Browser\Application\brave.exe` → `%LOCALAPPDATA%\BraveSoftware\Brave-Browser\User Data`).
#[cfg(windows)]
fn vendor_user_data_dir(local_app_data: &Path, exe: &Path) -> Option<PathBuf> {
    let name = exe.file_name()?.to_string_lossy().to_lowercase();
    let vendor = if name == "brave.exe" {
        r"BraveSoftware\Brave-Browser\User Data"
    } else if name == "msedge.exe" {
        r"Microsoft\Edge\User Data"
    } else if name == "chrome.exe" {
        if exe
            .to_string_lossy()
            .to_lowercase()
            .contains(r"\chromium\")
        {
            r"Chromium\User Data"
        } else {
            r"Google\Chrome\User Data"
        }
    } else {
        return None;
    };
    Some(local_app_data.join(vendor))
}

#[cfg(not(windows))]
fn vendor_user_data_dir(_local_app_data: &Path, _exe: &Path) -> Option<PathBuf> {
    None
}

/// Perfil real do browser escolhido (onde vivem as sessões e passwords).
/// Devolve `None` se o browser não tiver perfil conhecido no Windows.
pub fn real_profile_dir(config: &Config) -> Option<PathBuf> {
    let exe = detect_browser(&config.browser_path).ok()?;
    let exe = PathBuf::from(exe);
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    let user_data = vendor_user_data_dir(&local_app_data, &exe)?;
    let profile_directory = if config.profile_directory.trim().is_empty() {
        "Default"
    } else {
        config.profile_directory.as_str()
    };
    Some(user_data.join(profile_directory))
}

/// Ficheiros/pastas essenciais para preservar login: chave de cifra, cookies,
/// dados de login/autofill e localStorage (a lista que a sonda de sessão validou).
const PROFILE_ESSENTIALS_ROOT: &[&str] = &["Local State"];
const PROFILE_ESSENTIALS: &[&str] = &[
    "Preferences",
    "Secure Preferences",
    "Login Data",
    "Login Data-journal",
    "Web Data",
];
const PROFILE_ESSENTIALS_NETWORK: &[&str] = &[
    "Cookies",
    "Cookies-journal",
    "Cookies-wal",
    "Cookies-shm",
    "Device Bound Sessions",
    "Device Bound Sessions-journal",
    "TransportSecurity",
    "Trust Tokens",
    "Trust Tokens-journal",
];

/// Copia robusta com 3 tentativas (o browser pode manter o ficheiro aberto).
fn robust_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut last = Ok(());
    for attempt in 0..3 {
        match std::fs::copy(from, to) {
            Ok(_) => return Ok(()),
            Err(error) => {
                last = Err(error);
                if attempt < 2 {
                    std::thread::sleep(Duration::from_millis(400));
                }
            }
        }
    }
    last
}

fn copy_dir_all(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let src = entry.path();
        let dst = to.join(entry.file_name());
        if src.is_dir() {
            copy_dir_all(&src, &dst)?;
        } else {
            let _ = robust_copy(&src, &dst);
        }
    }
    Ok(())
}

/// Copia o essencial do perfil real do browser para o perfil dedicado.
/// Devolve quantos ficheiros/pastas foram copiados. Falha se o browser estiver
/// a correr com o perfil real (ficheiros bloqueados) — aí é melhor fechar as
/// janelas e tentar de novo, para não deixar uma cópia incompleta (cookies sem
/// a chave de cifra dariam logout na mesma).
pub fn copy_profile_essentials(src: &Path, dst: &Path) -> Result<usize> {
    let mut copied = 0usize;

    // Raiz do User Data: chave de cifra + preferências do browser.
    let src_root = src.parent().context("perfil real sem pasta pai")?;
    let dst_root = dst.parent().context("perfil dedicado sem pasta pai")?;
    std::fs::create_dir_all(dst_root).with_context(|| format!("criando {}", dst_root.display()))?;
    for name in PROFILE_ESSENTIALS_ROOT {
        let from = src_root.join(name);
        if from.is_file() {
            robust_copy(&from, &dst_root.join(name)).with_context(|| {
                format!(
                    "copiando {} — o browser está aberto? Feche todas as janelas e tente de novo.",
                    name
                )
            })?;
            copied += 1;
        }
    }

    // Perfil: preferências, dados de login e rede (cookies).
    std::fs::create_dir_all(dst).with_context(|| format!("criando {}", dst.display()))?;
    let network = dst.join("Network");
    std::fs::create_dir_all(&network).ok();

    for name in PROFILE_ESSENTIALS {
        let from = src.join(name);
        if from.is_file() {
            robust_copy(&from, &dst.join(name))?;
            copied += 1;
        }
    }
    for name in PROFILE_ESSENTIALS_NETWORK {
        let from = src.join("Network").join(name);
        if from.is_file() {
            robust_copy(&from, &network.join(name))?;
            copied += 1;
        }
    }

    // localStorage (leveldb inteiro, para não misturar gerações).
    let ls_src = src.join("Local Storage").join("leveldb");
    if ls_src.is_dir() {
        let ls_dst = dst.join("Local Storage").join("leveldb");
        let _ = std::fs::remove_dir_all(&ls_dst);
        copy_dir_all(&ls_src, &ls_dst)?;
        copied += 1;
    }

    Ok(copied)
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

pub fn detect_browser(configured: &str) -> Result<String> {
    if !configured.trim().is_empty() {
        if Path::new(configured).exists() {
            return Ok(configured.to_string());
        }
        bail!("browser_path configurado não existe: {configured}");
    }
    for candidate in BROWSER_CANDIDATES {
        if Path::new(candidate).exists() {
            return Ok((*candidate).to_string());
        }
    }
    bail!("Nenhum Chromium (Chrome/Edge/Brave) encontrado. Ajuste browser_path no config.json")
}

/// Resolve um caminho configurado (`user_data_dir`): absoluto fica igual,
/// relativo resolve contra a pasta de dados da app.
fn abs_path(p: &str) -> PathBuf {
    crate::paths::resolve(p)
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

/// Árvore de processos do browser lançado pela app.
///
/// O Chromium relança-se noutro processo ao arrancar: o `Child` devolvido pelo
/// `spawn` sai de imediato (código 0) e o browser real é outro processo. Querer
/// fechar o browser pelo `Child` nunca funcionaria, e deixar a app a meio
/// deixaria o browser aberto com o perfil bloqueado. Um job object apanha o
/// browser real e tudo o que ele abrir — e com `KILL_ON_JOB_CLOSE` morre com a
/// app, se a app morrer primeiro.
#[cfg(windows)]
struct BrowserJob {
    handle: Option<windows::Win32::Foundation::HANDLE>,
}

#[cfg(windows)]
impl BrowserJob {
    fn new() -> Self {
        Self { handle: None }
    }

    /// Cria o job e associa o processo lançado (e o que ele vier a lançar).
    fn attach(child: &Child) -> Self {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };

        let mut job = Self::new();
        let Ok(handle) = (unsafe { CreateJobObjectW(None, None) }) else {
            return job;
        };

        // Moral da história: se a app for encerrada sem fechar o browser, o
        // browser morre com ela em vez de ficar órfão com o perfil preso.
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        unsafe {
            let _ = SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            let process = HANDLE(child.as_raw_handle().cast());
            if AssignProcessToJobObject(handle, process).is_err() {
                // A app já pode estar dentro de outro job (raro): sem rede de
                // segurança, o fecho continua a ser feito via CDP.
                let _ = CloseHandle(handle);
                return job;
            }
        }
        job.handle = Some(handle);
        job
    }

    /// Mata tudo o que o job contém (browser real e processos filhos).
    fn terminate(&mut self) {
        if let Some(handle) = self.handle.take() {
            unsafe {
                let _ = windows::Win32::System::JobObjects::TerminateJobObject(handle, 0);
                let _ = windows::Win32::Foundation::CloseHandle(handle);
            }
        }
    }
}

#[cfg(not(windows))]
struct BrowserJob;

#[cfg(not(windows))]
impl BrowserJob {
    fn new() -> Self {
        Self
    }

    fn attach(_child: &Child) -> Self {
        Self
    }

    fn terminate(&mut self) {}
}

pub struct BrowserSession {
    pub browser: Browser,
    pub page: Page,
    job: BrowserJob,
    launched: bool,
}

impl BrowserSession {
    pub fn launched_by_app(&self) -> bool {
        self.launched
    }

    /// Fecha o navegador apenas quando foi o app que o abriu. Um navegador
    /// externo do utilizador (`launch_browser = false`) nunca é fechado.
    pub async fn shutdown(mut self) {
        if !self.launched {
            return;
        }

        let _ = tokio::time::timeout(Duration::from_secs(8), self.browser.close()).await;

        // Se o browser não fechou sozinho, o job fecha-o (não há `Child` a
        // esperar: o processo lançado relançou o browser e já saiu).
        self.job.terminate();
    }
}

impl Drop for BrowserSession {
    fn drop(&mut self) {
        // Sessão descartada sem `shutdown` (ex.: thread abortada): o browser
        // lançado não fica órfão.
        self.job.terminate();
    }
}

/// Abre o navegador (modo launch) e espera o arquivo DevToolsActivePort surgir.
/// O job devolvido contém o browser real e serve para o encerrar no fim.
fn launch_and_discover(config: &Config, locale: &str) -> Result<(String, BrowserJob)> {
    let exe = detect_browser(&config.browser_path)?;
    // Usa sempre o perfil dedicado da app, lançado diretamente e sempre pelo
    // mesmo caminho. A reutilização do perfil real do browser através de uma
    // junction foi removida: o Chromium/Brave 136+ apagava as cookies de
    // autenticação desse perfil quando aberto por um caminho diferente
    // (incidente de 2026-12-16). O login ao LinkedIn faz-se uma vez nesta
    // janela e fica guardado no perfil dedicado.
    let udd = abs_path(&config.user_data_dir);
    std::fs::create_dir_all(&udd)
        .with_context(|| format!("criando diretório de perfil {}", udd.display()))?;

    // Um `user-data-dir` só suporta uma instância: se outra janela já o detém,
    // lançar outra não abriria nada (a linha de comandos iria para essa
    // janela).
    if profile_in_use(&udd) {
        bail!(
            "o perfil {} já está a ser usado por outra janela do navegador. \
             Feche TODAS as janelas desse navegador e tente novamente.",
            udd.display()
        );
    }

    // Um ficheiro DevToolsActivePort de uma execução anterior aponta para uma
    // porta morta. Apagá-lo antes de lançar evita ligar ao browser errado.
    let port_file = udd.join("DevToolsActivePort");
    let _ = std::fs::remove_file(&port_file);

    // Sessões do utilizador: copia cookies/login/localStorage do perfil real
    // do browser escolhido para o perfil dedicado. É uma CÓPIA (não uma
    // junction) — a junction fazia o Chromium 136+ apagar as cookies de
    // autenticação do perfil real (incidente de 2026-12-16).
    if config.use_real_profile {
        match real_profile_dir(config) {
            Some(real) if real.is_dir() => {
                let target = udd.join(if config.profile_directory.trim().is_empty() {
                    "Default".to_string()
                } else {
                    config.profile_directory.clone()
                });
                match copy_profile_essentials(&real, &target) {
                    Ok(count) => {
                        let _ = crate::paths::write_debug_log(
                            "browser-profile-copy.txt",
                            &format!(
                                "copiados {count} itens de {} para {}",
                                real.display(),
                                target.display()
                            ),
                        );
                    }
                    Err(error) => {
                        let _ = crate::paths::write_debug_log(
                            "browser-error.txt",
                            &format!("cópia do perfil real falhou: {error:#}"),
                        );
                        bail!(
                            "não consegui copiar as sessões do teu perfil do browser ({error:#}). \
                             Fecha TODAS as janelas do browser e tenta de novo — ou desliga \
                             \"usar o meu perfil\" nas definições de browser."
                        );
                    }
                }
            }
            _ => {
                let _ = crate::paths::write_debug_log(
                    "browser-profile-copy.txt",
                    "perfil real não encontrado; a usar perfil dedicado (login manual).",
                );
            }
        }
    }

    let child = std::process::Command::new(&exe)
        .arg(format!("--user-data-dir={}", udd.display()))
        .arg(format!("--profile-directory={}", config.profile_directory))
        .arg("--remote-debugging-port=0")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-notifications")
        .arg("--disable-blink-features=AutomationControlled")
        .arg("--window-size=1440,950")
        .arg(format!("--lang={locale}"))
        .arg(format!("--accept-lang={locale}"))
        .arg("about:blank")
        .spawn()
        .context("falha ao iniciar o navegador")?;
    let job = BrowserJob::attach(&child);

    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Ok(content) = std::fs::read_to_string(&port_file) {
            let mut lines = content.lines();
            if let (Some(port), Some(path)) = (lines.next(), lines.next()) {
                if let Ok(p) = port.trim().parse::<u16>() {
                    return Ok((format!("ws://127.0.0.1:{}{}", p, path.trim()), job));
                }
            }
        }
        // O processo lançado pode morrer de imediato com código 0: o Chromium
        // relança-se noutro processo, que é o browser real (e está no job).
        // Tratar a morte do processo lançado como falha — como se fazia antes —
        // reprovava o arranque mesmo quando tudo corria bem.
        std::thread::sleep(Duration::from_millis(300));
    }

    // Sem porta de debug: ou o perfil ficou nas mãos de outra instância (que
    // recebeu a linha de comandos), ou o browser simplesmente não arrancou.
    if profile_in_use(&udd) {
        bail!(
            "o perfil {} continua em uso por outra janela do navegador e não aceitou o \
             lançamento. Feche TODAS as janelas desse navegador e tente novamente.",
            udd.display()
        );
    }
    bail!(
        "o navegador não abriu a porta de debug em 30s. \
         Feche TODAS as janelas do navegador e tente de novo (o perfil pode estar em uso), \
         ou use launch_browser=false com o navegador já aberto em modo debug."
    )
}

/// Descobre a URL WebSocket de um navegador já aberto com --remote-debugging-port.
fn discover_existing(port: u16) -> Result<String> {
    use std::io::{Read, Write};
    let addr = format!("127.0.0.1:{port}");
    let mut stream = std::net::TcpStream::connect(&addr).with_context(|| {
        format!("nada escutando em {addr}. Abra o navegador com --remote-debugging-port={port}")
    })?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.write_all(
        format!("GET /json/version HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n")
            .as_bytes(),
    )?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf)?;
    let body = buf
        .split("\r\n\r\n")
        .nth(1)
        .context("resposta HTTP inválida")?;
    let v: serde_json::Value = serde_json::from_str(body.trim()).context("JSON inválido do CDP")?;
    v["webSocketDebuggerUrl"]
        .as_str()
        .map(str::to_string)
        .context("webSocketDebuggerUrl não encontrado")
}

/// Arranca/conecta ao navegador e devolve a sessão completa.
/// `locale` é aplicado via `--lang`/`--accept-lang` quando o app abre o browser.
pub async fn start_browser(config: &Config, locale: &str) -> Result<BrowserSession> {
    let (ws_url, job, launched) = if config.launch_browser {
        let launched = launch_and_discover(config, locale);
        if let Err(ref error) = launched {
            crate::paths::write_debug_log("browser-error.txt", &format!("{error:#}"));
        }
        let (url, job) = launched?;
        (url, job, true)
    } else {
        let found = discover_existing(config.cdp_port);
        if let Err(ref error) = found {
            crate::paths::write_debug_log("browser-error.txt", &format!("{error:#}"));
        }
        (found?, BrowserJob::new(), false)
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
    Ok(BrowserSession {
        browser,
        page,
        job,
        launched,
    })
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

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("laa-profile-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn copies_profile_essentials() {
        let root = temp_dir("copy-essentials");
        let src = root.join("User Data").join("Default");
        std::fs::create_dir_all(src.join("Network")).unwrap();
        std::fs::create_dir_all(src.join("Local Storage").join("leveldb")).unwrap();
        std::fs::write(root.join("User Data").join("Local State"), b"key").unwrap();
        std::fs::write(src.join("Preferences"), b"{}").unwrap();
        std::fs::write(src.join("Network").join("Cookies"), b"cookies").unwrap();
        std::fs::write(src.join("Local Storage").join("leveldb").join("000003.log"), b"log").unwrap();

        let dst = root.join("dedicated").join("Default");
        let count = copy_profile_essentials(&src, &dst).unwrap();
        assert!(count >= 4, "copiados {count} itens");
        // "Local State" vive na raiz do User Data (junto à chave de cifra).
        assert_eq!(std::fs::read(dst.parent().unwrap().join("Local State")).unwrap(), b"key");
        assert_eq!(std::fs::read(dst.join("Network").join("Cookies")).unwrap(), b"cookies");
        assert_eq!(
            std::fs::read(dst.join("Local Storage").join("leveldb").join("000003.log")).unwrap(),
            b"log"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn vendor_user_data_dir_maps_known_browsers() {
        let local = Path::new(r"C:\Users\alguem\AppData\Local");
        let brave = vendor_user_data_dir(local, Path::new(r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe"))
            .expect("brave");
        assert!(brave.ends_with(r"BraveSoftware\Brave-Browser\User Data"));
        let edge = vendor_user_data_dir(local, Path::new(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"))
            .expect("edge");
        assert!(edge.ends_with(r"Microsoft\Edge\User Data"));
        let chrome = vendor_user_data_dir(local, Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe"))
            .expect("chrome");
        assert!(chrome.ends_with(r"Google\Chrome\User Data"));
        assert!(vendor_user_data_dir(local, Path::new(r"C:\tools\outro.exe")).is_none());
    }

    #[test]
    fn detects_browsers_with_friendly_names() {
        let found = detect_browsers();
        for info in &found {
            assert!(!info.name.is_empty());
            assert!(Path::new(&info.path).exists());
        }
    }
}
