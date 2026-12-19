//! StarQuake 3.0 Tauri 壳：装配 commands / 日志，不堆业务规则。

mod commands;
mod events;
mod logging;

use commands::{app_ping, config_get};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _log_guard = logging::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![app_ping, config_get])
        .run(tauri::generate_context!())
        .expect("error while running StarQuake desktop");
}
