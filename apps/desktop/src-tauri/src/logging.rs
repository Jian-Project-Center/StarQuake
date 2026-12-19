//! tracing → `%APPDATA%\StarQuake\log.txt`（M0 简化版）。

use std::fs::{self, OpenOptions};
use std::sync::Mutex;

use tracing_subscriber::fmt;
use tracing_subscriber::prelude::*;
use tracing_subscriber::EnvFilter;

/// M0：同步文件写入即可。
pub struct LogGuard;

pub fn init() -> LogGuard {
    let _ = sq_config::ensure_user_app_dir();
    let log_path = sq_config::log_file_path();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,starquake_desktop_lib=debug,sq_config=info"));

    let registry = tracing_subscriber::registry().with(filter);

    if let Some(path) = log_path.as_ref() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match OpenOptions::new().create(true).append(true).open(path) {
            Ok(file) => {
                let file_layer = fmt::layer()
                    .with_ansi(false)
                    .with_target(true)
                    .with_writer(Mutex::new(file));
                let console_layer = fmt::layer().with_target(true);
                registry.with(file_layer).with(console_layer).init();
                tracing::info!(path = %path.display(), "tracing 已落盘");
                return LogGuard;
            }
            Err(err) => {
                eprintln!("无法打开日志文件 {}: {err}", path.display());
            }
        }
    }

    registry.with(fmt::layer().with_target(true)).init();
    tracing::warn!("tracing 仅控制台（无用户日志路径）");
    LogGuard
}
