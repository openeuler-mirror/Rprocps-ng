/// 输出格式化模块
/// 负责将系统数据格式化为各种输出格式

use crate::time;

/// 格式化运行时间为可读格式
/// 
/// # 示例
/// - "up 2 days, 3:45"
/// - "up 1:23"
/// - "up 5 min"
pub fn format_uptime(uptime_secs: f64) -> String {
    let secs = if uptime_secs.is_finite() && uptime_secs >= 0.0 {
        uptime_secs as u64
    } else {
        0
    };
    
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hours = rem / 3_600;
    let minutes = (rem % 3_600) / 60;
    
    if days > 0 {
        let day_text = if days == 1 { "day" } else { "days" };
        format!("up {days} {day_text}, {hours:>2}:{minutes:02}")
    } else if hours > 0 {
        format!("up {hours:>2}:{minutes:02}")
    } else {
        format!("up {minutes} min")
    }
}

/// 格式化完整的 uptime 输出行（默认格式）
/// 
/// 包含：当前时间、运行时间、用户数和负载平均值
/// 
/// # 示例
/// " 03:27:24 up 11:15,  1 user,  load average: 0.73, 0.59, 0.49"
pub fn format_default(uptime_secs: f64, users: u32, av1: f64, av5: f64, av15: f64) -> String {
    let (h, m, s) = time::now_hms();
    let up = format_uptime(uptime_secs);
    let users_text = if users == 1 {
        "1 user".to_string()
    } else {
        format!("{users} users")
    };
    
    format!(
        " {h:02}:{m:02}:{s:02} {up},  {users_text},  load average: {av1:.2}, {av5:.2}, {av15:.2}"
    )
}

/// 格式化运行时间为友好的可读格式（--pretty）
/// 
/// # 示例
/// "up 2 days, 3 hours, 45 minutes"
pub fn format_pretty(uptime_secs: f64) -> String {
    let secs = if uptime_secs.is_finite() && uptime_secs >= 0.0 {
        uptime_secs as u64
    } else {
        0
    };
    
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hours = rem / 3_600;
    let minutes = (rem % 3_600) / 60;
    
    let mut parts = Vec::new();
    
    if days > 0 {
        let day_text = if days == 1 { "day" } else { "days" };
        parts.push(format!("{days} {day_text}"));
    }
    
    if hours > 0 {
        let hour_text = if hours == 1 { "hour" } else { "hours" };
        parts.push(format!("{hours} {hour_text}"));
    }
    
    if minutes > 0 {
        let minute_text = if minutes == 1 { "minute" } else { "minutes" };
        parts.push(format!("{minutes} {minute_text}"));
    }
    
    if parts.is_empty() {
        "up less than a minute".to_string()
    } else {
        format!("up {}", parts.join(", "))
    }
}

/// 格式化原始数据输出（--raw）
/// 
/// 格式: epoch uptime users load1 load5 load15
/// 
/// # 示例
/// "1763753271 40563.360000 1 0.56 0.56 0.49"
pub fn format_raw(
    epoch_secs: i64,
    uptime_secs: f64,
    users: u32,
    av1: f64,
    av5: f64,
    av15: f64,
) -> String {
    let uptime = if uptime_secs.is_finite() {
        uptime_secs
    } else {
        0.0
    };
    
    format!(
        "{} {:.6} {} {:.2} {:.2} {:.2}",
        epoch_secs, uptime, users, av1, av5, av15
    )
}

/// 格式化系统启动时间（--since）
/// 
/// 格式: YYYY-MM-DD HH:MM:SS
/// 
/// # 示例
/// "2025-11-21 16:11:48"
pub fn format_since(epoch_secs: u64) -> String {
    time::format_timestamp(epoch_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== format_uptime 测试 ==========
    
    #[test]
    fn test_format_uptime_zero() {
        let result = format_uptime(0.0);
        assert_eq!(result, "up 0 min");
    }

    #[test]
    fn test_format_uptime_one_minute() {
        let result = format_uptime(60.0);
        assert_eq!(result, "up 1 min");
    }

    #[test]
    fn test_format_uptime_minutes() {
        let result = format_uptime(300.0); // 5 minutes
        assert_eq!(result, "up 5 min");
    }

    #[test]
    fn test_format_uptime_59_minutes() {
        let result = format_uptime(3540.0); // 59 minutes
        assert_eq!(result, "up 59 min");
    }

    #[test]
    fn test_format_uptime_one_hour() {
        let result = format_uptime(3600.0); // 1 hour
        assert_eq!(result, "up  1:00");
    }

    #[test]
    fn test_format_uptime_hours() {
        let result = format_uptime(7200.0); // 2 hours
        assert_eq!(result, "up  2:00");
    }

    #[test]
    fn test_format_uptime_hours_minutes() {
        let result = format_uptime(7380.0); // 2 hours 3 minutes
        assert_eq!(result, "up  2:03");
    }

    #[test]
    fn test_format_uptime_23_hours() {
        let result = format_uptime(82800.0); // 23 hours
        assert_eq!(result, "up 23:00");
    }

    #[test]
    fn test_format_uptime_one_day() {
        let result = format_uptime(86400.0); // 1 day
        assert_eq!(result, "up 1 day,  0:00");
    }

    #[test]
    fn test_format_uptime_days() {
        let result = format_uptime(172800.0); // 2 days
        assert_eq!(result, "up 2 days,  0:00");
    }

    #[test]
    fn test_format_uptime_days_hours_minutes() {
        let result = format_uptime(183780.0); // 2 days, 3 hours, 3 minutes
        assert_eq!(result, "up 2 days,  3:03");
    }

    #[test]
    fn test_format_uptime_large_value() {
        let result = format_uptime(31536000.0); // 365 days
        assert!(result.contains("365 days"));
    }

    #[test]
    fn test_format_uptime_negative() {
        let result = format_uptime(-100.0);
        assert_eq!(result, "up 0 min");
    }

    #[test]
    fn test_format_uptime_infinity() {
        let result = format_uptime(f64::INFINITY);
        assert_eq!(result, "up 0 min");
    }

    #[test]
    fn test_format_uptime_nan() {
        let result = format_uptime(f64::NAN);
        assert_eq!(result, "up 0 min");
    }

    // ========== format_pretty 测试 ==========

    #[test]
    fn test_format_pretty_zero() {
        let result = format_pretty(0.0);
        assert_eq!(result, "up less than a minute");
    }

    #[test]
    fn test_format_pretty_30_seconds() {
        let result = format_pretty(30.0);
        assert_eq!(result, "up less than a minute");
    }

    #[test]
    fn test_format_pretty_one_minute() {
        let result = format_pretty(60.0);
        assert_eq!(result, "up 1 minute");
    }

    #[test]
    fn test_format_pretty_minutes() {
        let result = format_pretty(300.0); // 5 minutes
        assert_eq!(result, "up 5 minutes");
    }

    #[test]
    fn test_format_pretty_one_hour() {
        let result = format_pretty(3600.0);
        assert_eq!(result, "up 1 hour");
    }

    #[test]
    fn test_format_pretty_hours() {
        let result = format_pretty(7200.0); // 2 hours
        assert_eq!(result, "up 2 hours");
    }

    #[test]
    fn test_format_pretty_hour_minutes() {
        let result = format_pretty(3660.0); // 1 hour, 1 minute
        assert_eq!(result, "up 1 hour, 1 minute");
    }

    #[test]
    fn test_format_pretty_hours_minutes() {
        let result = format_pretty(7380.0); // 2 hours, 3 minutes
        assert_eq!(result, "up 2 hours, 3 minutes");
    }

    #[test]
    fn test_format_pretty_one_day() {
        let result = format_pretty(86400.0);
        assert_eq!(result, "up 1 day");
    }

    #[test]
    fn test_format_pretty_days() {
        let result = format_pretty(172800.0); // 2 days
        assert_eq!(result, "up 2 days");
    }

    #[test]
    fn test_format_pretty_full() {
        let result = format_pretty(90061.0); // 1 day, 1 hour, 1 minute
        assert_eq!(result, "up 1 day, 1 hour, 1 minute");
    }

    #[test]
    fn test_format_pretty_days_hours_minutes() {
        let result = format_pretty(183780.0); // 2 days, 3 hours, 3 minutes
        assert_eq!(result, "up 2 days, 3 hours, 3 minutes");
    }

    #[test]
    fn test_format_pretty_negative() {
        let result = format_pretty(-100.0);
        assert_eq!(result, "up less than a minute");
    }

    #[test]
    fn test_format_pretty_infinity() {
        let result = format_pretty(f64::INFINITY);
        assert_eq!(result, "up less than a minute");
    }

    #[test]
    fn test_format_pretty_nan() {
        let result = format_pretty(f64::NAN);
        assert_eq!(result, "up less than a minute");
    }

    // ========== format_raw 测试 ==========

    #[test]
    fn test_format_raw_normal() {
        let result = format_raw(1609459200, 3600.0, 2, 0.5, 0.6, 0.7);
        assert_eq!(result, "1609459200 3600.000000 2 0.50 0.60 0.70");
    }

    #[test]
    fn test_format_raw_zero_uptime() {
        let result = format_raw(1609459200, 0.0, 0, 0.0, 0.0, 0.0);
        assert_eq!(result, "1609459200 0.000000 0 0.00 0.00 0.00");
    }

    #[test]
    fn test_format_raw_one_user() {
        let result = format_raw(1609459200, 3600.0, 1, 0.5, 0.6, 0.7);
        assert!(result.contains(" 1 "));
    }

    #[test]
    fn test_format_raw_many_users() {
        let result = format_raw(1609459200, 3600.0, 100, 0.5, 0.6, 0.7);
        assert!(result.contains(" 100 "));
    }

    #[test]
    fn test_format_raw_high_load() {
        let result = format_raw(1609459200, 3600.0, 2, 10.5, 15.6, 20.7);
        assert!(result.contains("10.50"));
        assert!(result.contains("15.60"));
        assert!(result.contains("20.70"));
    }

    #[test]
    fn test_format_raw_negative_epoch() {
        let result = format_raw(-1000, 3600.0, 2, 0.5, 0.6, 0.7);
        assert!(result.starts_with("-1000"));
    }

    #[test]
    fn test_format_raw_infinity_uptime() {
        let result = format_raw(1609459200, f64::INFINITY, 2, 0.5, 0.6, 0.7);
        assert!(result.contains("0.000000"));
    }

    #[test]
    fn test_format_raw_nan_uptime() {
        let result = format_raw(1609459200, f64::NAN, 2, 0.5, 0.6, 0.7);
        assert!(result.contains("0.000000"));
    }

    #[test]
    fn test_format_raw_large_uptime() {
        let result = format_raw(1609459200, 31536000.0, 2, 0.5, 0.6, 0.7);
        assert!(result.contains("31536000.000000"));
    }

    // ========== format_default 测试 ==========

    #[test]
    fn test_format_default_one_user() {
        let result = format_default(3600.0, 1, 0.5, 0.6, 0.7);
        assert!(result.contains("1 user"));
        assert!(result.contains("load average: 0.50, 0.60, 0.70"));
    }

    #[test]
    fn test_format_default_zero_users() {
        let result = format_default(3600.0, 0, 0.5, 0.6, 0.7);
        assert!(result.contains("0 users"));
    }

    #[test]
    fn test_format_default_many_users() {
        let result = format_default(3600.0, 100, 0.5, 0.6, 0.7);
        assert!(result.contains("100 users"));
    }

    #[test]
    fn test_format_default_zero_load() {
        let result = format_default(3600.0, 1, 0.0, 0.0, 0.0);
        assert!(result.contains("load average: 0.00, 0.00, 0.00"));
    }

    #[test]
    fn test_format_default_high_load() {
        let result = format_default(3600.0, 1, 50.5, 60.6, 70.7);
        assert!(result.contains("load average: 50.50, 60.60, 70.70"));
    }

    #[test]
    fn test_format_default_contains_time() {
        let result = format_default(3600.0, 1, 0.5, 0.6, 0.7);
        // 应该包含时间格式 HH:MM:SS
        assert!(result.contains(":"));
    }

    #[test]
    fn test_format_default_contains_uptime() {
        let result = format_default(7200.0, 1, 0.5, 0.6, 0.7);
        assert!(result.contains("up"));
    }

    // ========== format_since 测试 ==========

    #[test]
    fn test_format_since_epoch_zero() {
        let result = format_since(0);
        // 应该是 1970-01-01 的某个时间
        assert!(result.contains("1970"));
    }

    #[test]
    fn test_format_since_known_timestamp() {
        let result = format_since(1609459200); // 2021-01-01 00:00:00 UTC
        assert!(result.contains("2021") || result.contains("2020")); // 可能因时区不同
    }

    #[test]
    fn test_format_since_recent_timestamp() {
        let result = format_since(1700000000); // 2023年的某个时间
        assert!(result.contains("2023"));
    }

    #[test]
    fn test_format_since_format() {
        let result = format_since(1609459200);
        // 应该包含日期和时间分隔符
        assert!(result.contains("-"));
        assert!(result.contains(":"));
    }
}