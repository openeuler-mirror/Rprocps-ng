//! 运行时配置
//!
//! 定义 snice 命令的运行时配置。

use crate::types::{SelectCriteria, NICE_DEFAULT};

/// 运行时配置
///
/// 包含 snice 命令执行所需的所有配置信息。
#[derive(Debug, Clone)]
pub struct Config {
    /// 选择条件
    pub criteria: SelectCriteria,
    /// Nice 值
    pub nice_value: i32,
    /// 是否详细输出
    pub verbose: bool,
    /// 是否交互确认
    pub interactive: bool,
}

impl Config {
    /// 创建默认配置
    pub fn default_config() -> Self {
        Self {
            criteria: SelectCriteria::default(),
            nice_value: NICE_DEFAULT,
            verbose: false,
            interactive: false,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::default_config()
    }
}
