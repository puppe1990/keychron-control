#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod protocol;
mod via;

use serde::Serialize;
use via::{Battery, RgbPatch, RgbState};

#[derive(Serialize)]
struct Status {
    connected: bool,
    protocol: u16,
    layers: u8,
}

#[tauri::command]
async fn status() -> Result<Status, String> {
    tauri::async_runtime::spawn_blocking(|| -> Result<Status, String> {
        let protocol = via::protocol_version()?;
        let layers = via::layer_count().unwrap_or(0);
        Ok(Status {
            connected: true,
            protocol,
            layers,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn rgb_get() -> Result<RgbState, String> {
    tauri::async_runtime::spawn_blocking(via::rgb_get)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn rgb_set(patch: RgbPatch) -> Result<RgbState, String> {
    tauri::async_runtime::spawn_blocking(move || via::rgb_set(&patch))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn keymap_get(layer: u8, row: u8, col: u8) -> Result<u16, String> {
    tauri::async_runtime::spawn_blocking(move || via::get_keycode(layer, row, col))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn keymap_set(layer: u8, row: u8, col: u8, keycode: u16) -> Result<u16, String> {
    tauri::async_runtime::spawn_blocking(move || via::set_keycode(layer, row, col, keycode))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn keymap_dump(layer: u8) -> Result<Vec<Vec<u16>>, String> {
    tauri::async_runtime::spawn_blocking(move || via::dump_keymap(layer))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn battery() -> Result<Battery, String> {
    tauri::async_runtime::spawn_blocking(via::battery)
        .await
        .map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            status,
            rgb_get,
            rgb_set,
            keymap_get,
            keymap_set,
            keymap_dump,
            battery
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Keychron Control");
}
