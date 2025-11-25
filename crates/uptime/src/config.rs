//! 配置模块
//! 
//! 定义命令行配置和输出模式

use crate::cli::Cli;

/// 命令行配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 输出模式
    pub output_mode: OutputMode,
    /// 是否使用容器模式
    pub container_mode: bool,
    /// 是否显示帮助
    #[allow(dead_code)]
    pub help: bool,
    /// 是否显示版本
    #[allow(dead_code)]
    pub version: bool,
}

/// 输出模式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// 默认模式：完整信息
    Default,
    /// 友好格式 (-p, --pretty)
    Pretty,
    /// 启动时间 (-s, --since)
    Since,
    /// 原始数据 (-r, --raw)
    Raw,
}

impl Config {
    /// 从 CLI 参数创建配置
    pub fn from_cli(cli: &Cli) -> Self {
        Self {
            output_mode: OutputMode::from_cli(cli),
            container_mode: cli.container,
            help: cli.help,
            version: cli.version,
        }
    }
}

impl OutputMode {
    /// 从 CLI 参数确定输出模式
    /// 
    /// 优先级：raw > since > pretty > default
    pub fn from_cli(cli: &Cli) -> Self {
        if cli.raw {
            OutputMode::Raw
        } else if cli.since {
            OutputMode::Since
        } else if cli.pretty {
            OutputMode::Pretty
        } else {
            OutputMode::Default
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== OutputMode 测试 ==========

    #[test]
    fn test_output_mode_default() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Default);
    }

    #[test]
    fn test_output_mode_pretty() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: false,
            since: false,
            version: false,
        };
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Pretty);
    }

    #[test]
    fn test_output_mode_since() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: true,
            version: false,
        };
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Since);
    }

    #[test]
    fn test_output_mode_raw() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: true,
            since: false,
            version: false,
        };
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Raw);
    }

    #[test]
    fn test_output_mode_priority_raw_over_since() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: true,
            since: true,
            version: false,
        };
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Raw);
    }

    #[test]
    fn test_output_mode_priority_raw_over_pretty() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: true,
            since: false,
            version: false,
        };
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Raw);
    }

    #[test]
    fn test_output_mode_priority_since_over_pretty() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: false,
            since: true,
            version: false,
        };
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Since);
    }

    #[test]
    fn test_output_mode_priority_all_flags() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: true,
            since: true,
            version: false,
        };
        // raw 优先级最高
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Raw);
    }

    #[test]
    fn test_output_mode_copy() {
        let mode = OutputMode::Pretty;
        let copied = mode;
        assert_eq!(mode, copied);
    }

    #[test]
    fn test_output_mode_clone() {
        let mode = OutputMode::Since;
        let cloned = mode.clone();
        assert_eq!(mode, cloned);
    }

    #[test]
    fn test_output_mode_debug() {
        let mode = OutputMode::Raw;
        let debug_str = format!("{:?}", mode);
        assert!(debug_str.contains("Raw"));
    }

    #[test]
    fn test_output_mode_equality() {
        assert_eq!(OutputMode::Default, OutputMode::Default);
        assert_eq!(OutputMode::Pretty, OutputMode::Pretty);
        assert_eq!(OutputMode::Since, OutputMode::Since);
        assert_eq!(OutputMode::Raw, OutputMode::Raw);
    }

    #[test]
    fn test_output_mode_inequality() {
        assert_ne!(OutputMode::Default, OutputMode::Pretty);
        assert_ne!(OutputMode::Pretty, OutputMode::Since);
        assert_ne!(OutputMode::Since, OutputMode::Raw);
    }

    // ========== Config 测试 ==========

    #[test]
    fn test_config_from_cli_default() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.output_mode, OutputMode::Default);
        assert!(!config.container_mode);
        assert!(!config.help);
        assert!(!config.version);
    }

    #[test]
    fn test_config_from_cli_pretty() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: false,
            since: false,
            version: false,
        };
        let config = Config::from_cli(&cli);
        assert_eq!(config.output_mode, OutputMode::Pretty);
    }

    #[test]
    fn test_config_from_cli_with_container() {
        let cli = Cli {
            help: false,
            container: true,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        let config = Config::from_cli(&cli);
        assert!(config.container_mode);
    }

    #[test]
    fn test_config_from_cli_with_help_flag() {
        let cli = Cli {
            help: true,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        let config = Config::from_cli(&cli);
        assert!(config.help);
    }

    #[test]
    fn test_config_from_cli_with_version_flag() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: true,
        };
        let config = Config::from_cli(&cli);
        assert!(config.version);
    }

    #[test]
    fn test_config_clone() {
        let config = Config {
            output_mode: OutputMode::Pretty,
            container_mode: true,
            help: false,
            version: false,
        };
        let cloned = config.clone();
        assert_eq!(config.output_mode, cloned.output_mode);
        assert_eq!(config.container_mode, cloned.container_mode);
        assert_eq!(config.help, cloned.help);
        assert_eq!(config.version, cloned.version);
    }

    #[test]
    fn test_config_debug() {
        let config = Config {
            output_mode: OutputMode::Raw,
            container_mode: false,
            help: false,
            version: false,
        };
        let debug_str = format!("{:?}", config);
        assert!(!debug_str.is_empty());
        assert!(debug_str.contains("Raw"));
    }
}