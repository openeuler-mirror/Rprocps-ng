//! 命令行参数解析
//!
//! 使用 clap 解析 pgrep 命令行参数。

use crate::config::Config;
use crate::error::PgrepError;

/// 命令行参数结构
///
/// 定义 pgrep 支持的所有命令行选项。
/// 此结构用于 `Config::from_cli()` 方法。
#[derive(Debug, Default)]
pub struct Cli {
    /// 显示进程名（需求 2.1）
    pub list_name: bool,
    /// 显示完整命令行（需求 2.2）
    pub list_full: bool,
    /// 输出分隔符（需求 2.3）
    pub delimiter: Option<String>,
    /// 匹配完整命令行（需求 3.1）
    pub full: bool,
    /// 精确匹配（需求 3.2）
    pub exact: bool,
    /// 最新进程（需求 3.3）
    pub newest: bool,
    /// 最旧进程（需求 3.4）
    pub oldest: bool,
    /// 计数模式
    pub count: bool,
    /// 反向匹配
    pub inverse: bool,
    /// 有效用户（需求 4.1）
    pub euid: Option<String>,
    /// 真实用户（需求 4.2）
    pub uid: Option<String>,
    /// 进程组（需求 4.3）
    pub pgroup: Option<String>,
    /// 终端（需求 4.4）
    pub terminal: Option<String>,
    /// 父进程（需求 4.5）
    pub parent: Option<String>,
    /// 会话
    pub session: Option<String>,
    /// 匹配模式
    pub pattern: Option<String>,
}

/// 解析命令行参数
pub fn parse() -> Result<Config, PgrepError> {
    // TODO: 实现命令行解析（任务 5）
    Ok(Config::default())
}
