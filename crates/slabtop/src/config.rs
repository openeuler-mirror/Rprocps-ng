//! 运行时配置模块
//!
//! 本模块定义了 slabtop 的运行时配置结构，负责将命令行参数转换为
//! 内部使用的配置对象。
//!
//! # 示例
//!
//! ```ignore
//! use slabtop::{cli, config::Config};
//!
//! let cli = cli::parse();
//! let config = Config::from_cli(&cli)?;
//! ```

use crate::cli::Cli;
use crate::error::SlabtopError;
use crate::types::{RunMode, SortKey};

/// 默认刷新间隔（秒）
pub const DEFAULT_DELAY: f64 = 3.0;

/// 运行时配置
///
/// 包含 slabtop 运行所需的所有配置参数。
#[derive(Debug, Clone)]
pub struct Config {
    /// 运行模式
    pub mode: RunMode,
    /// 刷新间隔（秒）
    pub delay: f64,
    /// 排序键
    pub sort_key: SortKey,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: RunMode::Interactive,
            delay: DEFAULT_DELAY,
            sort_key: SortKey::default(),
        }
    }
}

impl Config {
    /// 从命令行参数构建配置
    ///
    /// # 参数
    ///
    /// - `cli`: 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// - `Ok(Config)`: 成功构建的配置
    /// - `Err(SlabtopError)`: 参数无效时返回错误
    ///
    /// # 错误
    ///
    /// - 当 delay 值为负数或零时返回 `InvalidArgument` 错误
    /// - 当 sort 字符无效时返回 `InvalidArgument` 错误
    ///
    /// # 示例
    ///
    /// ```ignore
    /// use slabtop::{cli::Cli, config::Config};
    /// use clap::Parser;
    ///
    /// let cli = Cli::try_parse_from(&["slabtop", "-o", "-s", "c"]).unwrap();
    /// let config = Config::from_cli(&cli).unwrap();
    /// assert_eq!(config.mode, RunMode::Once);
    /// ```
    pub fn from_cli(cli: &Cli) -> Result<Self, SlabtopError> {
        // 解析运行模式
        let mode = if cli.once {
            RunMode::Once
        } else {
            RunMode::Interactive
        };

        // 解析刷新间隔
        let delay = cli.delay.unwrap_or(DEFAULT_DELAY);
        if delay <= 0.0 {
            // 格式化延迟值，确保显示小数点（与原生 slabtop 一致）
            let delay_val = cli.delay.unwrap_or(0.0);
            let delay_str = if delay_val.fract() == 0.0 {
                format!("{:.1}", delay_val)
            } else {
                format!("{}", delay_val)
            };
            return Err(SlabtopError::InvalidArgument(
                format!("illegal delay: '{}'", delay_str),
            ));
        }

        // 解析排序键
        let sort_key = if let Some(c) = cli.sort {
            SortKey::from_char(c).ok_or_else(|| {
                SlabtopError::InvalidArgument(format!(
                    "invalid sort key '{}', valid keys are: {}",
                    c,
                    SortKey::all_chars()
                        .iter()
                        .map(|c| c.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            })?
        } else {
            SortKey::default()
        };

        Ok(Self {
            mode,
            delay,
            sort_key,
        })
    }

    /// 创建一次性模式的配置
    ///
    /// 便捷方法，用于创建一次性模式的默认配置。
    pub fn once() -> Self {
        Self {
            mode: RunMode::Once,
            ..Default::default()
        }
    }

    /// 创建交互模式的配置
    ///
    /// 便捷方法，用于创建交互模式的默认配置。
    pub fn interactive() -> Self {
        Self {
            mode: RunMode::Interactive,
            ..Default::default()
        }
    }

    /// 设置刷新间隔
    ///
    /// # 参数
    ///
    /// - `delay`: 刷新间隔（秒）
    ///
    /// # 返回值
    ///
    /// 返回修改后的 Config（用于链式调用）
    pub fn with_delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }

    /// 设置排序键
    ///
    /// # 参数
    ///
    /// - `sort_key`: 排序键
    ///
    /// # 返回值
    ///
    /// 返回修改后的 Config（用于链式调用）
    pub fn with_sort_key(mut self, sort_key: SortKey) -> Self {
        self.sort_key = sort_key;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    /// 辅助函数：从参数列表创建 Cli
    fn make_cli(args: &[&str]) -> Cli {
        let mut full_args = vec!["slabtop"];
        full_args.extend(args);
        Cli::try_parse_from(full_args).unwrap()
    }

    // ==================== Default 测试 ====================

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.mode, RunMode::Interactive);
        assert_eq!(config.delay, DEFAULT_DELAY);
        assert_eq!(config.sort_key, SortKey::NumObjs);
    }

    // ==================== from_cli 测试 ====================

    #[test]
    fn test_from_cli_default() {
        let cli = make_cli(&[]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Interactive);
        assert_eq!(config.delay, DEFAULT_DELAY);
        assert_eq!(config.sort_key, SortKey::NumObjs);
    }

    #[test]
    fn test_from_cli_once_mode() {
        let cli = make_cli(&["-o"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Once);
    }

    #[test]
    fn test_from_cli_delay() {
        let cli = make_cli(&["-d", "1.5"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.delay, 1.5);
    }

    #[test]
    fn test_from_cli_sort_key_a() {
        let cli = make_cli(&["-s", "a"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::ActiveObjs);
    }

    #[test]
    fn test_from_cli_sort_key_b() {
        let cli = make_cli(&["-s", "b"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::ObjsPerSlab);
    }

    #[test]
    fn test_from_cli_sort_key_c() {
        let cli = make_cli(&["-s", "c"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::CacheSize);
    }

    #[test]
    fn test_from_cli_sort_key_l() {
        let cli = make_cli(&["-s", "l"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::NumSlabs);
    }

    #[test]
    fn test_from_cli_sort_key_v() {
        let cli = make_cli(&["-s", "v"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::ActiveSlabs);
    }

    #[test]
    fn test_from_cli_sort_key_n() {
        let cli = make_cli(&["-s", "n"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Name);
    }

    #[test]
    fn test_from_cli_sort_key_o() {
        let cli = make_cli(&["-s", "o"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::NumObjs);
    }

    #[test]
    fn test_from_cli_sort_key_p() {
        let cli = make_cli(&["-s", "p"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::PagesPerSlab);
    }

    #[test]
    fn test_from_cli_sort_key_s() {
        let cli = make_cli(&["-s", "s"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::ObjSize);
    }

    #[test]
    fn test_from_cli_sort_key_u() {
        let cli = make_cli(&["-s", "u"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Use);
    }

    #[test]
    fn test_from_cli_combined() {
        let cli = make_cli(&["-o", "-d", "2.0", "-s", "c"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Once);
        assert_eq!(config.delay, 2.0);
        assert_eq!(config.sort_key, SortKey::CacheSize);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_from_cli_invalid_sort_key() {
        // 创建一个带有无效排序键的 Cli
        let cli = Cli {
            delay: None,
            sort: Some('x'),
            once: false,
            help: false,
            version: false,
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_argument());
        assert!(err.to_string().contains("invalid sort key"));
    }

    #[test]
    fn test_from_cli_negative_delay() {
        let cli = Cli {
            delay: Some(-1.0),
            sort: None,
            once: false,
            help: false,
            version: false,
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_argument());
        assert!(err.to_string().contains("illegal delay"));
    }

    #[test]
    fn test_from_cli_zero_delay() {
        let cli = Cli {
            delay: Some(0.0),
            sort: None,
            once: false,
            help: false,
            version: false,
        };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_argument());
    }

    // ==================== 便捷方法测试 ====================

    #[test]
    fn test_config_once() {
        let config = Config::once();
        assert_eq!(config.mode, RunMode::Once);
        assert_eq!(config.delay, DEFAULT_DELAY);
        assert_eq!(config.sort_key, SortKey::default());
    }

    #[test]
    fn test_config_interactive() {
        let config = Config::interactive();
        assert_eq!(config.mode, RunMode::Interactive);
        assert_eq!(config.delay, DEFAULT_DELAY);
        assert_eq!(config.sort_key, SortKey::default());
    }

    #[test]
    fn test_with_delay() {
        let config = Config::default().with_delay(5.0);
        assert_eq!(config.delay, 5.0);
    }

    #[test]
    fn test_with_sort_key() {
        let config = Config::default().with_sort_key(SortKey::CacheSize);
        assert_eq!(config.sort_key, SortKey::CacheSize);
    }

    #[test]
    fn test_builder_chain() {
        let config = Config::once().with_delay(1.5).with_sort_key(SortKey::Name);
        assert_eq!(config.mode, RunMode::Once);
        assert_eq!(config.delay, 1.5);
        assert_eq!(config.sort_key, SortKey::Name);
    }

    // ==================== Clone 和 Debug 测试 ====================

    #[test]
    fn test_config_clone() {
        let config = Config::default();
        let cloned = config.clone();
        assert_eq!(config.mode, cloned.mode);
        assert_eq!(config.delay, cloned.delay);
        assert_eq!(config.sort_key, cloned.sort_key);
    }

    #[test]
    fn test_config_debug() {
        let config = Config::default();
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("Config"));
        assert!(debug_str.contains("mode"));
        assert!(debug_str.contains("delay"));
        assert!(debug_str.contains("sort_key"));
    }
}
