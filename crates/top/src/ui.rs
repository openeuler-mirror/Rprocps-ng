//! TUI 渲染（交互模式）

use crate::config::Config;
use crate::error::TopError;
use crate::formatter::TopFormatter;
use crate::types::{ProcessInfo, SystemSummary};

/// 用户界面
pub struct TopUI {
    formatter: TopFormatter,
}

impl TopUI {
    /// 创建新的 UI
    pub fn new(formatter: TopFormatter) -> Result<Self, TopError> {
        Ok(Self { formatter })
    }

    /// 初始化终端（进入 raw 模式）
    pub fn init(&mut self) -> Result<(), TopError> {
        // TODO: 实现终端初始化
        Ok(())
    }

    /// 清理终端（恢复正常模式）
    pub fn cleanup(&mut self) -> Result<(), TopError> {
        // TODO: 实现终端清理
        Ok(())
    }

    /// 渲染界面
    pub fn render(
        &mut self,
        _summary: &SystemSummary,
        _processes: &[ProcessInfo],
        _config: &Config,
    ) -> Result<(), TopError> {
        // TODO: 实现界面渲染
        let _ = &self.formatter;
        Ok(())
    }

    /// 获取终端大小
    pub fn size(&self) -> (u16, u16) {
        // TODO: 实现终端大小获取
        (80, 24)
    }

    /// 显示输入提示
    pub fn prompt(&mut self, _message: &str) -> Result<String, TopError> {
        // TODO: 实现输入提示
        Ok(String::new())
    }
}
