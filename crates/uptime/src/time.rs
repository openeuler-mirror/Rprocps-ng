use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{DateTime, Local, TimeZone, Timelike};

/// 获取当前时间的时分秒
pub fn now_hms() -> (u32, u32, u32) {
    let local: DateTime<Local> = Local::now();
    (
        local.hour(),
        local.minute(),
        local.second(),
    )
}

/// 获取当前 Unix 时间戳（秒）
pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// 将 Unix 时间戳格式化为 "YYYY-MM-DD HH:MM:SS" 格式
pub fn format_timestamp(epoch_secs: u64) -> String {
    let datetime = Local.timestamp_opt(epoch_secs as i64, 0)
        .single()
        .unwrap_or_else(|| Local::now());
    
    datetime.format("%Y-%m-%d %H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_now_hms() {
        let (h, m, s) = now_hms();
        assert!(h < 24);
        assert!(m < 60);
        assert!(s < 60);
    }

    #[test]
    fn test_now_epoch() {
        let epoch = now_epoch();
        // 应该是一个合理的时间戳（2020年之后）
        assert!(epoch > 1577836800); // 2020-01-01
    }

    #[test]
    fn test_format_timestamp() {
        // 测试一个已知的时间戳
        let timestamp = 1609459200; // 2021-01-01 00:00:00 UTC
        let formatted = format_timestamp(timestamp);
        assert!(formatted.contains("2021"));
    }
}