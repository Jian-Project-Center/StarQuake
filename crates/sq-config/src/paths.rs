use std::fs;
use std::path::PathBuf;

/// 平台用户目录：`StarQuake`（Windows = `%APPDATA%\StarQuake`）。
pub fn user_app_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("StarQuake"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("StarQuake"))
    }
}

/// 确保用户目录存在。
pub fn ensure_user_app_dir() -> Option<PathBuf> {
    let dir = user_app_dir()?;
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// 默认日志文件：`…/StarQuake/log.txt`。
pub fn log_file_path() -> Option<PathBuf> {
    user_app_dir().map(|d| d.join("log.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_dir_ends_with_starquake() {
        let Some(dir) = user_app_dir() else {
            return;
        };
        assert!(dir.ends_with("StarQuake"));
    }
}
