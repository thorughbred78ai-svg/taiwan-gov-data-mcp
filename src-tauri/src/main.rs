//! Taiwan Gov Data MCP desktop companion (Tauri v2).
//! The MCP server itself is stdio-only; this shell shows the tool
//! catalog and client config. It binds no network port.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{WebviewUrl, WebviewWindowBuilder};
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("Taiwan Gov Data MCP / 台灣政府開放資料 MCP")
                .inner_size(1100.0, 800.0)
                .min_inner_size(800.0, 560.0)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Taiwan Gov Data MCP desktop");
}
