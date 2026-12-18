//! Comandos Tauri — ponte estado/persistência ↔ frontend.
//!
//! P1: leitura de estado, validação, fila e gravações. O ciclo completo
//! (Home/Fila/Pendentes) chega na P2; estes comandos são a base.

pub mod meta;
pub mod profile;
pub mod queue;
pub mod run;

use linkedin_auto_apply::browser;
use linkedin_auto_apply::config::Config;
use linkedin_auto_apply::stats as dashboard;
use linkedin_auto_apply::logging::Logger;
use linkedin_auto_apply::paths;
use linkedin_auto_apply::pending::PendingQuestion;
use linkedin_auto_apply::persist;
use linkedin_auto_apply::profile::Profile;
use linkedin_auto_apply::queue::{self as queue_core, QueueFilter, QueueItem};
use linkedin_auto_apply::validation;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::State;

use crate::state::AppState;

/// Dia de hoje (`YYYY-MM-DD`) pelo relógio do core.
fn today() -> String {
    linkedin_auto_apply::linkedin::now_str()
        .chars()
        .take(10)
        .collect()
}

fn parse_filter(raw: Option<&str>) -> QueueFilter {
    match raw.unwrap_or("all").trim().to_lowercase().as_str() {
        "review" => QueueFilter::NeedsReview,
        "sent" => QueueFilter::Sent,
        "listed" => QueueFilter::Listed,
        "skipped" => QueueFilter::Skipped,
        "failed" => QueueFilter::Failed,
        _ => QueueFilter::All,
    }
}

fn filter_key(filter: QueueFilter) -> &'static str {
    match filter {
        QueueFilter::All => "all",
        QueueFilter::NeedsReview => "review",
        QueueFilter::Sent => "sent",
        QueueFilter::Listed => "listed",
        QueueFilter::Skipped => "skipped",
        QueueFilter::Failed => "failed",
    }
}

fn items_from_logger(logger: &Logger) -> Vec<QueueItem> {
    logger
        .read_records()
        .iter()
        .map(|record| QueueItem::from_record(record.clone()))
        .collect()
}

/// Snapshot completo para o frontend (equivale ao `UiState` do egui).
#[tauri::command]
pub async fn get_state(state: State<'_, Mutex<AppState>>) -> Result<Value, String> {
    let snap = { let st = state.lock().unwrap(); st.snapshot() };
    let readiness = dashboard::readiness(&queue::readiness_input(&snap.config, &snap.profile));
    let personal = profile::personal_fields(&snap.config, &snap.profile);
    let real_profile = browser::real_profile_dir(&snap.config).map(|p| p.to_string_lossy().to_string());

    let guard = snap.logger.lock().await;
    let items = items_from_logger(&guard);
    let counts = dashboard::today_counts(&items, &today());
    let bars = dashboard::last_seven_days(&items, &today());
    drop(guard);

    Ok(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "running": snap.running,
        "dataDir": paths::data_dir(),
        "config": snap.config,
        "profile": snap.profile,
        "pending": { "count": snap.pending.len(), "items": snap.pending.items },
        "today": {
            "sent": counts.sent,
            "dryRun": counts.dry_run,
            "skipped": counts.skipped,
            "needsAnswers": counts.needs_answers,
        },
        "week": bars,
        "queue": items,
        "readiness": readiness,
        "personal": personal,
        "browsers": browser::detect_browsers(),
        "defaultBrowser": browser::default_browser_name(),
        "realProfile": real_profile,
    }))
}

/// Validação do arranque (sem pacing nem browser — isso chega com a P3).
#[tauri::command]
pub async fn validate(state: State<'_, Mutex<AppState>>) -> Result<Value, String> {
    let snap = { let st = state.lock().unwrap(); st.snapshot() };
    let report = validation::validate_for_run(&snap.config, &snap.profile);
    Ok(json!({
        "ok": report.errors.is_empty(),
        "errors": report.errors,
        "details": report.errors_text(),
    }))
}

/// Fila visível: itens + contagens por filtro.
#[tauri::command]
pub async fn queue_list(
    filter: Option<String>,
    query: Option<String>,
    state: State<'_, Mutex<AppState>>,
) -> Result<Value, String> {
    let snap = { let st = state.lock().unwrap(); st.snapshot() };
    let guard = snap.logger.lock().await;
    let items = items_from_logger(&guard);
    drop(guard);
    let visible: Vec<QueueItem> = queue_core::visible(
        &items,
        parse_filter(filter.as_deref()),
        query.as_deref().unwrap_or(""),
        500,
    )
    .into_iter()
    .cloned()
    .collect();
    let counts: serde_json::Map<String, Value> = queue_core::counts(&items)
        .into_iter()
        .map(|(f, n)| (filter_key(f).to_string(), json!(n)))
        .collect();

    Ok(json!({ "items": visible, "counts": counts }))
}

async fn replace_logger(state: &State<'_, Mutex<AppState>>, config: &Config) {
    let logger = { state.lock().unwrap().logger.clone() };
    let path = paths::resolve(&config.log_file);
    if let Ok(fresh) = Logger::open(&*path.to_string_lossy()) {
        *logger.lock().await = fresh;
    }
}

#[tauri::command]
pub async fn save_config(config: Config, state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    persist::save_json(paths::config_path(), &config).map_err(|e| e.to_string())?;
    {
        let st = state.lock().unwrap();
        *st.config.lock().unwrap() = config.clone();
    }
    replace_logger(&state, &config).await;
    Ok(())
}

#[tauri::command]
pub async fn save_profile(profile: Profile, state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    persist::save_json(paths::profile_path(), &profile).map_err(|e| e.to_string())?;
    {
        let st = state.lock().unwrap();
        *st.profile.lock().unwrap() = profile;
    }
    Ok(())
}

#[tauri::command]
pub async fn save_pending(
    items: Vec<PendingQuestion>,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let st = state.lock().unwrap();
    {
        let mut pending = st.pending.lock().unwrap();
        pending.items = items;
        pending.save().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn open_data_dir() -> Result<(), String> {
    paths::open_folder(&paths::data_dir()).map_err(|e| e.to_string())
}

/// Seletor nativo de CV (plugin dialog) — comando síncrono: o diálogo é
/// bloqueante por natureza e a thread de comandos do Tauri existe para isso.
#[tauri::command]
pub fn pick_resume(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .add_filter("Currículo (PDF)", &["pdf"])
        .set_title("Escolher currículo")
        .blocking_pick_file()
        .as_ref()
        .and_then(|file| file.as_path())
        .map(|path| path.to_string_lossy().to_string())
}