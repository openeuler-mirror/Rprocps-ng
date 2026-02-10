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
            show_from: !cli.from, // -f 切换 FROM 字段，默认显示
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
            show_from: true,
            show_ip: false,
            old_style: false,
            no_current: false,
            user_filter: Vec::new(),
        }
    }
}
