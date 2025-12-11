//! 输出格式化模块
//!
//! 提供 w 命令的输出格式化功能。

use crate::types::{OutputFormat, SystemInfo, UserSession};

/// W 输出格式化器
pub struct WFormatter {
    /// 输出格式
    #[allow(dead_code)]
    format: OutputFormat,
    /// 是否显示标题
    #[allow(dead_code)]
    show_header: bool,
    /// 是否显示 FROM 字段
    #[allow(dead_code)]
    show_from: bool,
}

impl WFormatter {
    /// 创建新的格式化器
    pub fn new(format: OutputFormat, show_header: bool, show_from: bool) -> Self {
        Self {
            format,
            show_header,
            show_from,
        }
    }

    /// 格式化输出
    pub fn format(&self, _system: &SystemInfo, _sessions: &[UserSession]) -> String {
        // TODO: 实现格式化逻辑
        String::new()
    }
}
