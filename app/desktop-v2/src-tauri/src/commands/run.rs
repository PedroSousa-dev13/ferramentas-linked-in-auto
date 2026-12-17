//! Controlo do run: arrancar, pausar, retomar e parar.

use linkedin_auto_apply::runner;
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use tauri::{AppHandle, State};

use crate::events;
use crate::state::AppState;

/// Arranca a automação. Devolve erro se já estiver a correr — quem valida
/// (config, CV, respostas) deve chamar `validate` antes.
#[tauri::command]
pub async fn run_start(app: AppHandle, state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    {
        let st = state.lock().unwrap();
        if st.is_running() {
            return Err("a automação já está a correr".into());
        }
        st.stop.store(false, Ordering::Relaxed);
        st.pause.store(false, Ordering::Relaxed);
        st.running.store(true, Ordering::Relaxed);
    }

    let snap = { let st = state.lock().unwrap(); st.snapshot() };

    // A automação corre num runtime tokio dedicado (current-thread), como no
    // egui: o futuro segura o job object do browser (HANDLE), que não é Send —
    // daí não se poder usar `spawn` do runtime multi-thread do Tauri.
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    events::pump(app, snap.running_flag.clone(), rx);

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime tokio da automação");
        runtime.block_on(runner::run_automation(
            snap.config,
            snap.profile,
            snap.logger,
            snap.pending_path,
            tx,
            snap.stop,
            snap.pause,
        ));
    });

    Ok(())
}

#[tauri::command]
pub fn run_pause(state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    let st = state.lock().unwrap();
    if !st.is_running() {
        return Err("nada a correr".into());
    }
    st.pause.store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub fn run_resume(state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    let st = state.lock().unwrap();
    st.pause.store(false, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub fn run_stop(state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    let st = state.lock().unwrap();
    st.stop.store(true, Ordering::Relaxed);
    st.pause.store(false, Ordering::Relaxed);
    Ok(())
}