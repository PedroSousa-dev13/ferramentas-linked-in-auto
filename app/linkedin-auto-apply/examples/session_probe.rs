//! Sonda de sessão: copia o perfil real do browser (cookies, chave, localStorage)
//! para um perfil dedicado, lança o browser sobre a cópia com o browser do
//! utilizador a correr e verifica por CDP se o LinkedIn abre com login.

use linkedin_auto_apply::browser;
use linkedin_auto_apply::config::Config;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn robust_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut last = Ok(());
    for attempt in 0..3 {
        match std::fs::copy(from, to) {
            Ok(_) => return Ok(()),
            Err(e) => {
                last = Err(e);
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

fn main() -> anyhow::Result<()> {
    let udd = std::env::var("SRC_UDD").unwrap_or_else(|_| {
        r"C:\Users\pedri\AppData\Local\BraveSoftware\Brave-Browser\User Data".into()
    });
    let src = PathBuf::from(&udd);
    let dst = std::env::var("DST_UDD").unwrap_or_else(|_| {
        std::env::temp_dir()
            .join("laa-probe-profile")
            .to_string_lossy()
            .to_string()
    });
    let dst = PathBuf::from(dst);
    let profile_dir = std::env::var("PROFILE_DIR").unwrap_or_else(|_| "Default".into());
    let exe = std::env::var("BROWSER_EXE").unwrap_or_else(|_| {
        r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe".into()
    });

    // ── cópia dos ficheiros essenciais ──────────────────────────────────────
    let src_prof = src.join(&profile_dir);
    let dst_prof = dst.join(&profile_dir);
    std::fs::create_dir_all(&dst_prof).ok();

    // raiz: chave de cifra
    for name in ["Local State"] {
        let _ = robust_copy(&src.join(name), &dst.join(name));
    }
    // perfil: preferências
    for name in ["Preferences", "Secure Preferences"] {
        let _ = robust_copy(&src_prof.join(name), &dst_prof.join(name));
    }
    // cookies (Chromium recente: Network\Cookies)
    let net_src = src_prof.join("Network");
    let net_dst = dst_prof.join("Network");
    std::fs::create_dir_all(&net_dst).ok();
    for name in [
        "Cookies",
        "Cookies-journal",
        "Cookies-wal",
        "Cookies-shm",
        "Device Bound Sessions",
        "Device Bound Sessions-journal",
        "TransportSecurity",
    ] {
        let from = net_src.join(name);
        if from.is_file() {
            let to = net_dst.join(name);
            let _ = std::fs::remove_file(&to);
            let r = robust_copy(&from, &to);
            println!(
                "copy {name}: {} -> {}",
                if r.is_ok() { "ok" } else { "FALHOU" },
                std::fs::metadata(&to).map(|m| m.len()).unwrap_or(0)
            );
        }
    }
    // dados de login/autofill
    for name in ["Login Data", "Login Data-journal", "Web Data"] {
        let from = src_prof.join(name);
        if from.is_file() {
            let _ = std::fs::remove_file(&dst_prof.join(name));
            let _ = robust_copy(&from, &dst_prof.join(name));
        }
    }
    // localStorage (leveldb inteiro: substituir para não misturar gerações)
    let ls_src = src_prof.join("Local Storage").join("leveldb");
    if ls_src.is_dir() {
        let ls_dst = dst_prof.join("Local Storage").join("leveldb");
        let _ = std::fs::remove_dir_all(&ls_dst);
        let _ = copy_dir_all(&ls_src, &ls_dst);
        println!("copy Local Storage/leveldb: ok");
    }

    println!("perfil copiado em {}", dst.display());

    // ── lança o browser sobre a cópia ──────────────────────────────────────
    let mut cfg = Config::default();
    cfg.launch_browser = true;
    cfg.browser_path = exe.clone();
    cfg.user_data_dir = dst.to_string_lossy().to_string();
    cfg.profile_directory = profile_dir.clone();

    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async move {
        let session = browser::start_browser(&cfg, "pt-PT").await?;
        println!("browser arrancou, ws ativo");
        let page = session.page.clone();
        let _ = page.goto("https://www.linkedin.com/feed/").await;
        tokio::time::sleep(Duration::from_secs(6)).await;
        let js = r#"(() => {
            const nav = !!document.querySelector('.global-nav');
            const loggedIn = !!document.querySelector('.global-nav__nav, .feed-identity-module, [data-control-name="nav.settings"]');
            const title = document.title;
            const url = location.href;
            return JSON.stringify({ url, nav, loggedIn, title });
        })()"#;
        let res = browser::eval(&page, js).await?;
        println!("LOGIN CHECK: {res}");
        let _ = page.goto("https://www.linkedin.com/jobs/").await;
        tokio::time::sleep(Duration::from_secs(3)).await;
        let res2 = browser::eval(&page, js).await?;
        println!("LOGIN CHECK 2: {res2}");
        session.shutdown().await;
        Ok::<(), anyhow::Error>(())
    })?;

    let _ = Path::new(&dst);
    Ok(())
}
