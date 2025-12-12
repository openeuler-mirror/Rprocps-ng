//! 命令行参数解析
//!
//! 使用 clap 解析 pgrep 命令行参数。

use crate::config::Config;
use crate::error::PgrepError;

/// 解析命令行参数
pub fn parse() -> Result<Config, PgrepError> {
    // TODO: 实现命令行解析
    Ok(Config::default())
}
