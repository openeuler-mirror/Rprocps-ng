//! 命令行参数解析
//!
//! 使用 clap 解析 snice 命令行参数。

use crate::config::Config;
use crate::error::SniceError;

/// 解析命令行参数
///
/// # 返回值
///
/// * `Ok(Config)` - 成功解析配置
/// * `Err(SniceError)` - 解析失败
pub fn parse() -> Result<Config, SniceError> {
    // TODO: 实现命令行解析
    Ok(Config::default())
}
