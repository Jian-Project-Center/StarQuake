//! invoke 处理器（M0：ping + 脱敏配置）。

use serde::Serialize;
use sq_config::{ConfigView, SCHEMA_VERSION, load_config_view};

#[derive(Debug, Serialize)]
pub struct PingResponse {
    pub schema_version: u32,
    pub ok: bool,
    pub version: String,
    pub log_path: Option<String>,
}

/// 文档名 `app.ping` → 命令 `app_ping`。
#[tauri::command]
pub fn app_ping() -> PingResponse {
    tracing::debug!("app_ping");
    PingResponse {
        schema_version: SCHEMA_VERSION,
        ok: true,
        version: env!("CARGO_PKG_VERSION").to_string(),
        log_path: sq_config::log_file_path().map(|p| p.display().to_string()),
    }
}

/// 文档名 `config.get` → 命令 `config_get`。
#[tauri::command]
pub fn config_get() -> ConfigView {
    tracing::debug!("config_get");
    load_config_view()
}
