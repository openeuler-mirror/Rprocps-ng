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
    /// 过滤的用户名
    pub user_filter: Option<String>,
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
            show_from: cli.from,
            user_filter: cli.user.clone(),
        })
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            format: OutputFormat::Standard,
            show_header: true,
            show_from: true,
            user_filter: None,
        }
    }
}
