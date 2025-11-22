//! 输出格式化模块
//! 
//! 负责将系统数据格式化为各种输出格式：
//! - Default: 标准 uptime 输出格式
//! - Pretty: 友好的可读格式
//! - Since: 系统启动时间
//! - Raw: 原始数据格式

use crate::collector::{SystemData, LoadAverage};
use chrono::{DateTime, Local, TimeZone, Timelike};

/// 输出格式化器
pub struct OutputFormatter;

impl OutputFormatter {
    /// 格式化默认输出
    /// 
    /// 格式: " HH:MM:SS up X days, HH:MM, N users, load average: X.XX, X.XX, X.XX"
    /// 
    /// # 示例
    /// ```text
    /// " 10:23:45 up 2 days,  3:45,  2 users,  load average: 0.50, 0.60, 0.70"
    /// ```
    pub fn format_default(data: &SystemData) -> String {
        let (h, m, s) = Self::get_current_hms();
        let uptime = Self::format_uptime_compact(data.uptime_secs);
        let users = Self::format_users(data.users);
        let load = Self::format_load_avg(&data.load_avg);
        
        format!(" {h:02}:{m:02}:{s:02} {uptime},  {users},  {load}")
    }
    
    /// 格式化友好输出
    /// 
    /// 格式: "up X days, Y hours, Z minutes"
    /// 
    /// # 示例
    /// ```text
    /// "up 2 days, 3 hours, 45 minutes"
    /// ```
    pub fn format_pretty(data: &SystemData) -> String {
        Self::format_uptime_pretty(data.uptime_secs)
    }
    
    /// 格式化启动时间
    /// 
    /// 格式: "YYYY-MM-DD HH:MM:SS"
    /// 
    /// # 示例
    /// ```text
    /// "2025-11-21 16:11:48"
    /// ```
    pub fn format_since(data: &SystemData) -> String {
        Self::format_timestamp(data.boot_time)
    }
    
    /// 格式化原始数据
    /// 
    /// 格式: "epoch uptime users load1 load5 load15"
    /// 
    /// # 示例
    /// ```text
    /// "1763753271 40563.360000 1 0.56 0.56 0.49"
    /// ```
    pub fn format_raw(data: &SystemData) -> String {
        let uptime = if data.uptime_secs.is_finite() {
            data.uptime_secs
        } else {
            0.0
        };
        
        format!(
            "{} {:.6} {} {:.2} {:.2} {:.2}",
            data.current_time,
            uptime,
            data.users,
            data.load_avg.one_min,
            data.load_avg.five_min,
            data.load_avg.fifteen_min
        )
    }
    
    // ========== 私有辅助方法 ==========
    
    /// 获取当前时间的时分秒
    fn get_current_hms() -> (u32, u32, u32) {
        let local: DateTime<Local> = Local::now();
        (local.hour(), local.minute(), local.second())
    }
    
    /// 将 Unix 时间戳格式化为 "YYYY-MM-DD HH:MM:SS" 格式
    fn format_timestamp(epoch_secs: u64) -> String {
        let datetime = Local.timestamp_opt(epoch_secs as i64, 0)
            .single()
            .unwrap_or_else(|| Local::now());
        
        datetime.format("%Y-%m-%d %H:%M:%S").to_string()
    }
    
    /// 格式化运行时间为紧凑格式
    /// 
    /// # 示例
    /// - "up 2 days, 3:45"
    /// - "up 1:23"
    /// - "up 5 min"
    fn format_uptime_compact(uptime_secs: f64) -> String {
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
    
    /// 格式化运行时间为友好格式
    /// 
    /// # 示例
    /// - "up 2 days, 3 hours, 45 minutes"
    /// - "up 1 hour, 30 minutes"
    /// - "up less than a minute"
    fn format_uptime_pretty(uptime_secs: f64) -> String {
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
    
    /// 格式化用户数
    /// 
    /// # 示例
    /// - "1 user"
    /// - "2 users"
    fn format_users(count: u32) -> String {
        if count == 1 {
            "1 user".to_string()
        } else {
            format!("{count} users")
        }
    }
    
    /// 格式化负载平均值
    /// 
    /// # 示例
    /// "load average: 0.50, 0.60, 0.70"
    fn format_load_avg(load: &LoadAverage) -> String {
        format!(
            "load average: {:.2}, {:.2}, {:.2}",
            load.one_min, load.five_min, load.fifteen_min
        )
    }
}

// ========== 便捷函数 ==========

/// 格式化默认输出
pub fn format_default(data: &SystemData) -> String {
    OutputFormatter::format_default(data)
}

/// 格式化友好输出
pub fn format_pretty(data: &SystemData) -> String {
    OutputFormatter::format_pretty(data)
}

/// 格式化启动时间
pub fn format_since(data: &SystemData) -> String {
    OutputFormatter::format_since(data)
}

/// 格式化原始数据
pub fn format_raw(data: &SystemData) -> String {
    OutputFormatter::format_raw(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== 测试辅助函数 ==========
    
    fn create_test_data(uptime: f64, users: u32, load1: f64, load5: f64, load15: f64) -> SystemData {
        SystemData {
            uptime_secs: uptime,
            boot_time: 1700000000,
            users,
            load_avg: LoadAverage {
                one_min: load1,
                five_min: load5,
                fifteen_min: load15,
            },
            current_time: 1700040000,
        }
    }

    // ========== format_uptime_compact 测试 ==========
    
    #[test]
    fn test_format_uptime_compact_zero() {
        let result = OutputFormatter::format_uptime_compact(0.0);
        assert_eq!(result, "up 0 min");
    }

    #[test]
    fn test_format_uptime_compact_minutes() {
        let result = OutputFormatter::format_uptime_compact(300.0);
        assert_eq!(result, "up 5 min");
    }

    #[test]
    fn test_format_uptime_compact_hours() {
        let result = OutputFormatter::format_uptime_compact(7200.0);
        assert_eq!(result, "up  2:00");
    }

    #[test]
    fn test_format_uptime_compact_hours_minutes() {
        let result = OutputFormatter::format_uptime_compact(7380.0);
        assert_eq!(result, "up  2:03");
    }

    #[test]
    fn test_format_uptime_compact_one_day() {
        let result = OutputFormatter::format_uptime_compact(86400.0);
        assert_eq!(result, "up 1 day,  0:00");
    }

    #[test]
    fn test_format_uptime_compact_days() {
        let result = OutputFormatter::format_uptime_compact(172800.0);
        assert_eq!(result, "up 2 days,  0:00");
    }

    #[test]
    fn test_format_uptime_compact_days_hours_minutes() {
        let result = OutputFormatter::format_uptime_compact(183780.0);
        assert_eq!(result, "up 2 days,  3:03");
    }

    #[test]
    fn test_format_uptime_compact_negative() {
        let result = OutputFormatter::format_uptime_compact(-100.0);
        assert_eq!(result, "up 0 min");
    }

    #[test]
    fn test_format_uptime_compact_infinity() {
        let result = OutputFormatter::format_uptime_compact(f64::INFINITY);
        assert_eq!(result, "up 0 min");
    }

    #[test]
    fn test_format_uptime_compact_nan() {
        let result = OutputFormatter::format_uptime_compact(f64::NAN);
        assert_eq!(result, "up 0 min");
    }

    // ========== format_uptime_pretty 测试 ==========

    #[test]
    fn test_format_uptime_pretty_zero() {
        let result = OutputFormatter::format_uptime_pretty(0.0);
        assert_eq!(result, "up less than a minute");
    }

    #[test]
    fn test_format_uptime_pretty_one_minute() {
        let result = OutputFormatter::format_uptime_pretty(60.0);
        assert_eq!(result, "up 1 minute");
    }

    #[test]
    fn test_format_uptime_pretty_minutes() {
        let result = OutputFormatter::format_uptime_pretty(300.0);
        assert_eq!(result, "up 5 minutes");
    }

    #[test]
    fn test_format_uptime_pretty_one_hour() {
        let result = OutputFormatter::format_uptime_pretty(3600.0);
        assert_eq!(result, "up 1 hour");
    }

    #[test]
    fn test_format_uptime_pretty_hours() {
        let result = OutputFormatter::format_uptime_pretty(7200.0);
        assert_eq!(result, "up 2 hours");
    }

    #[test]
    fn test_format_uptime_pretty_hour_minutes() {
        let result = OutputFormatter::format_uptime_pretty(3660.0);
        assert_eq!(result, "up 1 hour, 1 minute");
    }

    #[test]
    fn test_format_uptime_pretty_one_day() {
        let result = OutputFormatter::format_uptime_pretty(86400.0);
        assert_eq!(result, "up 1 day");
    }

    #[test]
    fn test_format_uptime_pretty_days() {
        let result = OutputFormatter::format_uptime_pretty(172800.0);
        assert_eq!(result, "up 2 days");
    }

    #[test]
    fn test_format_uptime_pretty_full() {
        let result = OutputFormatter::format_uptime_pretty(90061.0);
        assert_eq!(result, "up 1 day, 1 hour, 1 minute");
    }

    #[test]
    fn test_format_uptime_pretty_days_hours_minutes() {
        let result = OutputFormatter::format_uptime_pretty(183780.0);
        assert_eq!(result, "up 2 days, 3 hours, 3 minutes");
    }

    // ========== format_users 测试 ==========

    #[test]
    fn test_format_users_zero() {
        let result = OutputFormatter::format_users(0);
        assert_eq!(result, "0 users");
    }

    #[test]
    fn test_format_users_one() {
        let result = OutputFormatter::format_users(1);
        assert_eq!(result, "1 user");
    }

    #[test]
    fn test_format_users_many() {
        let result = OutputFormatter::format_users(100);
        assert_eq!(result, "100 users");
    }

    // ========== format_load_avg 测试 ==========

    #[test]
    fn test_format_load_avg_normal() {
        let load = LoadAverage {
            one_min: 0.5,
            five_min: 0.6,
            fifteen_min: 0.7,
        };
        let result = OutputFormatter::format_load_avg(&load);
        assert_eq!(result, "load average: 0.50, 0.60, 0.70");
    }

    #[test]
    fn test_format_load_avg_zero() {
        let load = LoadAverage {
            one_min: 0.0,
            five_min: 0.0,
            fifteen_min: 0.0,
        };
        let result = OutputFormatter::format_load_avg(&load);
        assert_eq!(result, "load average: 0.00, 0.00, 0.00");
    }

    #[test]
    fn test_format_load_avg_high() {
        let load = LoadAverage {
            one_min: 10.5,
            five_min: 15.6,
            fifteen_min: 20.7,
        };
        let result = OutputFormatter::format_load_avg(&load);
        assert_eq!(result, "load average: 10.50, 15.60, 20.70");
    }

    // ========== format_default 测试 ==========

    #[test]
    fn test_format_default_one_user() {
        let data = create_test_data(3600.0, 1, 0.5, 0.6, 0.7);
        let result = format_default(&data);
        assert!(result.contains("1 user"));
        assert!(result.contains("load average: 0.50, 0.60, 0.70"));
    }

    #[test]
    fn test_format_default_many_users() {
        let data = create_test_data(3600.0, 100, 0.5, 0.6, 0.7);
        let result = format_default(&data);
        assert!(result.contains("100 users"));
    }

    #[test]
    fn test_format_default_contains_time() {
        let data = create_test_data(3600.0, 1, 0.5, 0.6, 0.7);
        let result = format_default(&data);
        // 应该包含时间格式 HH:MM:SS
        assert!(result.contains(":"));
    }

    #[test]
    fn test_format_default_contains_uptime() {
        let data = create_test_data(7200.0, 1, 0.5, 0.6, 0.7);
        let result = format_default(&data);
        assert!(result.contains("up"));
    }

    // ========== format_pretty 测试 ==========

    #[test]
    fn test_format_pretty_basic() {
        let data = create_test_data(3600.0, 1, 0.5, 0.6, 0.7);
        let result = format_pretty(&data);
        assert_eq!(result, "up 1 hour");
    }

    #[test]
    fn test_format_pretty_complex() {
        let data = create_test_data(90061.0, 1, 0.5, 0.6, 0.7);
        let result = format_pretty(&data);
        assert_eq!(result, "up 1 day, 1 hour, 1 minute");
    }

    // ========== format_since 测试 ==========

    #[test]
    fn test_format_since_format() {
        let data = create_test_data(3600.0, 1, 0.5, 0.6, 0.7);
        let result = format_since(&data);
        // 应该包含日期和时间分隔符
        assert!(result.contains("-"));
        assert!(result.contains(":"));
        assert_eq!(result.len(), 19); // "YYYY-MM-DD HH:MM:SS"
    }

    // ========== format_raw 测试 ==========

    #[test]
    fn test_format_raw_normal() {
        let data = create_test_data(3600.0, 2, 0.5, 0.6, 0.7);
        let result = format_raw(&data);
        assert!(result.contains("1700040000")); // current_time
        assert!(result.contains("3600.000000")); // uptime
        assert!(result.contains(" 2 ")); // users
        assert!(result.contains("0.50"));
        assert!(result.contains("0.60"));
        assert!(result.contains("0.70"));
    }

    #[test]
    fn test_format_raw_zero_uptime() {
        let data = create_test_data(0.0, 0, 0.0, 0.0, 0.0);
        let result = format_raw(&data);
        assert!(result.contains("0.000000"));
    }

    #[test]
    fn test_format_raw_infinity_uptime() {
        let data = create_test_data(f64::INFINITY, 2, 0.5, 0.6, 0.7);
        let result = format_raw(&data);
        assert!(result.contains("0.000000"));
    }

    #[test]
    fn test_format_raw_nan_uptime() {
        let data = create_test_data(f64::NAN, 2, 0.5, 0.6, 0.7);
        let result = format_raw(&data);
        assert!(result.contains("0.000000"));
    }

    // ========== format_timestamp 测试 ==========

    #[test]
    fn test_format_timestamp_epoch_zero() {
        let formatted = OutputFormatter::format_timestamp(0);
        // 应该是 1970-01-01 的某个时间（取决于时区）
        assert!(formatted.contains("1970") || formatted.contains("1969"));
    }

    #[test]
    fn test_format_timestamp_known_value() {
        let timestamp = 1609459200; // 2021-01-01 00:00:00 UTC
        let formatted = OutputFormatter::format_timestamp(timestamp);
        // 根据时区可能是 2020-12-31 或 2021-01-01
        assert!(formatted.contains("2021") || formatted.contains("2020"));
    }

    #[test]
    fn test_format_timestamp_length() {
        let timestamp = 1609459200;
        let formatted = OutputFormatter::format_timestamp(timestamp);
        // 格式应该是 "YYYY-MM-DD HH:MM:SS"，长度为 19
        assert_eq!(formatted.len(), 19);
    }

    // ========== 集成测试 ==========

    #[test]
    fn test_all_formats_with_same_data() {
        let data = create_test_data(7380.0, 2, 0.5, 0.6, 0.7);
        
        let default = format_default(&data);
        let pretty = format_pretty(&data);
        let since = format_since(&data);
        let raw = format_raw(&data);
        
        // 所有格式都应该产生非空输出
        assert!(!default.is_empty());
        assert!(!pretty.is_empty());
        assert!(!since.is_empty());
        assert!(!raw.is_empty());
        
        // 验证基本内容
        assert!(default.contains("up"));
        assert!(pretty.contains("up"));
        assert!(since.contains("-"));
        assert!(raw.contains("1700040000"));
    }
}