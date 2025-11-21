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

    #[test]
    fn test_format_uptime_days() {
        let result = format_uptime(172800.0); // 2 days
        assert!(result.contains("2 days"));
    }

    #[test]
    fn test_format_uptime_hours() {
        let result = format_uptime(7200.0); // 2 hours
        assert!(result.contains("2:00"));
    }

    #[test]
    fn test_format_uptime_minutes() {
        let result = format_uptime(300.0); // 5 minutes
        assert!(result.contains("5 min"));
    }

    #[test]
    fn test_format_pretty() {
        let result = format_pretty(90061.0); // 1 day, 1 hour, 1 minute
        assert!(result.contains("1 day"));
        assert!(result.contains("1 hour"));
        assert!(result.contains("1 minute"));
    }

    #[test]
    fn test_format_raw() {
        let result = format_raw(1609459200, 3600.0, 2, 0.5, 0.6, 0.7);
        assert!(result.contains("1609459200"));
        assert!(result.contains("3600"));
        assert!(result.contains("2"));
    }

    #[test]
    fn test_format_default() {
        let result = format_default(3600.0, 1, 0.5, 0.6, 0.7);
        assert!(result.contains("1 user"));
        assert!(result.contains("load average"));
    }
}