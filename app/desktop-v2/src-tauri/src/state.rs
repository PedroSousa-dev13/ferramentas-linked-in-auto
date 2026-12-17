//! Estado partilhado do shell Tauri: config, perfil, pendentes, logger e
//! controlos do run (stop/pause/running) + canal de eventos do runner.

use linkedin_auto_apply::config::Config;
use linkedin_auto_apply::logging::Logger;
use linkedin_auto_apply::paths;
use linkedin_auto_apply::pending::PendingStore;
use linkedin_auto_apply::persist;
use linkedin_auto_apply::profile::Profile;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::Mutex as AsyncMutex;

pub struct AppState {
    pub config: Mutex<Config>,
    pub profile: Mutex<Profile>,
    pub pending: Mutex<PendingStore>,
    pub logger: Arc<AsyncMutex<Logger>>,
    pub stop: Arc<AtomicBool>,
    pub pause: Arc<AtomicBool>,
    pub running: Arc<AtomicBool>,
}

impl AppState {
    pub fn load() -> Self {
        let _ = paths::ensure_dirs();
        let (config, _cfg_report) = persist::load_json_report::<Config>(&paths::config_path());
        let (profile, _prof_report) = persist::load_json_report::<Profile>(&paths::profile_path());
        let pending = PendingStore::load(paths::pending_path());

        let log_path = paths::resolve(&config.log_file);
        let logger = match Logger::open(&*log_path.to_string_lossy()) {
            Ok(logger) => logger,
            Err(error) => {
                eprintln!(
                    "logger: a abrir {} falhou ({error}); a usar a pasta de dados",
                    log_path.display()
                );
                let fallback = paths::data_dir().join("applied.csv");
                Logger::open(&*fallback.to_string_lossy()).expect("logger na pasta de dados")
            }
        };

        Self {
            config: Mutex::new(config),
            profile: Mutex::new(profile),
            pending: Mutex::new(pending),
            logger: Arc::new(AsyncMutex::new(logger)),
            stop: Arc::new(AtomicBool::new(false)),
            pause: Arc::new(AtomicBool::new(false)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}

/// Fotografia owned do estado — nenhum guard escuda, por isso pode ser usada
/// em comandos async sem preocupações de `Send`.
pub struct Snapshot {
    pub config: Config,
    pub profile: Profile,
    pub pending: PendingStore,
    pub logger: Arc<AsyncMutex<Logger>>,
    /// Caminho do ficheiro de pendentes (String, como o runner quer).
    pub pending_path: String,
    pub stop: Arc<AtomicBool>,
    pub pause: Arc<AtomicBool>,
    pub running_flag: Arc<AtomicBool>,
    pub running: bool,
}

impl AppState {
    pub fn snapshot(&self) -> Snapshot {
        let pending = self.pending.lock().unwrap().clone();
        Snapshot {
            config: self.config.lock().unwrap().clone(),
            profile: self.profile.lock().unwrap().clone(),
            pending_path: pending.path.to_string_lossy().to_string(),
            pending,
            logger: self.logger.clone(),
            stop: self.stop.clone(),
            pause: self.pause.clone(),
            running_flag: self.running.clone(),
            running: self.is_running(),
        }
    }
}