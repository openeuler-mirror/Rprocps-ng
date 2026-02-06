//! 配置管理模块
//!
//! 本模块负责将命令行参数转换为内部运行时配置。
//! 配置包括显示模式。

use crate::cli::Cli;
use crate::types::DisplayMode;

/// 运行时配置
///
/// 包含 uptime 工具的所有运行时配置选项。
#[derive(Debug, Clone)]
pub struct Config {
    /// 显示模式
    pub display_mode: DisplayMode,
}

impl Config {
    /// 从 CLI 参数构建配置
    ///
    /// 将命令行参数转换为内部配置对象。
    /// 当多个显示模式同时指定时，按照优先级选择：since > pretty > standard。
    ///
    /// # 参数
    ///
    /// * `cli` - 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// 构建好的配置对象
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use uptime::cli::Cli;
    /// use uptime::config::Config;
    ///
    /// let cli = Cli {
    ///     help: false,
    ///     version: false,
    ///     pretty: true,
    ///     since: false,
    /// };
    /// let config = Config::from_cli(&cli);
    /// ```
    pub fn from_cli(cli: &Cli) -> Self {
        let display_mode = if cli.since {
            DisplayMode::Since
        } else if cli.pretty {
            DisplayMode::Pretty
        } else {
            DisplayMode::Standard
        };

        Self { display_mode }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DisplayMode;

    // ========== Config 测试 ==========

    #[test]
    fn test_config_from_cli_default() {
        let cli = Cli {
            help: false,
            version: false,
            pretty: false,
            since: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Standard);
    }

    #[test]
    fn test_config_from_cli_pretty() {
        let cli = Cli {
            help: false,
            version: false,
            pretty: true,
            since: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Pretty);
    }

    #[test]
    fn test_config_from_cli_since() {
        let cli = Cli {
            help: false,
            version: false,
            pretty: false,
            since: true,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Since);
    }

    // ========== 显示模式优先级测试 ==========

    #[test]
    fn test_display_mode_priority_since_over_pretty() {
        let cli = Cli {
            help: false,
            version: false,
            pretty: true,
            since: true,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Since);
    }

    // ========== Config 结构体测试 ==========

    #[test]
    fn test_config_clone() {
        let config = Config {
            display_mode: DisplayMode::Pretty,
        };
        let cloned = config.clone();
        assert_eq!(config.display_mode, cloned.display_mode);
    }

    #[test]
    fn test_config_debug() {
        let config = Config {
            display_mode: DisplayMode::Since,
        };
        let debug_str = format!("{config:?}");
        assert!(!debug_str.is_empty());
        assert!(debug_str.contains("Since"));
    }

    #[test]
    fn test_config_all_display_modes() {
        let modes = vec![
            (DisplayMode::Standard, false, false),
            (DisplayMode::Pretty, true, false),
            (DisplayMode::Since, false, true),
        ];

        for (expected_mode, pretty, since) in modes {
            let cli = Cli {
                help: false,
                version: false,
                pretty,
                since,
            };
            let config = Config::from_cli(&cli);
            assert_eq!(config.display_mode, expected_mode);
        }
    }

    #[test]
    fn test_config_struct_size() {
        use std::mem::size_of;
        // 确保结构体大小合理
        assert!(size_of::<Config>() <= 16);
    }
}
