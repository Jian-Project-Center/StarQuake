//! StarQuake 3.0 公共小工具。
//!
//! M0：最小可用表面；禁止依赖 UI / net。

/// 地球平均半径（km）。
pub const EARTH_RADIUS_KM: f64 = 6371.0;

#[inline]
pub fn deg_to_rad(deg: f64) -> f64 {
    deg * std::f64::consts::PI / 180.0
}

/// 大圆表面距离（km）。
pub fn haversine_km(lon1: f64, lat1: f64, lon2: f64, lat2: f64) -> f64 {
    let (phi1, phi2) = (deg_to_rad(lat1), deg_to_rad(lat2));
    let d_phi = deg_to_rad(lat2 - lat1);
    let d_lambda = deg_to_rad(lon2 - lon1);
    let a = (d_phi / 2.0).sin().powi(2)
        + phi1.cos() * phi2.cos() * (d_lambda / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_KM * a.sqrt().asin()
}

/// 日志 / 配置视图用的简易脱敏：遮罩 `at_` / `rt_` / `lk_` / `ja_` 前缀令牌。
pub fn redact_secrets(input: &str) -> String {
    let mut out = input.to_string();
    for prefix in ["at_", "rt_", "lk_", "ja_"] {
        out = mask_prefixed_token(&out, prefix);
    }
    out
}

fn mask_prefixed_token(input: &str, prefix: &str) -> String {
    let bytes = input.as_bytes();
    let pref = prefix.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(pref) {
            out.push_str(prefix);
            out.push_str("****");
            i += pref.len();
            while i < bytes.len() {
                let c = bytes[i] as char;
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    i += 1;
                } else {
                    break;
                }
            }
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// 配置给前端的令牌遮罩：有值则 `前缀****`，空则 `None`。
pub fn mask_token(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    for prefix in ["at_", "rt_", "lk_", "ja_"] {
        if s.starts_with(prefix) {
            return Some(format!("{prefix}****"));
        }
    }
    Some("****".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haversine_zero() {
        assert!(haversine_km(116.0, 39.0, 116.0, 39.0).abs() < 1e-9);
    }

    #[test]
    fn redact_at_token() {
        let s = redact_secrets("token=at_abc123XYZ rest");
        assert!(s.contains("at_****"));
        assert!(!s.contains("abc123"));
    }

    #[test]
    fn mask_token_none_on_empty() {
        assert!(mask_token(None).is_none());
        assert!(mask_token(Some("")).is_none());
        assert_eq!(mask_token(Some("rt_hello")).as_deref(), Some("rt_****"));
    }
}
