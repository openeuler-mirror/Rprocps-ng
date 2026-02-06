//! 类型定义模块
//!
//! 定义 uptime 工具使用的核心数据类型。

/// 显示模式枚举
///
/// 定义 uptime 工具支持的不同输出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub enum DisplayMode {
    /// 标准格式（默认）
    ///
    /// 显示完整的系统信息，包括当前时间、运行时间、用户数和负载平均值。
    #[default]
    Standard,

    /// Pretty 格式
    ///
    /// 以友好的格式显示运行时间，例如 "up 10 days, 3 hours, 45 minutes"。
    Pretty,

    /// Since 格式
    ///
    /// 显示系统启动时间，格式为 "YYYY-MM-DD HH:MM:SS"。
    Since,

    /// Raw 格式
    ///
    /// 仅输出系统运行时间的秒数。
    Raw,
}

/// 系统运行时间数据
///
/// 包含 uptime 工具需要显示的所有系统信息。
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct UptimeInfo {
    /// 系统运行时间（秒）
    pub uptime_secs: f64,

    /// 系统启动时间（Unix 时间戳）
    pub boot_time: i64,

    /// 登录用户数
    pub user_count: usize,

    /// 1 分钟负载平均值
    pub load1: f64,

    /// 5 分钟负载平均值
    pub load5: f64,

    /// 15 分钟负载平均值
    pub load15: f64,
}

impl Default for UptimeInfo {
    fn default() -> Self {
        Self {
            uptime_secs: 0.0,
            boot_time: 0,
            user_count: 0,
            load1: 0.0,
            load5: 0.0,
            load15: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== DisplayMode 测试 ==========

    #[test]
    fn test_display_mode_default() {
        let mode = DisplayMode::default();
        assert_eq!(mode, DisplayMode::Standard);
    }

    #[test]
    fn test_display_mode_variants() {
        let standard = DisplayMode::Standard;
        let pretty = DisplayMode::Pretty;
        let since = DisplayMode::Since;
        let raw = DisplayMode::Raw;

        assert_eq!(standard, DisplayMode::Standard);
        assert_eq!(pretty, DisplayMode::Pretty);
        assert_eq!(since, DisplayMode::Since);
        assert_eq!(raw, DisplayMode::Raw);
    }

    #[test]
    fn test_display_mode_equality() {
        assert_eq!(DisplayMode::Standard, DisplayMode::Standard);
        assert_eq!(DisplayMode::Pretty, DisplayMode::Pretty);
        assert_eq!(DisplayMode::Since, DisplayMode::Since);
        assert_eq!(DisplayMode::Raw, DisplayMode::Raw);
    }

    #[test]
    fn test_display_mode_inequality() {
        assert_ne!(DisplayMode::Standard, DisplayMode::Pretty);
        assert_ne!(DisplayMode::Pretty, DisplayMode::Since);
        assert_ne!(DisplayMode::Since, DisplayMode::Raw);
        assert_ne!(DisplayMode::Raw, DisplayMode::Standard);
    }

    #[test]
    fn test_display_mode_copy() {
        let mode = DisplayMode::Pretty;
        let copied = mode;
        assert_eq!(mode, copied);
    }

    #[test]
    fn test_display_mode_clone() {
        let mode = DisplayMode::Since;
        let cloned = mode.clone();
        assert_eq!(mode, cloned);
    }

    #[test]
    fn test_display_mode_debug() {
        let mode = DisplayMode::Raw;
        let debug_str = format!("{mode:?}");
        assert!(debug_str.contains("Raw"));
    }

    // ========== UptimeInfo 测试 ==========

    #[test]
    fn test_uptime_info_default() {
        let info = UptimeInfo::default();
        assert_eq!(info.uptime_secs, 0.0);
        assert_eq!(info.boot_time, 0);
        assert_eq!(info.user_count, 0);
        assert_eq!(info.load1, 0.0);
        assert_eq!(info.load5, 0.0);
        assert_eq!(info.load15, 0.0);
    }

    #[test]
    fn test_uptime_info_creation() {
        let info = UptimeInfo {
            uptime_secs: 86400.5,
            boot_time: 1704067200,
            user_count: 3,
            load1: 0.15,
            load5: 0.10,
            load15: 0.05,
        };

        assert_eq!(info.uptime_secs, 86400.5);
        assert_eq!(info.boot_time, 1704067200);
        assert_eq!(info.user_count, 3);
        assert_eq!(info.load1, 0.15);
        assert_eq!(info.load5, 0.10);
        assert_eq!(info.load15, 0.05);
    }

    #[test]
    fn test_uptime_info_clone() {
        let info = UptimeInfo {
            uptime_secs: 3600.0,
            boot_time: 1704067200,
            user_count: 1,
            load1: 0.5,
            load5: 0.4,
            load15: 0.3,
        };

        let cloned = info.clone();
        assert_eq!(info.uptime_secs, cloned.uptime_secs);
        assert_eq!(info.boot_time, cloned.boot_time);
        assert_eq!(info.user_count, cloned.user_count);
        assert_eq!(info.load1, cloned.load1);
        assert_eq!(info.load5, cloned.load5);
        assert_eq!(info.load15, cloned.load15);
    }

    #[test]
    fn test_uptime_info_debug() {
        let info = UptimeInfo {
            uptime_secs: 1000.0,
            boot_time: 1704067200,
            user_count: 2,
            load1: 1.0,
            load5: 0.8,
            load15: 0.6,
        };

        let debug_str = format!("{info:?}");
        assert!(!debug_str.is_empty());
        assert!(debug_str.contains("uptime_secs"));
        assert!(debug_str.contains("boot_time"));
        assert!(debug_str.contains("user_count"));
    }

    #[test]
    fn test_uptime_info_with_zero_users() {
        let info = UptimeInfo {
            uptime_secs: 100.0,
            boot_time: 1704067200,
            user_count: 0,
            load1: 0.0,
            load5: 0.0,
            load15: 0.0,
        };

        assert_eq!(info.user_count, 0);
    }

    #[test]
    fn test_uptime_info_with_large_uptime() {
        let info = UptimeInfo {
            uptime_secs: 8640000.0, // 100 天
            boot_time: 1704067200,
            user_count: 5,
            load1: 2.5,
            load5: 2.0,
            load15: 1.5,
        };

        assert_eq!(info.uptime_secs, 8640000.0);
    }

    #[test]
    fn test_uptime_info_with_negative_boot_time() {
        let info = UptimeInfo {
            uptime_secs: 1000.0,
            boot_time: -1,
            user_count: 1,
            load1: 0.1,
            load5: 0.1,
            load15: 0.1,
        };

        assert_eq!(info.boot_time, -1);
    }
}
