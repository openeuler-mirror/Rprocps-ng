//! 输出格式化模块
//!
//! 根据显示模式格式化输出。

use crate::types::{DisplayMode, UptimeInfo};
use chrono::{DateTime, Local, TimeZone, Timelike};

/// 输出格式化器
pub struct Formatter {
    /// 显示模式
    mode: DisplayMode,
}

impl Formatter {
    /// 创建新的格式化器
    ///
    /// # 参数
    ///
    /// * `mode` - 显示模式
    ///
    /// # 示例
    ///
    /// ```rust
    /// use uptime::formatter::Formatter;
    /// use uptime::types::DisplayMode;
    ///
    /// let formatter = Formatter::new(DisplayMode::Standard);
    /// ```
    pub fn new(mode: DisplayMode) -> Self {
        Self { mode }
    }

    /// 格式化输出
    ///
    /// 根据显示模式分发到相应的格式化方法。
    ///
    /// # 参数
    ///
    /// * `info` - 系统运行时间数据
    ///
    /// # 返回
    ///
    /// 格式化后的字符串。
    pub fn format(&self, info: &UptimeInfo) -> String {
        match self.mode {
            DisplayMode::Standard => self.format_standard(info),
            DisplayMode::Pretty => self.format_pretty(info),
            DisplayMode::Since => self.format_since(info),
            DisplayMode::Raw => self.format_raw(info),
        }
    }

    /// 格式化标准输出
    ///
    /// 格式: " HH:MM:SS up X days, HH:MM, N users, load average: X.XX, X.XX, X.XX"
    fn format_standard(&self, info: &UptimeInfo) -> String {
        let (h, m, s) = self.get_current_hms();
        let uptime = self.format_uptime_human(info.uptime_secs);
        let users = self.format_users(info.user_count);
        let load = format!(
            "load average: {:.2}, {:.2}, {:.2}",
            info.load1, info.load5, info.load15
        );

        format!(" {h:02}:{m:02}:{s:02} {uptime},  {users},  {load}")
    }

    /// 格式化 pretty 输出
    ///
    /// 格式: "up X days, Y hours, Z minutes"
    fn format_pretty(&self, info: &UptimeInfo) -> String {
        let secs = if info.uptime_secs.is_finite() && info.uptime_secs >= 0.0 {
            info.uptime_secs as u64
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

    /// 格式化 since 输出
    ///
    /// 格式: "YYYY-MM-DD HH:MM:SS"
    fn format_since(&self, info: &UptimeInfo) -> String {
        let datetime = Local
            .timestamp_opt(info.boot_time, 0)
            .single()
            .unwrap_or_else(Local::now);

        datetime.format("%Y-%m-%d %H:%M:%S").to_string()
    }

    /// 格式化 raw 输出
    ///
    /// 格式: 仅输出系统运行时间的秒数
    fn format_raw(&self, info: &UptimeInfo) -> String {
        let uptime = if info.uptime_secs.is_finite() {
            info.uptime_secs
        } else {
            0.0
        };

        format!("{:.0}", uptime)
    }

    /// 格式化运行时间为人类可读格式
    ///
    /// # 示例
    /// - "up 2 days, 3:45"
    /// - "up 1:23"
    /// - "up 5 min"
    fn format_uptime_human(&self, uptime_secs: f64) -> String {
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

    /// 格式化用户数
    ///
    /// # 示例
    /// - "1 user"
    /// - "2 users"
    fn format_users(&self, count: usize) -> String {
        if count == 1 {
            "1 user".to_string()
        } else {
            format!("{count} users")
        }
    }

    /// 获取当前时间的时分秒
    fn get_current_hms(&self) -> (u32, u32, u32) {
        let local: DateTime<Local> = Local::now();
        (local.hour(), local.minute(), local.second())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_info() -> UptimeInfo {
        UptimeInfo {
            uptime_secs: 7380.0, // 2 hours, 3 minutes
            boot_time: 1700000000,
            user_count: 2,
            load1: 0.5,
            load5: 0.6,
            load15: 0.7,
        }
    }

    #[test]
    fn test_formatter_new() {
        let formatter = Formatter::new(DisplayMode::Standard);
        assert_eq!(formatter.mode, DisplayMode::Standard);
    }

    #[test]
    fn test_format_standard() {
        let formatter = Formatter::new(DisplayMode::Standard);
        let info = create_test_info();
        let result = formatter.format(&info);

        assert!(result.contains("up"));
        assert!(result.contains("2 users"));
        assert!(result.contains("load average"));
    }

    #[test]
    fn test_format_pretty() {
        let formatter = Formatter::new(DisplayMode::Pretty);
        let info = create_test_info();
        let result = formatter.format(&info);

        assert!(result.contains("up"));
        assert!(result.contains("hours"));
        assert!(result.contains("minutes"));
    }

    #[test]
    fn test_format_since() {
        let formatter = Formatter::new(DisplayMode::Since);
        let info = create_test_info();
        let result = formatter.format(&info);

        assert!(result.contains("-"));
        assert!(result.contains(":"));
        assert_eq!(result.len(), 19); // "YYYY-MM-DD HH:MM:SS"
    }

    #[test]
    fn test_format_raw() {
        let formatter = Formatter::new(DisplayMode::Raw);
        let info = create_test_info();
        let result = formatter.format(&info);

        assert!(result.contains("7380"));
    }

    #[test]
    fn test_format_users_one() {
        let formatter = Formatter::new(DisplayMode::Standard);
        let result = formatter.format_users(1);
        assert_eq!(result, "1 user");
    }

    #[test]
    fn test_format_users_many() {
        let formatter = Formatter::new(DisplayMode::Standard);
        let result = formatter.format_users(100);
        assert_eq!(result, "100 users");
    }

    #[test]
    fn test_format_uptime_human_days() {
        let formatter = Formatter::new(DisplayMode::Standard);
        let result = formatter.format_uptime_human(86400.0);
        assert!(result.contains("1 day"));
    }

    #[test]
    fn test_format_uptime_human_hours() {
        let formatter = Formatter::new(DisplayMode::Standard);
        let result = formatter.format_uptime_human(7200.0);
        assert!(result.contains("up"));
        assert!(result.contains(":"));
    }

    #[test]
    fn test_format_uptime_human_minutes() {
        let formatter = Formatter::new(DisplayMode::Standard);
        let result = formatter.format_uptime_human(300.0);
        assert!(result.contains("min"));
    }

    #[test]
    fn test_format_pretty_zero() {
        let formatter = Formatter::new(DisplayMode::Pretty);
        let mut info = create_test_info();
        info.uptime_secs = 0.0;
        let result = formatter.format(&info);
        assert_eq!(result, "up less than a minute");
    }

    #[test]
    fn test_format_raw_infinity() {
        let formatter = Formatter::new(DisplayMode::Raw);
        let mut info = create_test_info();
        info.uptime_secs = f64::INFINITY;
        let result = formatter.format(&info);
        assert_eq!(result, "0");
    }

    #[test]
    fn test_all_modes() {
        let info = create_test_info();
        let modes = vec![
            DisplayMode::Standard,
            DisplayMode::Pretty,
            DisplayMode::Since,
            DisplayMode::Raw,
        ];

        for mode in modes {
            let formatter = Formatter::new(mode);
            let result = formatter.format(&info);
            assert!(!result.is_empty());
        }
    }
}
