//! 配置管理模块
//!
//! 本模块负责配置的验证和管理，从命令行参数创建配置对象。

use crate::cli::Cli;
use std::path::PathBuf;
use thiserror::Error;

/// 配置结构体
///
/// 存储 tload 运行时的所有配置参数
#[derive(Debug, Clone)]
pub struct Config {
    /// 更新延迟（秒）
    pub delay: u64,

    /// 垂直缩放因子
    pub scale: Option<f64>,

    /// TTY 设备路径（可选）
    pub tty_path: Option<PathBuf>,
}

impl Config {
    /// 从命令行参数创建配置
    ///
    /// 验证所有参数的有效性，如果参数无效则返回错误
    ///
    /// # 参数
    ///
    /// - `cli`: 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// - `Ok(Config)`: 有效的配置对象
    /// - `Err(ConfigError)`: 配置无效
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::cli::Cli;
    /// use tload::config::Config;
    ///
    /// let cli = Cli::parse_args();
    /// let config = Config::from_cli(cli)?;
    /// # Ok::<(), tload::config::ConfigError>(())
    /// ```
    pub fn from_cli(cli: Cli) -> Result<Self, ConfigError> {
        // 验证延迟值
        if cli.delay == 0 {
            return Err(ConfigError::InvalidDelay);
        }

        // 验证缩放值
        if let Some(scale) = cli.scale {
            if scale == 0 {
                return Err(ConfigError::InvalidScale);
            }
        }

        // 验证 TTY 路径（如果提供）
        let tty_path = if let Some(tty) = cli.tty {
            let path = PathBuf::from(tty);
            if !path.exists() {
                return Err(ConfigError::TtyNotFound(path));
            }
            Some(path)
        } else {
            None
        };

        Ok(Config {
            delay: cli.delay,
            scale: cli.scale.map(|s| s as f64),
            tty_path,
        })
    }
}

/// 配置错误类型
///
/// 表示配置验证过程中可能出现的错误
#[derive(Debug, Error)]
pub enum ConfigError {
    /// 延迟值无效（必须大于 0）
    #[error("延迟值必须大于 0")]
    InvalidDelay,

    /// 缩放值无效（必须大于 0）
    #[error("缩放值必须大于 0")]
    InvalidScale,

    /// TTY 设备不存在
    #[error("TTY 设备不存在: {0}")]
    TtyNotFound(PathBuf),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;

    /// 辅助函数：创建测试用的 Cli 实例
    fn create_cli(delay: u64, scale: Option<u32>, tty: Option<String>) -> Cli {
        Cli {
            delay,
            scale,
            tty,
            help: false,
            version: false,
        }
    }

    // ==================== 有效配置测试 ====================

    #[test]
    fn test_from_cli_valid_default() {
        let cli = create_cli(5, None, None);
        let config = Config::from_cli(cli).unwrap();
        assert_eq!(config.delay, 5);
        assert!(config.scale.is_none());
        assert!(config.tty_path.is_none());
    }

    #[test]
    fn test_from_cli_valid_custom_delay() {
        let cli = create_cli(10, Some(1), None);
        let config = Config::from_cli(cli).unwrap();
        assert_eq!(config.delay, 10);
    }

    #[test]
    fn test_from_cli_valid_custom_scale() {
        let cli = create_cli(5, Some(3), None);
        let config = Config::from_cli(cli).unwrap();
        assert_eq!(config.scale, Some(3.0));
    }

    #[test]
    fn test_from_cli_valid_large_values() {
        let cli = create_cli(100, Some(50), None);
        let config = Config::from_cli(cli).unwrap();
        assert_eq!(config.delay, 100);
        assert_eq!(config.scale, Some(50.0));
    }

    // ==================== 无效延迟值测试 ====================

    #[test]
    fn test_from_cli_invalid_delay_zero() {
        let cli = create_cli(0, Some(1), None);
        let result = Config::from_cli(cli);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ConfigError::InvalidDelay));
    }

    // ==================== 无效缩放值测试 ====================

    #[test]
    fn test_from_cli_invalid_scale_zero() {
        let cli = create_cli(5, Some(0), None);
        let result = Config::from_cli(cli);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ConfigError::InvalidScale));
    }

    // ==================== TTY 路径测试 ====================

    #[test]
    fn test_from_cli_tty_not_found() {
        let cli = create_cli(5, Some(1), Some("/dev/nonexistent_tty_12345".to_string()));
        let result = Config::from_cli(cli);
        assert!(result.is_err());
        match result.unwrap_err() {
            ConfigError::TtyNotFound(path) => {
                assert_eq!(path, PathBuf::from("/dev/nonexistent_tty_12345"));
            }
            _ => panic!("Expected TtyNotFound error"),
        }
    }

    #[test]
    fn test_from_cli_tty_exists() {
        // 使用 /dev/null 作为存在的设备
        let cli = create_cli(5, Some(1), Some("/dev/null".to_string()));
        let config = Config::from_cli(cli).unwrap();
        assert_eq!(config.tty_path, Some(PathBuf::from("/dev/null")));
    }

    // ==================== 组合测试 ====================

    #[test]
    fn test_from_cli_all_valid() {
        let cli = create_cli(3, Some(2), Some("/dev/null".to_string()));
        let config = Config::from_cli(cli).unwrap();
        assert_eq!(config.delay, 3);
        assert_eq!(config.scale, Some(2.0));
        assert_eq!(config.tty_path, Some(PathBuf::from("/dev/null")));
    }

    // ==================== 错误消息测试 ====================

    #[test]
    fn test_error_display_invalid_delay() {
        let error = ConfigError::InvalidDelay;
        let message = format!("{}", error);
        assert!(message.contains("延迟值必须大于 0"));
    }

    #[test]
    fn test_error_display_invalid_scale() {
        let error = ConfigError::InvalidScale;
        let message = format!("{}", error);
        assert!(message.contains("缩放值必须大于 0"));
    }

    #[test]
    fn test_error_display_tty_not_found() {
        let error = ConfigError::TtyNotFound(PathBuf::from("/dev/test"));
        let message = format!("{}", error);
        assert!(message.contains("TTY 设备不存在"));
        assert!(message.contains("/dev/test"));
    }
}
