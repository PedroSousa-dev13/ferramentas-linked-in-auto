//! Eventos da thread de automação para a UI.
//!
//! Módulo neutro de propósito: nem o `runner` nem o `linkedin::run_with`
//! dependem da interface. A app egui consome-os em `ui.rs` (re-exportado
//! como `crate::ui::UiEvent`); a UI v2 consome-os no shell Tauri.

use crate::pending::PendingQuestion;

#[derive(Clone, Debug)]
pub enum UiEvent {
    Log(String),
    Status(String),
    Progress {
        current: usize,
        total: usize,
        label: String,
    },
    SentCount(u32),
    PendingQuestion(PendingQuestion),
    Finished,
}