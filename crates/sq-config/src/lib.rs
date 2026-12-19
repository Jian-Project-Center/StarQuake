//! StarQuake 3.0 配置。
//!
//! 用户目录仍为 `%APPDATA%\StarQuake\`（与 2.x 同树）。
//! M0：目录解析 + 脱敏配置视图；完整迁移见后续 `migrate` 模块。

mod paths;
mod view;

pub use paths::{ensure_user_app_dir, log_file_path, user_app_dir};
pub use view::{ConfigView, SCHEMA_VERSION, load_config_view};
