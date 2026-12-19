use serde::{Deserialize, Serialize};
use sq_util::mask_token;

use crate::paths::{log_file_path, user_app_dir};

/// IPC `schema_version`（与前端 `ipc/types.ts` 对齐）。
pub const SCHEMA_VERSION: u32 = 1;

/// 配置结构版本（落盘字段迁移用；M0 固定 1）。
pub const CONFIG_VERSION: u32 = 1;

/// 给前端的脱敏配置视图（不含完整密钥）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigView {
    pub schema_version: u32,
    pub config_version: u32,
    pub app_name: String,
    pub jian_token_masked: Option<String>,
    pub log_path: Option<String>,
}

/// 从用户目录尽力读取 2.x `settings.json` 里的令牌字段（仅用于遮罩展示）。
/// M0 不写回、不做完整迁移。
pub fn load_config_view() -> ConfigView {
    let token = read_legacy_token_hint();
    ConfigView {
        schema_version: SCHEMA_VERSION,
        config_version: CONFIG_VERSION,
        app_name: "StarQuake".to_string(),
        jian_token_masked: mask_token(token.as_deref()),
        log_path: log_file_path().map(|p| p.display().to_string()),
    }
}

fn read_legacy_token_hint() -> Option<String> {
    let dir = user_app_dir()?;
    let path = dir.join("settings.json");
    let raw = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    // 常见键名：兼容 2.x 若干写法，取第一个非空
    for key in [
        "jian_access_token",
        "access_token",
        "jian_token",
        "rt_token",
        "token",
    ] {
        if let Some(s) = v.get(key).and_then(|x| x.as_str()) {
            let t = s.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    // nested: sources.jian.token 一类
    if let Some(s) = v
        .pointer("/sources/jian/token")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(s.to_string());
    }
    None
}
