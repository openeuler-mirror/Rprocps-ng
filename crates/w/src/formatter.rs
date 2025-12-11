//! 输出格式化模块
//!
//! 提供 w 命令的输出格式化功能。

use crate::types::{OutputFormat, SystemInfo, UserSession};

/// W 输出格式化器
pub struct WFormatter {
    /// 输出格式
    format: OutputFormat,
    /// 是否显示标题
    show_header: bool,
    /// 是否显示 FROM 字段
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
    ///
    /// 组合标题行、列标题和会话列表，生成完整的输出字符串。
    /// 根据配置决定是否显示标题行和 FROM 字段。
    pub fn format(&self, system: &SystemInfo, sessions: &[UserSession]) -> String {
        let mut output = String::new();

        // 添加系统信息标题行（如果启用）
        if self.show_header {
            output.push_str(&self.format_header(system));
            output.push('\n');
        }

        // 添加列标题
        output.push_str(&self.format_column_header());
        output.push('\n');

        // 添加每个用户会话
        for session in sessions {
            output.push_str(&self.format_session(session));
            output.push('\n');
        }

        output
    }

    /// 格式化标题行（系统运行时间和负载）
    fn format_header(&self, _system: &SystemInfo) -> String {
        // TODO: 任务 7.3 实现
        String::new()
    }

    /// 格式化列标题
    fn format_column_header(&self) -> String {
        // TODO: 任务 7.4 实现
        String::new()
    }

    /// 格式化用户会话
    fn format_session(&self, _session: &UserSession) -> String {
        // TODO: 任务 7.5 实现
        String::new()
    }

    /// 获取输出格式
    pub fn output_format(&self) -> OutputFormat {
        self.format
    }

    /// 是否显示 FROM 字段
    pub fn show_from(&self) -> bool {
        self.show_from
    }
}
