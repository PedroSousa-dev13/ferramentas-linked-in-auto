//! Controlo do run: arrancar, pausar, retomar e parar.

use linkedin_auto_apply::browser::{self, BrowserState};
use linkedin_auto_apply::config::Config;
use linkedin_auto_apply::runner;
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use tauri::{AppHandle, State};

use crate::events;
use crate::state::AppState;

/// Confirmação nativa única para a app reiniciar o browser sem porta de
/// automação (D-01: o dono rejeitou o passo manual "fecha o browser"; o CDP
/// não consegue anexar a uma instância sem porta, logo é preciso reiniciar).
fn confirm_browser_takeover(app: &AppHandle, config: &Config) -> bool {
    use tauri_plugin_dialog::DialogExt;
    let name = browser::default_browser_name().unwrap_or_else(|| "o browser".to_string());
    let english = config.language.to_lowercase().contains("english");
    let (title, message) = if english {
        (
            "Restart your browser?",
            format!(
                "{name} is open without automation mode.\nThe app will restart it \
                 (your tabs come back) and continue the applications.\n\nContinue?"
            ),
        )
    } else {
        (
            "Reiniciar o browser?",
            format!(
                "O {name} está aberto sem modo de automação.\nA app vai reiniciá-lo \
                 (as tuas abas voltam) e continuar as candidaturas.\n\nContinuar?"
            ),
        )
    };
    app.dialog()
        .message(message)
        .title(title)
        .blocking_show()
}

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

    // Preflight do browser (só modo launch): instância viva re-anexa sozinha;
    // browser aberto sem porta de automação exige UMA confirmação para a app
    // o reiniciar (D-01). Erros de deteção aparecem aqui, antes de correr.
    if snap.config.launch_browser {
        match browser::browser_state(&snap.config) {
            Ok(BrowserState::TakeoverRequired) => {
                if !confirm_browser_takeover(&app, &snap.config) {
                    state.lock().unwrap().running.store(false, Ordering::Relaxed);
                    return Err(
                        "execução cancelada: o browser precisa de reiniciar em modo de automação"
                            .into(),
                    );
                }
                if let Err(error) = browser::take_over_browser(&snap.config) {
                    state.lock().unwrap().running.store(false, Ordering::Relaxed);
                    return Err(format!("{error:#}"));
                }
            }
            Ok(_) => {}
            Err(error) => {
                state.lock().unwrap().running.store(false, Ordering::Relaxed);
                return Err(format!("{error:#}"));
            }
        }
    }

    // A automação corre num runtime tokio dedicado (current-thread) na sua
    // própria thread: o fluxo CDP (chromiumoxide) precisa de um contexto de
    // runtime para as tarefas internas (handler de eventos, etc.).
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