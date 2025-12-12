//! 命令行参数解析
//!
//! 使用 clap 解析 pgrep 命令行参数。

use clap::Parser;

use crate::config::Config;
use crate::error::PgrepError;

/// pgrep - 根据名称和其他属性查找进程
///
/// 完全对齐 procps-ng pgrep 的命令行接口。
#[derive(Parser, Debug, Default)]
#[command(
    name = "pgrep",
    version,
    about = "look up processes based on name and other attributes",
    after_help = "For more details see pgrep(1)."
)]
pub struct Cli {
    /// 显示进程名和 PID（需求 2.1）
    #[arg(short = 'l', long = "list-name")]
    pub list_name: bool,

    /// 显示完整命令行和 PID（需求 2.2）
    #[arg(short = 'a', long = "list-full")]
    pub list_full: bool,

    /// 输出分隔符（需求 2.3）
    #[arg(short = 'd', long = "delimiter", value_name = "DELIM")]
    pub delimiter: Option<String>,

    /// 匹配完整命令行（需求 3.1）
    #[arg(short = 'f', long = "full")]
    pub full: bool,

    /// 精确匹配进程名（需求 3.2）
    #[arg(short = 'x', long = "exact")]
    pub exact: bool,

    /// 仅选择最新的匹配进程（需求 3.3）
    #[arg(short = 'n', long = "newest")]
    pub newest: bool,

    /// 仅选择最旧的匹配进程（需求 3.4）
    #[arg(short = 'o', long = "oldest")]
    pub oldest: bool,

    /// 显示匹配进程数量而非 PID
    #[arg(short = 'c', long = "count")]
    pub count: bool,

    /// 反向匹配：选择不匹配的进程
    #[arg(short = 'v', long = "inverse")]
    pub inverse: bool,

    /// 按有效用户过滤（需求 4.1）
    #[arg(short = 'u', long = "euid", value_name = "EUID")]
    pub euid: Option<String>,

    /// 按真实用户过滤（需求 4.2）
    #[arg(short = 'U', long = "uid", value_name = "UID")]
    pub uid: Option<String>,

    /// 按进程组过滤（需求 4.3）
    #[arg(short = 'g', long = "pgroup", value_name = "PGRP")]
    pub pgroup: Option<String>,

    /// 按终端过滤（需求 4.4）
    #[arg(short = 't', long = "terminal", value_name = "TERM")]
    pub terminal: Option<String>,

    /// 按父进程过滤（需求 4.5）
    #[arg(short = 'P', long = "parent", value_name = "PPID")]
    pub parent: Option<String>,

    /// 按会话过滤
    #[arg(short = 's', long = "session", value_name = "SID")]
    pub session: Option<String>,

    /// 匹配模式（正则表达式）
    #[arg(value_name = "PATTERN")]
    pub pattern: Option<String>,
}

/// 解析命令行参数
///
/// 从 `std::env::args()` 读取参数并解析为 [`Config`] 结构。
///
/// # 返回值
///
/// - `Ok(Config)`: 成功解析的配置
/// - `Err(PgrepError)`: 解析错误
///
/// # 示例
///
/// ```rust,no_run
/// use pgrep::cli;
///
/// match cli::parse() {
///     Ok(config) => {
///         println!("Pattern: {}", config.pattern);
///     }
///     Err(e) => {
///         eprintln!("Error: {}", e);
///         std::process::exit(e.exit_code());
///     }
/// }
/// ```
pub fn parse() -> Result<Config, PgrepError> {
    let cli = Cli::parse();
    Config::from_cli(&cli)
}

/// 从参数迭代器解析命令行参数
///
/// 用于测试和自定义参数来源。
///
/// # 参数
///
/// * `args` - 参数迭代器
///
/// # 返回值
///
/// - `Ok(Config)`: 成功解析的配置
/// - `Err(PgrepError)`: 解析错误
pub fn parse_from<I, T>(args: I) -> Result<Config, PgrepError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let cli = Cli::try_parse_from(args).map_err(|e| PgrepError::InvalidArgument(e.to_string()))?;
    Config::from_cli(&cli)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{MatchMode, OutputFormat, SelectMode};

    // ==================== Cli 结构解析测试 ====================

    #[test]
    fn test_cli_default() {
        let cli = Cli::default();
        assert!(!cli.list_name);
        assert!(!cli.list_full);
        assert!(cli.delimiter.is_none());
        assert!(!cli.full);
        assert!(!cli.exact);
        assert!(!cli.newest);
        assert!(!cli.oldest);
        assert!(!cli.count);
        assert!(!cli.inverse);
        assert!(cli.euid.is_none());
        assert!(cli.uid.is_none());
        assert!(cli.pgroup.is_none());
        assert!(cli.terminal.is_none());
        assert!(cli.parent.is_none());
        assert!(cli.session.is_none());
        assert!(cli.pattern.is_none());
    }

    #[test]
    fn test_parse_pattern_only() {
        let result = parse_from(["pgrep", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.pattern, "bash");
    }

    #[test]
    fn test_parse_list_name_short() {
        let result = parse_from(["pgrep", "-l", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.output_format, OutputFormat::PidAndName);
    }

    #[test]
    fn test_parse_list_name_long() {
        let result = parse_from(["pgrep", "--list-name", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.output_format, OutputFormat::PidAndName);
    }

    #[test]
    fn test_parse_list_full_short() {
        let result = parse_from(["pgrep", "-a", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.output_format, OutputFormat::PidAndCommand);
    }

    #[test]
    fn test_parse_list_full_long() {
        let result = parse_from(["pgrep", "--list-full", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.output_format, OutputFormat::PidAndCommand);
    }

    #[test]
    fn test_parse_delimiter_short() {
        let result = parse_from(["pgrep", "-d", ",", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.delimiter, ",");
    }

    #[test]
    fn test_parse_delimiter_long() {
        let result = parse_from(["pgrep", "--delimiter", "|", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.delimiter, "|");
    }

    #[test]
    fn test_parse_full_short() {
        let result = parse_from(["pgrep", "-f", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.match_mode, MatchMode::FullCommand);
    }

    #[test]
    fn test_parse_full_long() {
        let result = parse_from(["pgrep", "--full", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.match_mode, MatchMode::FullCommand);
    }

    #[test]
    fn test_parse_exact_short() {
        let result = parse_from(["pgrep", "-x", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.exact);
    }

    #[test]
    fn test_parse_exact_long() {
        let result = parse_from(["pgrep", "--exact", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.exact);
    }

    #[test]
    fn test_parse_newest_short() {
        let result = parse_from(["pgrep", "-n", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.select_mode, SelectMode::Newest);
    }

    #[test]
    fn test_parse_newest_long() {
        let result = parse_from(["pgrep", "--newest", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.select_mode, SelectMode::Newest);
    }

    #[test]
    fn test_parse_oldest_short() {
        let result = parse_from(["pgrep", "-o", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.select_mode, SelectMode::Oldest);
    }

    #[test]
    fn test_parse_oldest_long() {
        let result = parse_from(["pgrep", "--oldest", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.select_mode, SelectMode::Oldest);
    }

    #[test]
    fn test_parse_count_short() {
        let result = parse_from(["pgrep", "-c", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.output_format, OutputFormat::Count);
    }

    #[test]
    fn test_parse_count_long() {
        let result = parse_from(["pgrep", "--count", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.output_format, OutputFormat::Count);
    }

    #[test]
    fn test_parse_inverse_short() {
        let result = parse_from(["pgrep", "-v", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.invert);
    }

    #[test]
    fn test_parse_inverse_long() {
        let result = parse_from(["pgrep", "--inverse", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert!(config.invert);
    }

    // ==================== 过滤选项测试 ====================

    #[test]
    fn test_parse_euid_short() {
        let result = parse_from(["pgrep", "-u", "1000", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_euid_long() {
        let result = parse_from(["pgrep", "--euid", "1000", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_uid_short() {
        let result = parse_from(["pgrep", "-U", "0", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.uids, vec![0]);
    }

    #[test]
    fn test_parse_uid_long() {
        let result = parse_from(["pgrep", "--uid", "0", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.uids, vec![0]);
    }

    #[test]
    fn test_parse_pgroup_short() {
        let result = parse_from(["pgrep", "-g", "100", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.pgroups, vec![100]);
    }

    #[test]
    fn test_parse_pgroup_long() {
        let result = parse_from(["pgrep", "--pgroup", "100", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.pgroups, vec![100]);
    }

    #[test]
    fn test_parse_terminal_short() {
        let result = parse_from(["pgrep", "-t", "pts/0", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.ttys, vec!["pts/0".to_string()]);
    }

    #[test]
    fn test_parse_terminal_long() {
        let result = parse_from(["pgrep", "--terminal", "tty1", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.ttys, vec!["tty1".to_string()]);
    }

    #[test]
    fn test_parse_parent_short() {
        let result = parse_from(["pgrep", "-P", "1", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_parse_parent_long() {
        let result = parse_from(["pgrep", "--parent", "1", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_parse_session_short() {
        let result = parse_from(["pgrep", "-s", "1000", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.sids, vec![1000]);
    }

    #[test]
    fn test_parse_session_long() {
        let result = parse_from(["pgrep", "--session", "1000", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.sids, vec![1000]);
    }

    // ==================== 组合选项测试 ====================

    #[test]
    fn test_parse_multiple_options() {
        let result = parse_from(["pgrep", "-l", "-f", "-x", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.output_format, OutputFormat::PidAndName);
        assert_eq!(config.match_mode, MatchMode::FullCommand);
        assert!(config.exact);
    }

    #[test]
    fn test_parse_multiple_filters() {
        let result = parse_from(["pgrep", "-u", "1000", "-P", "1", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.euids, vec![1000]);
        assert_eq!(config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_parse_comma_separated_uids() {
        let result = parse_from(["pgrep", "-u", "1000,1001", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.euids, vec![1000, 1001]);
    }

    #[test]
    fn test_parse_comma_separated_ppids() {
        let result = parse_from(["pgrep", "-P", "1,2,3", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.filter.ppids, vec![1, 2, 3]);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_parse_invalid_uid() {
        let result = parse_from(["pgrep", "-u", "nonexistent_user_xyz", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_pgroup() {
        let result = parse_from(["pgrep", "-g", "abc", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_ppid() {
        let result = parse_from(["pgrep", "-P", "not_a_number", "bash"]);
        assert!(result.is_err());
    }

    // ==================== 默认值测试 ====================

    #[test]
    fn test_parse_default_delimiter() {
        let result = parse_from(["pgrep", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.delimiter, "\n");
    }

    #[test]
    fn test_parse_default_match_mode() {
        let result = parse_from(["pgrep", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.match_mode, MatchMode::ProcessName);
    }

    #[test]
    fn test_parse_default_select_mode() {
        let result = parse_from(["pgrep", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.select_mode, SelectMode::All);
    }

    #[test]
    fn test_parse_default_output_format() {
        let result = parse_from(["pgrep", "bash"]);
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.output_format, OutputFormat::PidOnly);
    }
}
