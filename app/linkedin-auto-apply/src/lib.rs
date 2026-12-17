//! Núcleo do `linkedin-auto-apply`.
//!
//! Todos os módulos são independentes da UI: a interface vive fora daqui, em
//! `app/desktop-v2` (Tauri + React). O `runner` orquestra a automação e o
//! shell Tauri consome-o por comandos e eventos ([`events::UiEvent`]).
//!
//! A interface egui que vivia aqui foi removida em 2026-12-17 (migração para
//! a UI v2 concluída — ver o plano no cofre Obsidian).

pub mod browser;
pub mod config;
pub mod countries;
pub mod events;
pub mod i18n;
pub mod linkedin;
pub mod logging;
pub mod paths;
pub mod pending;
pub mod persist;
pub mod profile;
pub mod queue;
pub mod runner;
pub mod search;
pub mod stats;
pub mod templates;
pub mod validation;