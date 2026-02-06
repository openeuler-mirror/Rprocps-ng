//! 配置管理模块
//!
//! 本模块负责将命令行参数转换为内部运行时配置。
//! 配置包括显示模式和容器模式标志。

use crate::cli::Cli;
use crate::types::DisplayMode;

/// 运行时配置
///
/// 包含 uptime 工具的所有运行时配置选项。
#[derive(Debug, Clone)]
pub struct Config {
    /// 显示模式
    pub display_mode: DisplayMode,

    /// 是否为容器模式
    pub container_mode: bool,
}

impl Config {
    /// 从 CLI 参数构建配置
    ///
    /// 将命令行参数转换为内部配置对象。
    /// 当多个显示模式同时指定时，按照优先级选择：raw > since > pretty > standard。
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
    ///     container: false,
    ///     pretty: true,
    ///     raw: false,
    ///     since: false,
    /// };
    /// let config = Config::from_cli(&cli);
    /// ```
    pub fn from_cli(cli: &Cli) -> Self {
        let display_mode = if cli.raw {
            DisplayMode::Raw
        } else if cli.since {
            DisplayMode::Since
        } else if cli.pretty {
            DisplayMode::Pretty
        } else {
            DisplayMode::Standard
        };

        Self {
            display_mode,
            container_mode: cli.container,
        }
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
            container: false,
            pretty: false,
            raw: false,
            since: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Standard);
        assert!(!config.container_mode);
    }

    #[test]
    fn test_config_from_cli_pretty() {
        let cli = Cli {
            help: false,
            version: false,
            container: false,
            pretty: true,
            raw: false,
            since: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Pretty);
        assert!(!config.container_mode);
    }

    #[test]
    fn test_config_from_cli_since() {
        let cli = Cli {
            help: false,
            version: false,
            container: false,
            pretty: false,
            raw: false,
            since: true,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Since);
        assert!(!config.container_mode);
    }

    #[test]
    fn test_config_from_cli_raw() {
        let cli = Cli {
            help: false,
            version: false,
            container: false,
            pretty: false,
            raw: true,
            since: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Raw);
        assert!(!config.container_mode);
    }

    #[test]
    fn test_config_from_cli_with_container() {
        let cli = Cli {
            help: false,
            version: false,
            container: true,
            pretty: false,
            raw: false,
            since: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Standard);
        assert!(config.container_mode);
    }

    #[test]
    fn test_config_from_cli_container_with_pretty() {
        let cli = Cli {
            help: false,
            version: false,
            container: true,
            pretty: true,
            raw: false,
            since: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Pretty);
        assert!(config.container_mode);
    }

    // ========== 显示模式优先级测试 ==========

    #[test]
    fn test_display_mode_priority_raw_over_since() {
        let cli = Cli {
            help: false,
            version: false,
            container: false,
            pretty: false,
            raw: true,
            since: true,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Raw);
    }

    #[test]
    fn test_display_mode_priority_raw_over_pretty() {
        let cli = Cli {
            help: false,
            version: false,
            container: false,
            pretty: true,
            raw: true,
            since: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Raw);
    }

    #[test]
    fn test_display_mode_priority_since_over_pretty() {
        let cli = Cli {
            help: false,
            version: false,
            container: false,
            pretty: true,
            raw: false,
            since: true,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Since);
    }

    #[test]
    fn test_display_mode_priority_all_flags() {
        let cli = Cli {
            help: false,
            version: false,
            container: false,
            pretty: true,
            raw: true,
            since: true,
        };
        let config = Config::from_cli(&cli);
        // raw 优先级最高
        assert_eq!(config.display_mode, DisplayMode::Raw);
    }

    #[test]
    fn test_display_mode_priority_raw_over_all() {
        let cli = Cli {
            help: false,
            version: false,
            container: true,
            pretty: true,
            raw: true,
            since: true,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.display_mode, DisplayMode::Raw);
        assert!(config.container_mode);
    }

    // ========== Config 结构体测试 ==========

    #[test]
    fn test_config_clone() {
        let config = Config {
            display_mode: DisplayMode::Pretty,
            container_mode: true,
        };
        let cloned = config.clone();
        assert_eq!(config.display_mode, cloned.display_mode);
        assert_eq!(config.container_mode, cloned.container_mode);
    }

    #[test]
    fn test_config_debug() {
        let config = Config {
            display_mode: DisplayMode::Raw,
            container_mode: false,
        };
        let debug_str = format!("{config:?}");
        assert!(!debug_str.is_empty());
        assert!(debug_str.contains("Raw"));
    }

    #[test]
    fn test_config_all_display_modes() {
        let modes = vec![
            (DisplayMode::Standard, false, false, false),
            (DisplayMode::Pretty, true, false, false),
            (DisplayMode::Since, false, false, true),
            (DisplayMode::Raw, false, true, false),
        ];

        for (expected_mode, pretty, raw, since) in modes {
            let cli = Cli {
                help: false,
                version: false,
                container: false,
                pretty,
                raw,
                since,
            };
            let config = Config::from_cli(&cli);
            assert_eq!(config.display_mode, expected_mode);
        }
    }

    #[test]
    fn test_config_container_mode_independent() {
        // 容器模式应该独立于显示模式
        let display_modes = vec![
            (false, false, false), // Standard
            (true, false, false),  // Pretty
            (false, false, true),  // Since
            (false, true, false),  // Raw
        ];

        for (pretty, raw, since) in display_modes {
            let cli = Cli {
                help: false,
                version: false,
                container: true,
                pretty,
                raw,
                since,
            };
            let config = Config::from_cli(&cli);
            assert!(config.container_mode);
        }
    }

    #[test]
    fn test_config_struct_size() {
        use std::mem::size_of;
        // 确保结构体大小合理
        assert!(size_of::<Config>() <= 16);
    }
}
