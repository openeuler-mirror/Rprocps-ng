//! 运行时配置模块
//!
//! 负责将命令行参数转换为内部使用的配置对象。
//!
//! # 概述
//!
//! 本模块定义了 [`Config`] 结构体，用于存储 pidof 命令的运行时配置。
//! 配置从命令行参数（[`Cli`]）构建，并在整个程序执行过程中使用。
//!
//! # 示例
//!
//! ```rust
//! use pidof::config::Config;
//! use pidof::cli::Cli;
//!
//! // 从默认 Cli 构建配置
//! let cli = Cli::default();
//! let config = Config::from_cli(&cli).unwrap();
//!
//! // 检查默认值
//! assert!(!config.single_shot);
//! assert_eq!(config.separator, " ");
//! ```

use std::collections::HashSet;

use crate::cli::Cli;
use crate::error::{PidofError, Result};

/// pidof 运行时配置
///
/// 包含 pidof 命令的所有运行时配置选项。
/// 此结构体从命令行参数（[`Cli`]）构建。
///
/// # 字段
///
/// - `programs`: 要查找的程序名列表
/// - `single_shot`: 仅返回一个 PID
/// - `check_root`: 仅返回相同根目录的进程
/// - `quiet`: 静默模式，不输出 PID
/// - `with_workers`: 包含内核工作线程
/// - `scripts`: 匹配脚本
/// - `omit_pids`: 要排除的 PID 集合
/// - `lightweight`: 包含线程
/// - `separator`: 输出分隔符
/// - `help`: 显示帮助
/// - `version`: 显示版本
///
/// # 示例
///
/// ```rust
/// use pidof::config::Config;
/// use pidof::cli::Cli;
///
/// let cli = Cli::default();
/// let config = Config::from_cli(&cli).unwrap();
/// assert!(config.programs.is_empty());
/// ```
#[derive(Debug, Clone)]
pub struct Config {
    /// 要查找的程序名列表
    pub programs: Vec<String>,

    /// 只返回一个 PID
    pub single_shot: bool,

    /// 只返回与 pidof 相同根目录的进程
    pub check_root: bool,

    /// 安静模式
    pub quiet: bool,

    /// 显示工作线程
    pub with_workers: bool,

    /// 匹配脚本
    pub scripts: bool,

    /// 要忽略的 PID 集合
    pub omit_pids: HashSet<i32>,

    /// 包含线程（轻量级进程）
    pub lightweight: bool,

    /// 输出分隔符
    pub separator: String,

    /// 显示帮助
    pub help: bool,

    /// 显示版本
    pub version: bool,
}

impl Config {
    /// 从命令行参数构建配置
    ///
    /// 解析 [`Cli`] 结构体中的参数，构建运行时配置。
    /// 主要处理 `omit_pid` 参数的解析，支持逗号分隔和 `%PPID` 特殊值。
    ///
    /// # 参数
    ///
    /// - `cli`: 命令行参数结构体
    ///
    /// # 返回值
    ///
    /// 成功时返回 `Config`，失败时返回 `PidofError`。
    ///
    /// # 错误
    ///
    /// 当 `omit_pid` 参数包含无效的 PID 值时返回 `InvalidArgument` 错误。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::config::Config;
    /// use pidof::cli::Cli;
    ///
    /// let cli = Cli::default();
    /// let config = Config::from_cli(&cli).unwrap();
    /// assert!(config.omit_pids.is_empty());
    /// ```
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        let omit_pids = Self::parse_omit_pids(&cli.omit_pid)?;
        let separator = cli.separator.clone().unwrap_or_else(|| " ".to_string());

        Ok(Self {
            programs: cli.programs.clone(),
            single_shot: cli.single_shot,
            check_root: cli.check_root,
            quiet: cli.quiet,
            with_workers: cli.with_workers,
            scripts: cli.scripts,
            omit_pids,
            lightweight: cli.lightweight,
            separator,
            help: cli.help,
            version: cli.version,
        })
    }

    /// 解析要排除的 PID 列表
    ///
    /// 支持以下格式：
    /// - 单个 PID: "123"
    /// - 逗号分隔的多个 PID: "123,456,789"
    /// - 特殊值 `%PPID`: 表示父进程 PID
    ///
    /// # 参数
    ///
    /// - `omit_args`: 要解析的 PID 字符串列表
    ///
    /// # 返回值
    ///
    /// 成功时返回解析后的 PID 集合，失败时返回错误。
    ///
    /// # 错误
    ///
    /// 当遇到无效的 PID 字符串（非数字且非 `%PPID`）时返回 `InvalidArgument` 错误。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::config::Config;
    ///
    /// // 解析单个 PID
    /// let pids = Config::parse_omit_pids(&["123".to_string()]).unwrap();
    /// assert!(pids.contains(&123));
    ///
    /// // 解析逗号分隔的多个 PID
    /// let pids = Config::parse_omit_pids(&["123,456".to_string()]).unwrap();
    /// assert!(pids.contains(&123));
    /// assert!(pids.contains(&456));
    /// ```
    pub fn parse_omit_pids(omit_args: &[String]) -> Result<HashSet<i32>> {
        let mut pids = HashSet::new();
        for arg in omit_args {
            for part in arg.split(',') {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }
                if part == "%PPID" {
                    // 获取父进程 PID
                    #[cfg(unix)]
                    {
                        use std::os::unix::process::parent_id;
                        pids.insert(parent_id() as i32);
                    }
                    #[cfg(not(unix))]
                    {
                        // 非 Unix 系统上忽略 %PPID
                        return Err(PidofError::InvalidArgument(
                            "%PPID not supported on this platform".to_string(),
                        ));
                    }
                } else if let Ok(pid) = part.parse::<i32>() {
                    if pid <= 0 {
                        return Err(PidofError::InvalidArgument(format!(
                            "invalid PID: {}",
                            part
                        )));
                    }
                    pids.insert(pid);
                } else {
                    return Err(PidofError::InvalidArgument(format!(
                        "invalid PID: {}",
                        part
                    )));
                }
            }
        }
        Ok(pids)
    }

    /// 检查是否需要显示帮助
    ///
    /// # 返回值
    ///
    /// 如果设置了 `help` 标志，返回 `true`。
    pub fn should_show_help(&self) -> bool {
        self.help
    }

    /// 检查是否需要显示版本
    ///
    /// # 返回值
    ///
    /// 如果设置了 `version` 标志，返回 `true`。
    pub fn should_show_version(&self) -> bool {
        self.version
    }

    /// 检查是否有程序名参数
    ///
    /// # 返回值
    ///
    /// 如果 `programs` 列表非空，返回 `true`。
    pub fn has_programs(&self) -> bool {
        !self.programs.is_empty()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            programs: Vec::new(),
            single_shot: false,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            lightweight: false,
            separator: " ".to_string(),
            help: false,
            version: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== Config::from_cli 测试 ====================

    #[test]
    fn test_from_cli_default() {
        let cli = Cli::default();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.programs.is_empty());
        assert!(!config.single_shot);
        assert!(!config.check_root);
        assert!(!config.quiet);
        assert!(!config.with_workers);
        assert!(!config.scripts);
        assert!(config.omit_pids.is_empty());
        assert!(!config.lightweight);
        assert_eq!(config.separator, " ");
        assert!(!config.help);
        assert!(!config.version);
    }

    #[test]
    fn test_from_cli_with_programs() {
        let cli = Cli {
            programs: vec!["bash".to_string(), "zsh".to_string()],
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.programs, vec!["bash", "zsh"]);
    }

    #[test]
    fn test_from_cli_with_single_shot() {
        let cli = Cli {
            single_shot: true,
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert!(config.single_shot);
    }

    #[test]
    fn test_from_cli_with_check_root() {
        let cli = Cli {
            check_root: true,
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert!(config.check_root);
    }

    #[test]
    fn test_from_cli_with_quiet() {
        let cli = Cli {
            quiet: true,
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert!(config.quiet);
    }

    #[test]
    fn test_from_cli_with_workers() {
        let cli = Cli {
            with_workers: true,
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert!(config.with_workers);
    }

    #[test]
    fn test_from_cli_with_scripts() {
        let cli = Cli {
            scripts: true,
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert!(config.scripts);
    }

    #[test]
    fn test_from_cli_with_lightweight() {
        let cli = Cli {
            lightweight: true,
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert!(config.lightweight);
    }

    #[test]
    fn test_from_cli_with_separator() {
        let cli = Cli {
            separator: Some(",".to_string()),
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.separator, ",");
    }

    #[test]
    fn test_from_cli_with_help() {
        let cli = Cli {
            help: true,
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert!(config.help);
        assert!(config.should_show_help());
    }

    #[test]
    fn test_from_cli_with_version() {
        let cli = Cli {
            version: true,
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert!(config.version);
        assert!(config.should_show_version());
    }

    #[test]
    fn test_from_cli_all_options() {
        let cli = Cli {
            programs: vec!["test".to_string()],
            single_shot: true,
            check_root: true,
            quiet: true,
            with_workers: true,
            scripts: true,
            omit_pid: vec!["123".to_string()],
            lightweight: true,
            separator: Some("|".to_string()),
            ..Default::default()
        };

        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.programs, vec!["test"]);
        assert!(config.single_shot);
        assert!(config.check_root);
        assert!(config.quiet);
        assert!(config.with_workers);
        assert!(config.scripts);
        assert!(config.omit_pids.contains(&123));
        assert!(config.lightweight);
        assert_eq!(config.separator, "|");
    }

    // ==================== parse_omit_pids 测试 ====================

    #[test]
    fn test_parse_omit_pids_empty() {
        let pids = Config::parse_omit_pids(&[]).unwrap();
        assert!(pids.is_empty());
    }

    #[test]
    fn test_parse_omit_pids_single() {
        let pids = Config::parse_omit_pids(&["123".to_string()]).unwrap();
        assert_eq!(pids.len(), 1);
        assert!(pids.contains(&123));
    }

    #[test]
    fn test_parse_omit_pids_multiple_args() {
        let pids = Config::parse_omit_pids(&["123".to_string(), "456".to_string()]).unwrap();
        assert_eq!(pids.len(), 2);
        assert!(pids.contains(&123));
        assert!(pids.contains(&456));
    }

    #[test]
    fn test_parse_omit_pids_comma_separated() {
        let pids = Config::parse_omit_pids(&["123,456,789".to_string()]).unwrap();
        assert_eq!(pids.len(), 3);
        assert!(pids.contains(&123));
        assert!(pids.contains(&456));
        assert!(pids.contains(&789));
    }

    #[test]
    fn test_parse_omit_pids_mixed() {
        let pids = Config::parse_omit_pids(&[
            "123,456".to_string(),
            "789".to_string(),
            "1000".to_string(),
        ])
        .unwrap();
        assert_eq!(pids.len(), 4);
        assert!(pids.contains(&123));
        assert!(pids.contains(&456));
        assert!(pids.contains(&789));
        assert!(pids.contains(&1000));
    }

    #[test]
    fn test_parse_omit_pids_with_spaces() {
        let pids = Config::parse_omit_pids(&["123, 456 , 789".to_string()]).unwrap();
        assert_eq!(pids.len(), 3);
        assert!(pids.contains(&123));
        assert!(pids.contains(&456));
        assert!(pids.contains(&789));
    }

    #[test]
    fn test_parse_omit_pids_duplicates() {
        let pids = Config::parse_omit_pids(&["123,123,456".to_string()]).unwrap();
        assert_eq!(pids.len(), 2); // HashSet 去重
        assert!(pids.contains(&123));
        assert!(pids.contains(&456));
    }

    #[test]
    #[cfg(unix)]
    fn test_parse_omit_pids_ppid() {
        let pids = Config::parse_omit_pids(&["%PPID".to_string()]).unwrap();
        assert_eq!(pids.len(), 1);
        // 验证包含父进程 PID
        use std::os::unix::process::parent_id;
        assert!(pids.contains(&(parent_id() as i32)));
    }

    #[test]
    #[cfg(unix)]
    fn test_parse_omit_pids_ppid_with_others() {
        let pids = Config::parse_omit_pids(&["123,%PPID,456".to_string()]).unwrap();
        assert!(pids.len() >= 2); // 至少包含 123 和 456，可能还有 PPID
        assert!(pids.contains(&123));
        assert!(pids.contains(&456));
    }

    #[test]
    fn test_parse_omit_pids_invalid() {
        let result = Config::parse_omit_pids(&["abc".to_string()]);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_argument());
        assert!(err.to_string().contains("invalid PID"));
    }

    #[test]
    fn test_parse_omit_pids_invalid_mixed() {
        let result = Config::parse_omit_pids(&["123,abc,456".to_string()]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_omit_pids_negative() {
        let result = Config::parse_omit_pids(&["-1".to_string()]);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_argument());
    }

    #[test]
    fn test_parse_omit_pids_zero() {
        let result = Config::parse_omit_pids(&["0".to_string()]);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_argument());
    }

    #[test]
    fn test_parse_omit_pids_empty_parts() {
        // 逗号分隔中的空部分应该被忽略
        let pids = Config::parse_omit_pids(&["123,,456".to_string()]).unwrap();
        assert_eq!(pids.len(), 2);
        assert!(pids.contains(&123));
        assert!(pids.contains(&456));
    }

    // ==================== Config 辅助方法测试 ====================

    #[test]
    fn test_should_show_help() {
        let mut config = Config::default();
        assert!(!config.should_show_help());

        config.help = true;
        assert!(config.should_show_help());
    }

    #[test]
    fn test_should_show_version() {
        let mut config = Config::default();
        assert!(!config.should_show_version());

        config.version = true;
        assert!(config.should_show_version());
    }

    #[test]
    fn test_has_programs() {
        let mut config = Config::default();
        assert!(!config.has_programs());

        config.programs.push("bash".to_string());
        assert!(config.has_programs());
    }

    // ==================== Config Default 测试 ====================

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(config.programs.is_empty());
        assert!(!config.single_shot);
        assert!(!config.check_root);
        assert!(!config.quiet);
        assert!(!config.with_workers);
        assert!(!config.scripts);
        assert!(config.omit_pids.is_empty());
        assert!(!config.lightweight);
        assert_eq!(config.separator, " ");
        assert!(!config.help);
        assert!(!config.version);
    }

    // ==================== Config Clone 测试 ====================

    #[test]
    fn test_config_clone() {
        let mut config = Config::default();
        config.programs.push("test".to_string());
        config.single_shot = true;
        config.omit_pids.insert(123);
        config.separator = ",".to_string();

        let cloned = config.clone();
        assert_eq!(cloned.programs, config.programs);
        assert_eq!(cloned.single_shot, config.single_shot);
        assert_eq!(cloned.omit_pids, config.omit_pids);
        assert_eq!(cloned.separator, config.separator);
    }

    // ==================== Config Debug 测试 ====================

    #[test]
    fn test_config_debug() {
        let config = Config::default();
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("Config"));
        assert!(debug_str.contains("programs"));
        assert!(debug_str.contains("single_shot"));
        assert!(debug_str.contains("separator"));
    }
}
