//! Ponte do canal do runner (`UiEvent`) para eventos do frontend.
//!
//! O `Log` é agregado (até 20 linhas ou ~100 ms) para não inundar a UI com
//! `emit`s; os restantes eventos passam de imediato. `Finished` fecha a
//! bridge, limpa o estado `running` e leva o último estado do run no próprio
//! evento — a UI mostra-o em vez de um `idle` mudo que engolia erros como
//! "Erro ao abrir o navegador".

use linkedin_auto_apply::events::UiEvent;
use linkedin_auto_apply::pending::PendingQuestion;
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

const BATCH_MAX: usize = 20;
const BATCH_WINDOW: Duration = Duration::from_millis(100);

pub fn pump(app: AppHandle, running: Arc<AtomicBool>, mut rx: mpsc::UnboundedReceiver<UiEvent>) {
    tauri::async_runtime::spawn(async move {
        let mut buffer: Vec<String> = Vec::new();
        let mut flush_at: Option<tokio::time::Instant> = None;
        let mut last_status = String::new();

        loop {
            if buffer.is_empty() {
                let Some(event) = rx.recv().await else { break };
                if handle(event, &app, &running, &mut buffer, &mut flush_at, &mut last_status) {
                    break;
                }
                continue;
            }
            // Há linhas pendentes: espera o próximo evento ou a janela de batch.
            let remaining = flush_at
                .map(|at| at.saturating_duration_since(tokio::time::Instant::now()))
                .unwrap_or(BATCH_WINDOW);
            tokio::select! {
                event = rx.recv() => match event {
                    Some(event) => {
                        if handle(event, &app, &running, &mut buffer, &mut flush_at, &mut last_status) {
                            break;
                        }
                    }
                    None => break,
                },
                _ = tokio::time::sleep(remaining) => flush(&app, &mut buffer, &mut flush_at),
            }
        }
        flush(&app, &mut buffer, &mut flush_at);
    });
}

/// Devolve `true` quando o run terminou (a task deve sair).
fn handle(
    event: UiEvent,
    app: &AppHandle,
    running: &Arc<AtomicBool>,
    buffer: &mut Vec<String>,
    flush_at: &mut Option<tokio::time::Instant>,
    last_status: &mut String,
) -> bool {
    match event {
        UiEvent::Log(line) => {
            buffer.push(line);
            if buffer.len() >= BATCH_MAX {
                flush(app, buffer, flush_at);
            } else if flush_at.is_none() {
                *flush_at = Some(tokio::time::Instant::now() + BATCH_WINDOW);
            }
            false
        }
        UiEvent::Status(status) => {
            *last_status = status.clone();
            let _ = app.emit("run-status", json!({ "status": status }));
            false
        }
        UiEvent::Progress { current, total, label } => {
            let _ = app.emit("progress", json!({ "current": current, "total": total, "label": label }));
            false
        }
        UiEvent::SentCount(count) => {
            let _ = app.emit("sent-count", json!({ "count": count }));
            false
        }
        UiEvent::PendingQuestion(question) => {
            let _ = app.emit("pending-question", json_pending(question));
            false
        }
        UiEvent::Finished => {
            running.store(false, Ordering::Relaxed);
            let _ = app.emit("run-finished", json!({ "status": last_status.as_str() }));
            true
        }
    }
}

fn flush(app: &AppHandle, buffer: &mut Vec<String>, flush_at: &mut Option<tokio::time::Instant>) {
    if !buffer.is_empty() {
        let _ = app.emit("log", json!({ "lines": std::mem::take(buffer) }));
    }
    *flush_at = None;
}

fn json_pending(question: PendingQuestion) -> serde_json::Value {
    serde_json::to_value(question).unwrap_or(serde_json::Value::Null)
}