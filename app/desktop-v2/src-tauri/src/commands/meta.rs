//! Catálogo (idioma/país), estatísticas e histórico — o que falta para a
//! paridade com o egui.

use linkedin_auto_apply::countries;
use linkedin_auto_apply::logging;
use linkedin_auto_apply::paths;
use std::sync::Mutex;
use tauri::State;

use crate::state::AppState;

/// Países e idiomas disponíveis (para os seletores).
#[tauri::command]
pub fn catalog() -> Result<serde_json::Value, String> {
    let countries_list: Vec<serde_json::Value> = countries::COUNTRIES
        .iter()
        .map(|c| {
            serde_json::json!({
                "name": c.name,
                "dial_code": countries::dial_code(c.name),
                "postal_hint": countries::postal_hint(c.name),
            })
        })
        .collect();
    Ok(serde_json::json!({
        "countries": countries_list,
        "languages": countries::LANGUAGES,
    }))
}

/// Define idioma e país (persiste de imediato, como no egui).
#[tauri::command]
pub async fn set_locale(
    language: String,
    country: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    linkedin_auto_apply::i18n::set_english(language.trim().eq_ignore_ascii_case("english"));
    let st = state.lock().unwrap();
    {
        let mut config = st.config.lock().unwrap();
        config.language = language;
        config.country = country;
        linkedin_auto_apply::persist::save_json(paths::config_path(), &*config)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Totais do CSV (equivale ao ecrã Estatísticas).
#[tauri::command]
pub async fn stats(state: State<'_, Mutex<AppState>>) -> Result<serde_json::Value, String> {
    let logger = { state.lock().unwrap().logger.clone() };
    let guard = logger.lock().await;
    let stats = guard.stats();
    drop(guard);
    Ok(serde_json::json!({
        "total": stats.total,
        "sent": stats.sent,
        "dry_run": stats.dry_run,
        "listed": stats.listed,
        "needs_answers": stats.needs_answers,
        "failed": stats.failed,
        "skipped": stats.skipped,
        "skipped_total": stats.skipped_total(),
        "success_rate": stats.success_rate(),
    }))
}

/// Histórico agrupado por dia (mais recente primeiro).
#[tauri::command]
pub async fn history(state: State<'_, Mutex<AppState>>) -> Result<serde_json::Value, String> {
    let logger = { state.lock().unwrap().logger.clone() };
    let guard = logger.lock().await;
    let groups = logging::group_by_day(guard.read_records());
    drop(guard);
    let days: Vec<serde_json::Value> = groups
        .into_iter()
        .map(|(day, records)| {
            serde_json::json!({ "day": day, "records": records })
        })
        .collect();
    Ok(serde_json::json!({ "days": days }))
}

/// Exporta um dia (CSV ou JSON) para o lado do CSV; devolve o caminho.
#[tauri::command]
pub async fn export_day(day: String, state: State<'_, Mutex<AppState>>) -> Result<String, String> {
    let json = day.ends_with(".json");
    let day = day.trim_end_matches(".json").to_string();
    let logger = { state.lock().unwrap().logger.clone() };
    let guard = logger.lock().await;
    let records = guard.read_records();
    let log_path = paths::resolve("applied.csv").to_string_lossy().to_string();
    drop(guard);
    let path = logging::export_day(&records, &day, json, &log_path).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}