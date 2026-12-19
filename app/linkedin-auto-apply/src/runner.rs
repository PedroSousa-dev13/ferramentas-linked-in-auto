//! Orquestração da automação, sem UI (fonte de verdade da UI v2).
//!
//! Extraído do `impl App` do egui (`ui.rs`), que mantém a sua cópia durante a
//! migração: a app egui fica congelada até haver paridade, e a UI v2 (Tauri)
//! corre por aqui. O canal de eventos é o [`crate::events::UiEvent`] usado
//! pelo `linkedin::run_with`; o shell Tauri converte-os em `emit`s JS.

use crate::browser;
use crate::config::Config;
use crate::events::UiEvent;
use crate::logging::Logger;
use crate::pending::PendingStore;
use crate::profile::Profile;
use crate::search;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Mutex as AsyncMutex};

const FEED_URL: &str = "https://www.linkedin.com/feed/";
const LOGIN_WAIT_STEPS: usize = 100;

#[derive(Debug)]
pub enum RunOutcome {
    Completed,
    Stopped,
    LoginNotDetected,
    Error(String),
}

/// Linha de resumo do arranque (pura — testável sem browser).
pub fn summarize_searches(cfg: &Config, searches: usize) -> String {
    let mode = if cfg.list_only {
        "apenas listar"
    } else if cfg.dry_run {
        "dry run"
    } else {
        "ENVIO REAL"
    };
    format!(
        "▶ {} pesquisa(s) · limite {} · {}",
        searches, cfg.max_applications_per_day, mode
    )
}

/// Estado inicial do run: enviados hoje e ids já processados (puro).
pub fn initial_state(sent_today: u32, processed: HashSet<String>) -> crate::linkedin::RunState {
    crate::linkedin::RunState {
        processed,
        sent_today,
        ..Default::default()
    }
}

pub async fn run_automation(
    cfg: Config,
    profile: Profile,
    log: Arc<AsyncMutex<Logger>>,
    pending_path: String,
    tx: mpsc::UnboundedSender<UiEvent>,
    stop: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
) {
    let _ = tx.send(UiEvent::Log(format!(
        "A abrir o navegador (locale {})…",
        crate::countries::locale_for(&cfg.language, &cfg.country)
    )));

    let _ = tx.send(UiEvent::Status("A abrir o navegador…".into()));
    let locale = crate::countries::locale_for(&cfg.language, &cfg.country);
    let session = match browser::start_browser(&cfg, locale).await {
        Ok(session) => session,
        Err(error) => {
            let _ = tx.send(UiEvent::Status("Erro ao abrir o navegador".into()));
            let _ = tx.send(UiEvent::Log(format!("Erro ao abrir o navegador: {error}")));
            let _ = tx.send(UiEvent::Finished);
            return;
        }
    };

    let outcome = execute_run(
        &session.browser,
        session.page.clone(),
        &cfg,
        &profile,
        &log,
        &pending_path,
        &tx,
        &stop,
        &pause,
    )
    .await;

    match &outcome {
        RunOutcome::Completed => {
            let _ = tx.send(UiEvent::Status("Concluído".into()));
        }
        RunOutcome::Stopped => {
            let _ = tx.send(UiEvent::Status("Parado pelo utilizador".into()));
        }
        RunOutcome::LoginNotDetected => {
            let _ = tx.send(UiEvent::Status("Login não detetado".into()));
            let _ = tx.send(UiEvent::Log("Login não detetado no LinkedIn.".into()));
        }
        RunOutcome::Error(error) => {
            let _ = tx.send(UiEvent::Status("Erro durante a automação".into()));
            let _ = tx.send(UiEvent::Log(format!("Erro: {error}")));
        }
    }

    session.shutdown().await;
    let _ = tx.send(UiEvent::Finished);
}

/// Verifica o login; se a aba morreu durante um redirecionamento, abre outra.
async fn check_login(
    browser: &chromiumoxide::Browser,
    page: &mut chromiumoxide::Page,
    feed: &str,
    tx: &mpsc::UnboundedSender<UiEvent>,
) -> anyhow::Result<bool> {
    match crate::linkedin::logged_out(page).await {
        Ok(v) => Ok(v),
        Err(_) => {
            let _ = tx.send(UiEvent::Log(
                "aba reiniciada após redirecionamento de login…".into(),
            ));
            *page = browser
                .new_page(feed)
                .await
                .map_err(|e| anyhow::anyhow!("reabrindo aba: {e}"))?;
            let _ = page.bring_to_front().await;
            tokio::time::sleep(Duration::from_secs(2)).await;
            crate::linkedin::logged_out(page).await
        }
    }
}

async fn execute_run(
    browser: &chromiumoxide::Browser,
    page: chromiumoxide::Page,
    cfg: &Config,
    profile: &Profile,
    log: &Arc<AsyncMutex<Logger>>,
    pending_path: &str,
    tx: &mpsc::UnboundedSender<UiEvent>,
    stop: &Arc<AtomicBool>,
    pause: &Arc<AtomicBool>,
) -> RunOutcome {
    use crate::linkedin;

    let mut page = page;

    let _ = tx.send(UiEvent::Status("A verificar a sessão do LinkedIn…".into()));
    if let Err(error) = page.goto(FEED_URL).await {
        let _ = tx.send(UiEvent::Log(format!(
            "navegação inicial interrompida ({error}); a verificar sessão…"
        )));
    }
    // O browser abre num separador em branco à propósito; a navegação da app
    // nasce em segundo plano e o utilizador ficava a ver o `about:blank`
    // (sintoma reportado pelo dono). A aba da app passa para a frente.
    let _ = page.bring_to_front().await;
    tokio::time::sleep(Duration::from_secs(3)).await;

    match check_login(browser, &mut page, FEED_URL, tx).await {
        Ok(true) => {
            let _ = tx.send(UiEvent::Status("À espera de login no navegador…".into()));
            let _ = tx.send(UiEvent::Log(
                "Faça login no navegador. A automação continua automaticamente.".into(),
            ));
            let mut logged_in = false;
            for _ in 0..LOGIN_WAIT_STEPS {
                if stop.load(Ordering::Relaxed) {
                    return RunOutcome::Stopped;
                }
                tokio::time::sleep(Duration::from_secs(3)).await;
                if !browser::is_alive(browser).await {
                    return RunOutcome::Error(
                        "a ligação ao navegador foi perdida (a janela foi fechada?)".into(),
                    );
                }
                if let Ok(href) = browser::eval(&page, "location.href").await {
                    if href.as_str() == Some("about:blank") {
                        let _ = page.goto(FEED_URL).await;
                        continue;
                    }
                }
                if !check_login(browser, &mut page, FEED_URL, tx)
                    .await
                    .unwrap_or(true)
                {
                    logged_in = true;
                    break;
                }
            }
            if !logged_in {
                return if stop.load(Ordering::Relaxed) {
                    RunOutcome::Stopped
                } else {
                    RunOutcome::LoginNotDetected
                };
            }
            let _ = tx.send(UiEvent::Log("Login detetado!".into()));
        }
        Ok(false) => {}
        Err(error) => {
            return RunOutcome::Error(format!("não foi possível verificar o login: {error}"));
        }
    }

    let searches = match search::plan(cfg) {
        Ok(searches) => searches,
        Err(error) => return RunOutcome::Error(format!("pesquisas inválidas: {error}")),
    };
    if searches.is_empty() {
        return RunOutcome::Error("nenhuma pesquisa para executar".into());
    }

    let _ = tx.send(UiEvent::Status("A processar vagas…".into()));
    let _ = tx.send(UiEvent::Log(summarize_searches(cfg, searches.len())));

    let (sent_today, processed) = {
        let guard = log.lock().await;
        (
            guard.count_today(),
            guard.processed_ids_ex(cfg.dry_run, cfg.skip_already_listed),
        )
    };
    let mut state = initial_state(sent_today, processed);
    let mut pending = PendingStore::load(pending_path);

    let result = {
        let mut logger = log.lock().await;
        linkedin::run_with(
            &page,
            cfg,
            profile,
            &searches,
            &mut state,
            &mut logger,
            &mut pending,
            Some(tx.clone()),
            stop.clone(),
            pause.clone(),
        )
        .await
    };

    let _ = tx.send(UiEvent::SentCount(state.sent_today));

    match result {
        Ok(()) => {
            if stop.load(Ordering::Relaxed) {
                RunOutcome::Stopped
            } else {
                RunOutcome::Completed
            }
        }
        Err(error) => RunOutcome::Error(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config::default()
    }

    #[test]
    fn summarize_names_the_active_mode() {
        assert!(summarize_searches(&cfg(), 3).contains("dry run"));
        assert!(summarize_searches(&cfg(), 3).contains("3 pesquisa(s)"));

        let mut real = cfg();
        real.dry_run = false;
        assert!(summarize_searches(&real, 1).contains("ENVIO REAL"));

        let mut list = cfg();
        list.list_only = true;
        assert!(summarize_searches(&list, 1).contains("apenas listar"));
        // list_only ganha a dry_run no rótulo.
        assert!(!summarize_searches(&list, 1).contains("dry run"));
    }

    #[test]
    fn initial_state_carries_counts_and_processed() {
        let processed: HashSet<String> = ["abc".to_string(), "def".to_string()].into_iter().collect();
        let state = initial_state(7, processed);
        assert_eq!(state.sent_today, 7);
        assert_eq!(state.processed.len(), 2);
    }
}