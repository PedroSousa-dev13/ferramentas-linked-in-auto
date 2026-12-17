//! Shell Tauri da UI v2 do LinkedIn Auto Apply.
//!
//! P1: comandos de estado/validação/fila/gravação (`commands/`), controlo do
//! run (`commands/run`) e a ponte de eventos (`events`). O core da automação
//! vive no crate `linkedin-auto-apply` (path dependency); o loop corre no
//! `runner.rs` do core. Plano completo: cofre Obsidian ([[Plano - UI v2 Tauri]]).

mod commands;
mod events;
mod state;

use commands::meta::{catalog, export_day, history, set_locale, stats};
use commands::profile::save_personal;
use commands::queue::{answer_pending, dismiss_pending, open_job, queue_action};
use commands::run::{run_pause, run_resume, run_start, run_stop};
use commands::{
    get_state, open_data_dir, pick_resume, queue_list, save_config, save_pending, save_profile,
    validate,
};
use state::AppState;
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(AppState::load()))
        .invoke_handler(tauri::generate_handler![
            get_state,
            validate,
            queue_list,
            save_config,
            save_profile,
            save_pending,
            save_personal,
            open_data_dir,
            pick_resume,
            run_start,
            run_pause,
            run_resume,
            run_stop,
            queue_action,
            open_job,
            answer_pending,
            dismiss_pending,
            catalog,
            set_locale,
            stats,
            history,
            export_day,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}