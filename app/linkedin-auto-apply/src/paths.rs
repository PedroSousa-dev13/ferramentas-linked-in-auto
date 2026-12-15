//! Caminhos de dados persistentes da app.
//!
//! Tudo o que é gravado (`config.json`, `profile.json`,
//! `pending_questions.json`, `applied.csv`, `chrome-profile/` e `debug/`) vive
//! numa pasta própria do utilizador — por omissão
//! `%LOCALAPPDATA%\LinkedInAutoApply` — para que a app leia e grave sempre os
//! mesmos dados, independentemente do diretório de trabalho (atalho, menu
//! Iniciar, instalador, etc.).
//!
//! A variável de ambiente `LAA_DATA_DIR` substitui a pasta (testes, instalação
//! portátil). Sem `%LOCALAPPDATA%` (não-Windows/testes) o fallback é `./data`.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Variável de ambiente que substitui a pasta de dados.
pub const DATA_DIR_ENV: &str = "LAA_DATA_DIR";

/// Nome da pasta dentro de `%LOCALAPPDATA%`.
const APP_DIR_NAME: &str = "LinkedInAutoApply";

/// Ficheiros migrados automaticamente do CWD antigo para a pasta de dados.
const MIGRATED_FILES: &[&str] = &[
    "config.json",
    "profile.json",
    "pending_questions.json",
    "applied.csv",
];

/// Pasta de dados da app.
///
/// 1. `LAA_DATA_DIR` (se existir e não estiver vazia);
/// 2. `%LOCALAPPDATA%\LinkedInAutoApply` (Windows);
/// 3. `./data` (fallback para não-Windows/testes).
pub fn data_dir() -> PathBuf {
    let override_dir = std::env::var(DATA_DIR_ENV).ok();
    let local_app_data = if cfg!(windows) {
        std::env::var("LOCALAPPDATA").ok()
    } else {
        None
    };
    compute_data_dir(override_dir.as_deref(), local_app_data.as_deref())
}

fn compute_data_dir(override_dir: Option<&str>, local_app_data: Option<&str>) -> PathBuf {
    if let Some(dir) = override_dir.map(str::trim).filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Some(local) = local_app_data.map(str::trim).filter(|d| !d.is_empty()) {
        return PathBuf::from(local).join(APP_DIR_NAME);
    }
    PathBuf::from("data")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn profile_path() -> PathBuf {
    data_dir().join("profile.json")
}

pub fn pending_path() -> PathBuf {
    data_dir().join("pending_questions.json")
}

pub fn debug_dir() -> PathBuf {
    data_dir().join("debug")
}

/// Caminho configurado (ex.: `log_file`, `user_data_dir`) → caminho efetivo.
///
/// Absoluto fica igual; relativo resolve contra [`data_dir`].
pub fn resolve(configured: &str) -> PathBuf {
    resolve_in(&data_dir(), configured)
}

/// Versão testável de [`resolve`] com base explícita.
pub fn resolve_in(base: &Path, configured: &str) -> PathBuf {
    let path = PathBuf::from(configured);
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

/// Cria a pasta de dados e a subpasta `debug`.
pub fn ensure_dirs() -> Result<()> {
    let data = data_dir();
    std::fs::create_dir_all(&data)
        .with_context(|| format!("criando pasta de dados {}", data.display()))?;
    let debug = debug_dir();
    std::fs::create_dir_all(&debug)
        .with_context(|| format!("criando pasta de debug {}", debug.display()))?;
    Ok(())
}

/// Regista um erro do navegador em `debug/` para diagnóstico posterior.
pub fn write_debug_log(name: &str, text: &str) {
    use std::io::Write;
    let path = debug_dir().join(name);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(
            file,
            "[{}] {text}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
        );
    }
}

/// Abre a pasta no gestor de ficheiros do sistema (Explorer no Windows).
pub fn open_folder(path: &Path) -> Result<()> {
    std::fs::create_dir_all(path).with_context(|| format!("criando {}", path.display()))?;

    #[cfg(windows)]
    let mut command = {
        let mut cmd = std::process::Command::new("explorer");
        cmd.arg(path);
        cmd
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut cmd = std::process::Command::new("open");
        cmd.arg(path);
        cmd
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(path);
        cmd
    };

    command
        .spawn()
        .with_context(|| format!("abrindo a pasta {}", path.display()))?;
    Ok(())
}

// ── Migração dos dados antigos (CWD → data_dir) ──────────────────────────────

/// Resultado da migração automática de dados antigos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MigrationReport {
    /// Nomes dos ficheiros/pastas copiados para a pasta de dados.
    pub items: Vec<String>,
}

impl MigrationReport {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn count(&self) -> usize {
        self.items.len()
    }
}

/// Migra os dados antigos do diretório de trabalho atual para [`data_dir`].
pub fn migrate_from(legacy: &Path) -> MigrationReport {
    migrate_between(legacy, &data_dir())
}

/// Versão testável de [`migrate_from`] com origem e destino explícitos.
///
/// Regras:
/// - se o destino já tem `config.json`, a migração já aconteceu (ou a app já
///   foi configurada): não toca em nada;
/// - cada ficheiro só é copiado se ainda não existir no destino (nunca
///   sobrescreve dados existentes);
/// - `chrome-profile/` tenta primeiro `rename` (rápido, pode ter centenas de
///   MB) e só em falha copia recursivamente.
pub fn migrate_between(legacy: &Path, target: &Path) -> MigrationReport {
    let mut report = MigrationReport::default();
    if !legacy.is_dir() {
        return report;
    }
    if same_dir(legacy, target) {
        return report;
    }
    if target.join("config.json").exists() {
        return report;
    }
    if std::fs::create_dir_all(target).is_err() {
        return report;
    }

    for name in MIGRATED_FILES {
        for candidate in [name.to_string(), format!("{name}.bak")] {
            let source = legacy.join(&candidate);
            let destination = target.join(&candidate);
            if source.is_file()
                && !destination.exists()
                && std::fs::copy(&source, &destination).is_ok()
            {
                report.items.push(candidate);
            }
        }
    }

    let legacy_profile = legacy.join("chrome-profile");
    let target_profile = target.join("chrome-profile");
    if legacy_profile.is_dir() && !target_profile.exists() {
        let moved = std::fs::rename(&legacy_profile, &target_profile).is_ok()
            || copy_dir_recursive(&legacy_profile, &target_profile).is_ok();
        if moved {
            report.items.push("chrome-profile".into());
        }
    }

    report
}

fn same_dir(a: &Path, b: &Path) -> bool {
    let normalize = |p: &Path| {
        p.to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_ascii_lowercase()
    };
    let canonical = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    normalize(&canonical(a)) == normalize(&canonical(b))
}

fn copy_dir_recursive(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("criando {}", to.display()))?;
    for entry in std::fs::read_dir(from).with_context(|| format!("lendo {}", from.display()))? {
        let entry = entry?;
        let source = entry.path();
        let destination = to.join(entry.file_name());
        if source.is_dir() {
            copy_dir_recursive(&source, &destination)?;
        } else {
            std::fs::copy(&source, &destination)
                .with_context(|| format!("copiando {}", source.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// `LAA_DATA_DIR` é global ao processo: os testes que o alteram são
    /// serializados por este mutex para não interferirem entre si.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn with_env_var<R>(value: &Path, f: impl FnOnce() -> R) -> R {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let previous = std::env::var(DATA_DIR_ENV).ok();
        std::env::set_var(DATA_DIR_ENV, value);
        let result = f();
        match previous {
            Some(value) => std::env::set_var(DATA_DIR_ENV, value),
            None => std::env::remove_var(DATA_DIR_ENV),
        }
        result
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("laa-paths-{}-{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn data_dir_prefers_env_override() {
        let dir = temp_dir("override");
        let resolved = compute_data_dir(Some(dir.to_string_lossy().as_ref()), Some(r"C:\Local"));
        assert_eq!(resolved, dir);
    }

    #[test]
    fn data_dir_ignores_empty_override_and_uses_local_app_data() {
        assert_eq!(
            compute_data_dir(Some("   "), Some(r"C:\Local")),
            PathBuf::from(r"C:\Local").join(APP_DIR_NAME)
        );
        assert_eq!(compute_data_dir(None, Some("")), PathBuf::from("data"));
        assert_eq!(compute_data_dir(None, None), PathBuf::from("data"));
    }

    #[test]
    fn env_var_overrides_data_dir() {
        let dir = temp_dir("env");
        let resolved = with_env_var(&dir, data_dir);
        assert_eq!(resolved, dir);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_keeps_absolute_and_resolves_relative() {
        let base = Path::new(r"C:\Dados\LinkedInAutoApply");
        assert_eq!(resolve_in(base, "applied.csv"), base.join("applied.csv"));
        assert_eq!(
            resolve_in(base, "chrome-profile"),
            base.join("chrome-profile")
        );
        let absolute = r"C:\tmp\custom.csv";
        assert_eq!(resolve_in(base, absolute), PathBuf::from(absolute));
    }

    #[test]
    fn config_paths_live_under_data_dir() {
        let dir = temp_dir("paths");
        let (config, profile, pending, debug) = with_env_var(&dir, || {
            (config_path(), profile_path(), pending_path(), debug_dir())
        });
        assert_eq!(config, dir.join("config.json"));
        assert_eq!(profile, dir.join("profile.json"));
        assert_eq!(pending, dir.join("pending_questions.json"));
        assert_eq!(debug, dir.join("debug"));
    }

    #[test]
    fn ensure_dirs_creates_data_and_debug() {
        let dir = temp_dir("ensure");
        with_env_var(&dir, ensure_dirs).unwrap();
        assert!(dir.is_dir());
        assert!(dir.join("debug").is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrate_copies_files_and_profile_folder() {
        let root = temp_dir("migrate");
        let legacy = root.join("legacy");
        let target = root.join("target");
        std::fs::create_dir_all(legacy.join("chrome-profile").join("Default")).unwrap();
        std::fs::write(legacy.join("config.json"), "{\"dry_run\":true}").unwrap();
        std::fs::write(legacy.join("config.json.bak"), "{}").unwrap();
        std::fs::write(legacy.join("profile.json"), "{}").unwrap();
        std::fs::write(legacy.join("pending_questions.json"), "[]").unwrap();
        std::fs::write(legacy.join("applied.csv"), "timestamp\n").unwrap();
        std::fs::write(legacy.join("applied.csv.bak"), "timestamp\n").unwrap();
        std::fs::write(
            legacy
                .join("chrome-profile")
                .join("Default")
                .join("Cookies"),
            "abc",
        )
        .unwrap();

        let report = migrate_between(&legacy, &target);
        assert!(report.items.contains(&"config.json".to_string()));
        assert!(report.items.contains(&"config.json.bak".to_string()));
        assert!(report.items.contains(&"profile.json".to_string()));
        assert!(report.items.contains(&"pending_questions.json".to_string()));
        assert!(report.items.contains(&"applied.csv".to_string()));
        assert!(report.items.contains(&"applied.csv.bak".to_string()));
        assert!(report.items.contains(&"chrome-profile".to_string()));

        assert!(target.join("config.json").is_file());
        assert_eq!(
            std::fs::read_to_string(target.join("config.json")).unwrap(),
            "{\"dry_run\":true}"
        );
        assert!(target
            .join("chrome-profile")
            .join("Default")
            .join("Cookies")
            .is_file());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn second_run_does_not_duplicate() {
        let root = temp_dir("migrate-twice");
        let legacy = root.join("legacy");
        let target = root.join("target");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("config.json"), "{}").unwrap();
        std::fs::write(legacy.join("applied.csv"), "a").unwrap();

        let first = migrate_between(&legacy, &target);
        assert!(!first.is_empty());

        let second = migrate_between(&legacy, &target);
        assert!(second.is_empty(), "2.ª migração não deve copiar nada");
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 2);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn existing_config_in_target_blocks_migration() {
        let root = temp_dir("migrate-blocked");
        let legacy = root.join("legacy");
        let target = root.join("target");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(legacy.join("config.json"), "antigo").unwrap();
        std::fs::write(legacy.join("applied.csv"), "antigo").unwrap();
        std::fs::write(target.join("config.json"), "atual").unwrap();

        let report = migrate_between(&legacy, &target);
        assert!(report.is_empty());
        assert_eq!(
            std::fs::read_to_string(target.join("config.json")).unwrap(),
            "atual"
        );
        assert!(!target.join("applied.csv").exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn existing_files_are_never_overwritten() {
        let root = temp_dir("migrate-no-overwrite");
        let legacy = root.join("legacy");
        let target = root.join("target");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(legacy.join("config.json"), "legado").unwrap();
        std::fs::write(legacy.join("profile.json"), "legado").unwrap();
        std::fs::write(target.join("profile.json"), "atual").unwrap();

        let report = migrate_between(&legacy, &target);
        assert!(report.items.contains(&"config.json".to_string()));
        assert!(!report.items.contains(&"profile.json".to_string()));
        assert_eq!(
            std::fs::read_to_string(target.join("profile.json")).unwrap(),
            "atual"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn same_directory_is_not_migrated() {
        let root = temp_dir("migrate-same");
        std::fs::write(root.join("config.json"), "{}").unwrap();
        let report = migrate_between(&root, &root);
        assert!(report.is_empty());
        assert!(root.join("config.json").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
