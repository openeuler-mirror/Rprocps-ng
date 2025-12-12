//! 运行时配置
//!
//! 定义 skill 命令的运行时配置。

use crate::types::{SelectCriteria, Signal};

/// 运行时配置
#[derive(Debug)]
pub struct Config {
    /// 选择条件
    pub criteria: SelectCriteria,
    /// 要发送的信号
    pub signal: Signal,
    /// 是否详细输出
    pub verbose: bool,
    /// 是否交互确认
    pub interactive: bool,
}
