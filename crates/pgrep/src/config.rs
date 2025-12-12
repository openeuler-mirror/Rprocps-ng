//! 运行时配置
//!
//! 定义 pgrep 的运行时配置。

use crate::types::{MatchMode, OutputFormat, ProcessFilter, SelectMode};

/// 运行时配置
#[derive(Debug)]
pub struct Config {
    /// 匹配模式
    pub pattern: String,
    /// 匹配模式
    pub match_mode: MatchMode,
    /// 是否精确匹配
    pub exact: bool,
    /// 输出格式
    pub output_format: OutputFormat,
    /// 选择模式
    pub select_mode: SelectMode,
    /// 过滤条件
    pub filter: ProcessFilter,
    /// 输出分隔符
    pub delimiter: String,
    /// 是否反向匹配
    pub invert: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            match_mode: MatchMode::default(),
            exact: false,
            output_format: OutputFormat::default(),
            select_mode: SelectMode::default(),
            filter: ProcessFilter::default(),
            delimiter: "\n".to_string(),
            invert: false,
        }
    }
}
