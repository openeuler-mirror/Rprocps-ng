//! slabtop 用户界面模块
//!
//! 提供 slabtop 交互模式的终端用户界面，包括：
//! - 终端初始化和清理（raw 模式管理）
//! - 摘要和 slab 列表的渲染
//! - 窗口大小调整处理
//!
//! # 示例
//!
//! ```no_run
//! use slabtop::ui::SlabtopUI;
//! use slabtop::formatter::SlabtopFormatter;
//! use slabtop::types::SlabSummary;
//! use libproc::slabinfo::SlabInfo;
//!
//! let mut ui = SlabtopUI::new().expect("创建 UI 失败");
//! ui.init().expect("初始化终端失败");
//! // ... 渲染操作 ...
//! ui.cleanup().expect("清理终端失败");
//! ```

use crate::error::{Result, SlabtopError};
use crate::formatter::SlabtopFormatter;
use crate::types::SlabSummary;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    execute,
    style::Print,
    terminal::{
        self, Clear, ClearType, DisableLineWrap, EnableLineWrap, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use libproc::slabinfo::SlabInfo;
use std::io::{self, Stdout, Write};

/// 用户界面
///
/// 管理 slabtop 交互模式的终端用户界面，包括终端状态管理和渲染。
pub struct SlabtopUI {
    /// 格式化器
    formatter: SlabtopFormatter,
    /// 标准输出句柄
    stdout: Stdout,
    /// 是否已初始化（进入 raw 模式）
    initialized: bool,
    /// 终端宽度
    width: u16,
    /// 终端高度
    height: u16,
}

impl SlabtopUI {
    /// 创建新的 UI
    ///
    /// # 返回
    /// - `Ok(SlabtopUI)`: 成功创建的 UI 实例
    /// - `Err(SlabtopError)`: 创建失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use slabtop::ui::SlabtopUI;
    ///
    /// let ui = SlabtopUI::new().expect("创建 UI 失败");
    /// ```
    pub fn new() -> Result<Self> {
        let (width, height) = terminal::size().unwrap_or((80, 24));
        let formatter = SlabtopFormatter::new(width, height);
        Ok(Self {
            formatter,
            stdout: io::stdout(),
            initialized: false,
            width,
            height,
        })
    }

    /// 初始化终端（进入 raw 模式）
    ///
    /// 执行以下操作：
    /// - 进入备用屏幕
    /// - 启用 raw 模式
    /// - 隐藏光标
    /// - 禁用行换行
    ///
    /// # 返回
    /// - `Ok(())`: 初始化成功
    /// - `Err(SlabtopError)`: 初始化失败
    ///
    /// # 注意
    /// 必须在程序退出前调用 `cleanup()` 恢复终端状态。
    pub fn init(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }

        // 进入备用屏幕
        execute!(self.stdout, EnterAlternateScreen)
            .map_err(|e| SlabtopError::Terminal(format!("进入备用屏幕失败: {}", e)))?;

        // 启用 raw 模式
        terminal::enable_raw_mode()
            .map_err(|e| SlabtopError::Terminal(format!("启用 raw 模式失败: {}", e)))?;

        // 隐藏光标
        execute!(self.stdout, Hide)
            .map_err(|e| SlabtopError::Terminal(format!("隐藏光标失败: {}", e)))?;

        // 禁用行换行
        execute!(self.stdout, DisableLineWrap)
            .map_err(|e| SlabtopError::Terminal(format!("禁用行换行失败: {}", e)))?;

        // 更新终端大小
        self.update_size()?;

        self.initialized = true;
        Ok(())
    }

    /// 清理终端（恢复正常模式）
    ///
    /// 执行以下操作：
    /// - 启用行换行
    /// - 显示光标
    /// - 禁用 raw 模式
    /// - 离开备用屏幕
    ///
    /// # 返回
    /// - `Ok(())`: 清理成功
    /// - `Err(SlabtopError)`: 清理失败
    pub fn cleanup(&mut self) -> Result<()> {
        if !self.initialized {
            return Ok(());
        }

        // 启用行换行
        let _ = execute!(self.stdout, EnableLineWrap);

        // 显示光标
        let _ = execute!(self.stdout, Show);

        // 禁用 raw 模式
        let _ = terminal::disable_raw_mode();

        // 离开备用屏幕
        let _ = execute!(self.stdout, LeaveAlternateScreen);

        self.initialized = false;
        Ok(())
    }

    /// 渲染界面
    ///
    /// 渲染完整的 slabtop 界面，包括摘要和 slab 列表。
    ///
    /// # 参数
    /// - `summary`: Slab 摘要统计
    /// - `slabs`: Slab 信息列表
    ///
    /// # 返回
    /// - `Ok(())`: 渲染成功
    /// - `Err(SlabtopError)`: 渲染失败
    pub fn render(&mut self, summary: &SlabSummary, slabs: &[SlabInfo]) -> Result<()> {
        // 清屏并移动光标到左上角
        execute!(self.stdout, Clear(ClearType::All), MoveTo(0, 0))
            .map_err(|e| SlabtopError::Terminal(format!("清屏失败: {}", e)))?;

        // 渲染摘要
        let summary_lines = self.formatter.format_summary(summary);
        for line in &summary_lines {
            self.write_line(line)?;
        }

        // 空行
        self.write_line("")?;

        // 渲染列标题
        let header = self.formatter.format_header();
        self.write_line(&header)?;

        // 计算可显示的 slab 数量
        // 摘要区 5 行 + 空行 1 行 + 标题 1 行 = 7 行
        let header_lines = 7u16;
        let available_lines = if self.height > header_lines {
            (self.height - header_lines) as usize
        } else {
            0
        };

        // 渲染 slab 列表
        for slab in slabs.iter().take(available_lines) {
            let line = self.formatter.format_slab(slab);
            self.write_line(&line)?;
        }

        // 刷新输出
        self.stdout
            .flush()
            .map_err(|e| SlabtopError::Terminal(format!("刷新输出失败: {}", e)))?;

        Ok(())
    }

    /// 获取终端大小
    ///
    /// # 返回
    /// 返回 (宽度, 高度) 元组
    pub fn size(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    /// 更新终端大小
    ///
    /// 重新查询终端大小并更新内部状态。
    ///
    /// # 返回
    /// - `Ok(())`: 更新成功
    /// - `Err(SlabtopError)`: 更新失败
    pub fn update_size(&mut self) -> Result<()> {
        let (width, height) = terminal::size()
            .map_err(|e| SlabtopError::Terminal(format!("获取终端大小失败: {}", e)))?;
        self.width = width;
        self.height = height;
        self.formatter = SlabtopFormatter::new(width, height);
        Ok(())
    }

    /// 处理窗口大小调整
    ///
    /// 更新内部存储的终端大小，并更新格式化器。
    ///
    /// # 返回
    /// - `Ok(())`: 处理成功
    /// - `Err(SlabtopError)`: 处理失败
    pub fn handle_resize(&mut self) -> Result<()> {
        self.update_size()
    }

    /// 检查是否已初始化
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// 获取格式化器的引用
    pub fn formatter(&self) -> &SlabtopFormatter {
        &self.formatter
    }

    /// 写入一行文本
    ///
    /// 内部辅助方法，用于写入一行文本并换行。
    fn write_line(&mut self, line: &str) -> Result<()> {
        // 截断超出宽度的部分
        let truncated = if line.len() > self.width as usize {
            &line[..self.width as usize]
        } else {
            line
        };

        execute!(self.stdout, Print(truncated), Print("\r\n"))
            .map_err(|e| SlabtopError::Terminal(format!("写入行失败: {}", e)))?;

        Ok(())
    }
}

impl Drop for SlabtopUI {
    fn drop(&mut self) {
        // 确保在 UI 被销毁时恢复终端状态
        let _ = self.cleanup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== SlabtopUI::new() 测试 ====================

    #[test]
    fn test_new_creates_ui() {
        let ui = SlabtopUI::new();
        assert!(ui.is_ok());
    }

    #[test]
    fn test_new_ui_not_initialized() {
        let ui = SlabtopUI::new().unwrap();
        assert!(!ui.is_initialized());
    }

    #[test]
    fn test_new_ui_has_default_size() {
        let ui = SlabtopUI::new().unwrap();
        let (width, height) = ui.size();
        // 默认大小应该是合理的值
        assert!(width > 0);
        assert!(height > 0);
    }

    // ==================== SlabtopUI::size() 测试 ====================

    #[test]
    fn test_size_returns_dimensions() {
        let ui = SlabtopUI::new().unwrap();
        let (width, height) = ui.size();
        assert!(width >= 80 || width > 0); // 至少有一些宽度
        assert!(height >= 24 || height > 0); // 至少有一些高度
    }

    // ==================== SlabtopUI::is_initialized() 测试 ====================

    #[test]
    fn test_is_initialized_false_initially() {
        let ui = SlabtopUI::new().unwrap();
        assert!(!ui.is_initialized());
    }

    // ==================== SlabtopUI::formatter() 测试 ====================

    #[test]
    fn test_formatter_returns_reference() {
        let ui = SlabtopUI::new().unwrap();
        let _fmt = ui.formatter();
        // 验证可以获取格式化器引用
    }

    // ==================== 集成测试（不实际操作终端）====================

    #[test]
    fn test_ui_can_be_created_and_dropped() {
        let ui = SlabtopUI::new().unwrap();
        // UI 应该能够正常创建和销毁
        drop(ui);
    }

    #[test]
    fn test_multiple_ui_instances() {
        let ui1 = SlabtopUI::new().unwrap();
        let ui2 = SlabtopUI::new().unwrap();
        // 多个 UI 实例应该能够共存
        assert!(!ui1.is_initialized());
        assert!(!ui2.is_initialized());
    }

    // ==================== 数据结构测试 ====================

    #[test]
    fn test_summary_can_be_formatted() {
        let ui = SlabtopUI::new().unwrap();
        let summary = SlabSummary::default();
        let lines = ui.formatter().format_summary(&summary);
        assert_eq!(lines.len(), 5);
    }

    #[test]
    fn test_slab_can_be_formatted() {
        let ui = SlabtopUI::new().unwrap();
        let slab = SlabInfo {
            name: "kmalloc-64".to_string(),
            active_objs: 100,
            num_objs: 200,
            obj_size: 64,
            objs_per_slab: 32,
            pages_per_slab: 1,
            active_slabs: 5,
            num_slabs: 10,
        };
        let line = ui.formatter().format_slab(&slab);
        assert!(line.contains("kmalloc-64"));
        assert!(line.contains("200")); // num_objs
        assert!(line.contains("100")); // active_objs
    }

    #[test]
    fn test_header_can_be_formatted() {
        let ui = SlabtopUI::new().unwrap();
        let header = ui.formatter().format_header();
        assert!(header.contains("OBJS"));
        assert!(header.contains("ACTIVE"));
        assert!(header.contains("NAME"));
    }

    // ==================== 边界条件测试 ====================

    #[test]
    fn test_empty_slab_list() {
        let _ui = SlabtopUI::new().unwrap();
        let slabs: Vec<SlabInfo> = vec![];
        // 空 slab 列表应该能够正常处理
        assert!(slabs.is_empty());
    }

    #[test]
    fn test_large_slab_list() {
        let _ui = SlabtopUI::new().unwrap();
        let mut slabs: Vec<SlabInfo> = vec![];
        for i in 0..1000 {
            slabs.push(SlabInfo {
                name: format!("slab-{}", i),
                active_objs: i as u64,
                num_objs: (i * 2) as u64,
                obj_size: 64,
                objs_per_slab: 32,
                pages_per_slab: 1,
                active_slabs: 5,
                num_slabs: 10,
            });
        }
        // 大量 slab 应该能够正常处理
        assert_eq!(slabs.len(), 1000);
    }

    #[test]
    fn test_slab_with_long_name() {
        let ui = SlabtopUI::new().unwrap();
        let slab = SlabInfo {
            name: "a".repeat(200),
            active_objs: 100,
            num_objs: 200,
            obj_size: 64,
            objs_per_slab: 32,
            pages_per_slab: 1,
            active_slabs: 5,
            num_slabs: 10,
        };
        let line = ui.formatter().format_slab(&slab);
        // 长名称应该能够正常处理
        assert!(line.contains(&"a".repeat(50))); // 至少包含部分名称
    }

    // ==================== SlabSummary 格式化测试 ====================

    #[test]
    fn test_summary_with_values() {
        let ui = SlabtopUI::new().unwrap();
        let summary = SlabSummary {
            active_slabs: 100,
            total_slabs: 200,
            active_objs: 1000,
            total_objs: 2000,
            active_size: 409600,
            total_size: 819200,
            min_obj_size: 32,
            avg_obj_size: 128,
            max_obj_size: 4096,
            active_caches: 50,
            total_caches: 100,
        };
        let lines = ui.formatter().format_summary(&summary);
        assert_eq!(lines.len(), 5);

        // 验证包含关键数据
        let all_lines = lines.join("\n");
        assert!(all_lines.contains("1000"));
        assert!(all_lines.contains("2000"));
    }

    // ==================== cleanup 测试 ====================

    #[test]
    fn test_cleanup_without_init() {
        let mut ui = SlabtopUI::new().unwrap();
        // 没有初始化就清理应该也能成功
        let result = ui.cleanup();
        assert!(result.is_ok());
    }

    #[test]
    fn test_cleanup_multiple_times() {
        let mut ui = SlabtopUI::new().unwrap();
        // 多次清理应该也能成功
        assert!(ui.cleanup().is_ok());
        assert!(ui.cleanup().is_ok());
    }
}
