// Em release o executável é GUI (subsistema Windows): não abre janela de
// terminal/consola ao arrancar. Em debug mantém a consola para diagnóstico.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use eframe::egui;
use linkedin_auto_apply::config::Config;
use linkedin_auto_apply::i18n::{l, set_english};
use linkedin_auto_apply::paths;
use linkedin_auto_apply::persist;
use linkedin_auto_apply::profile::Profile;
use linkedin_auto_apply::ui::App;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

/// Ícone da janela/barra de tarefas (PNG 512 embutido no executável; o
/// Windows reduz para o tamanho nativo, ficando nítido também em 4K).
fn app_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("ícone embutido inválido (assets/icon.png)")
}

fn main() -> Result<()> {
    // Em release não há consola: qualquer panic fica registado em
    // `<pasta de dados>/crash.log` para diagnóstico posterior.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        use std::io::Write;
        let line = format!(
            "[{}] panic: {info}\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
        );
        let path = paths::data_dir().join("crash.log");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = file.write_all(line.as_bytes());
        }
        default_hook(info);
    }));

    // A pasta de dados é criada antes de tudo; a migração dos ficheiros antigos
    // do diretório de trabalho (CWD) para lá acontece uma única vez.
    let dir_error = paths::ensure_dirs().err().map(|e| e.to_string());
    let legacy = std::env::current_dir().unwrap_or_default();
    let migration = paths::migrate_from(&legacy);

    let (cfg, cfg_error) = persist::load_json_report::<Config>(paths::config_path());
    let (profile, profile_error) = persist::load_json_report::<Profile>(paths::profile_path());
    let startup_error = [cfg_error, profile_error, dir_error]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n");
    let startup_error = if startup_error.is_empty() {
        None
    } else {
        Some(startup_error)
    };

    set_english(cfg.language == "English");
    let data_notice = if migration.is_empty() {
        None
    } else {
        Some(format!(
            "{} {} ({} {}).",
            l("Dados antigos movidos para", "Old data moved to"),
            paths::data_dir().display(),
            migration.count(),
            l("ficheiros", "files")
        ))
    };

    let (tx, rx) = mpsc::unbounded_channel();
    let pid_slot = Arc::new(Mutex::new(None));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            // Abre maximizada (com barra de título e bordas), não em fullscreen
            // sem molduras; o tamanho normal fica como referência ao restaurar.
            .with_maximized(true)
            .with_min_inner_size([1040.0, 680.0])
            .with_icon(app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "LinkedIn Auto Apply",
        options,
        Box::new(move |cc| {
            Ok(Box::new(App::new(
                cc,
                cfg,
                profile,
                tx,
                rx,
                pid_slot,
                startup_error,
                data_notice,
            )))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(())
}
