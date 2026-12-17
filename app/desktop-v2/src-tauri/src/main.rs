// Sem janela de terminal em release (GUI puro), como na app egui.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    app_lib::run()
}