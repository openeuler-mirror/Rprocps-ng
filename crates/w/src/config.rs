//! 运行时配置模块
//!
//! 定义 w 命令的运行时配置。

use crate::cli::Cli;
use crate::error::WError;
use crate::types::OutputFormat;

/// 运行时配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 输出格式
    pub format: OutputFormat,
    /// 是否显示标题
    pub show_header: bool,
    /// 是否显示 FROM 字段
    pub show_from: bool,
    /// 是否显示 IP 地址而不是主机名
    pub show_ip: bool,
    /// 是否使用旧格式输出
    pub old_style: bool,
    /// 是否忽略当前进程用户名
    pub no_current: bool,
    /// 过滤的用户名列表
    pub user_filter: Vec<String>,
}

impl Config {
    /// 从命令行参数创建配置
    pub fn from_cli(cli: &Cli) -> Result<Self, WError> {
        let format = if cli.short {
            OutputFormat::Short
        } else {
            OutputFormat::Standard
        };

        Ok(Self {
            format,
            show_header: !cli.no_header,
            show_from: cli.from, // 默认不显示 FROM，-f 切换为显示
            show_ip: cli.ip_addr,
            old_style: cli.old_style,
            no_current: cli.no_current,
            user_filter: cli.users.clone(),
        })
    }

    /// 验证配置
    pub fn validate(&self) -> Result<(), WError> {
        // 验证用户名格式（如果需要）
        for user in &self.user_filter {
            if user.is_empty() {
                return Err(WError::InvalidArgument("empty username".to_string()));
            }
        }
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            format: OutputFormat::Standard,
            show_header: true,
            show_from: false,
            show_ip: false,
            old_style: false,
            no_current: false,
            user_filter: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli_from_args(args: &[&str]) -> Cli {
        let mut full_args = vec!["w".to_string()];
        full_args.extend(args.iter().map(|s| s.to_string()));
        Cli::try_parse_from(full_args).unwrap()
    }

    #[test]
    fn test_config_default() {
        let cli = cli_from_args(&[]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.format, OutputFormat::Standard);
        assert!(config.show_header);
        assert!(!config.show_from);
        assert!(!config.show_ip);
        assert!(!config.old_style);
        assert!(!config.no_current);
        assert!(config.user_filter.is_empty());
    }

    #[test]
    fn test_config_short_format() {
        let cli = cli_from_args(&["-s"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.format, OutputFormat::Short);
    }

    #[test]
    fn test_config_no_header() {
        let cli = cli_from_args(&["-h"]);
        let config = Config::from_cli(&cli).unwrap();

        assert!(!config.show_header);
    }

    #[test]
    fn test_config_toggle_from() {
        let cli = cli_from_args(&["-f"]);
        let config = Config::from_cli(&cli).unwrap();

        // 默认是 false，传入 -f 应该是 true
        assert!(config.show_from);
    }

    #[test]
    fn test_config_user_filter() {
        let cli = cli_from_args(&["root", "user1"]);
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.user_filter.len(), 2);
        assert_eq!(config.user_filter[0], "root");
        assert_eq!(config.user_filter[1], "user1");
    }
}
