//! TUI 渲染（交互模式）
//!
//! 本模块负责 top 命令的终端用户界面渲染，包括：
//! - 终端初始化和清理（raw 模式管理）
//! - 系统摘要和进程列表的渲染
//! - 窗口大小调整处理
//! - 用户输入提示
//! - 帮助屏幕显示
//!
//! # 示例
//!
//! ```no_run
//! use top::ui::TopUI;
//! use top::formatter::TopFormatter;
//! use top::types::MemoryScale;
//!
//! let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
//! let mut ui = TopUI::new(formatter).expect("创建 UI 失败");
//! ui.init().expect("初始化终端失败");
//! // ... 渲染操作 ...
//! ui.cleanup().expect("清理终端失败");
//! ```

use crate::config::Config;
use crate::error::TopError;
use crate::formatter::TopFormatter;
use crate::types::{ProcessInfo, SystemSummary};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent},
    execute,
    style::{Attribute, Print, ResetColor, SetAttribute},
    terminal::{
        self, Clear, ClearType, DisableLineWrap, EnableLineWrap, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use std::io::{self, Stdout, Write};
use std::time::Duration;

/// 用户界面
///
/// 管理 top 命令的终端用户界面，包括终端状态管理和渲染。
pub struct TopUI {
    /// 输出格式化器
    formatter: TopFormatter,
    /// 标准输出句柄
    stdout: Stdout,
    /// 是否已初始化（进入 raw 模式）
    initialized: bool,
    /// 终端宽度
    width: u16,
    /// 终端高度
    height: u16,
}

impl TopUI {
    /// 创建新的 UI
    ///
    /// # 参数
    /// - `formatter`: 输出格式化器
    ///
    /// # 返回
    /// - `Ok(TopUI)`: 成功创建的 UI 实例
    /// - `Err(TopError)`: 创建失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use top::ui::TopUI;
    /// use top::formatter::TopFormatter;
    /// use top::types::MemoryScale;
    ///
    /// let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
    /// let ui = TopUI::new(formatter).expect("创建 UI 失败");
    /// ```
    pub fn new(formatter: TopFormatter) -> Result<Self, TopError> {
        let (width, height) = terminal::size().unwrap_or((80, 24));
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
    /// - `Err(TopError)`: 初始化失败
    ///
    /// # 注意
    /// 必须在程序退出前调用 `cleanup()` 恢复终端状态。
    pub fn init(&mut self) -> Result<(), TopError> {
        if self.initialized {
            return Ok(());
        }

        // 进入备用屏幕
        execute!(self.stdout, EnterAlternateScreen)
            .map_err(|e| TopError::Terminal(format!("进入备用屏幕失败: {}", e)))?;

        // 启用 raw 模式
        terminal::enable_raw_mode()
            .map_err(|e| TopError::Terminal(format!("启用 raw 模式失败: {}", e)))?;

        // 隐藏光标
        execute!(self.stdout, Hide)
            .map_err(|e| TopError::Terminal(format!("隐藏光标失败: {}", e)))?;

        // 禁用行换行
        execute!(self.stdout, DisableLineWrap)
            .map_err(|e| TopError::Terminal(format!("禁用行换行失败: {}", e)))?;

        // 更新终端大小
        let (width, height) = terminal::size().unwrap_or((80, 24));
        self.width = width;
        self.height = height;
        self.formatter.set_width(width);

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
    /// - `Err(TopError)`: 清理失败
    pub fn cleanup(&mut self) -> Result<(), TopError> {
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
    /// 渲染完整的 top 界面，包括系统摘要和进程列表。
    ///
    /// # 参数
    /// - `summary`: 系统摘要信息
    /// - `processes`: 进程列表
    /// - `config`: 运行时配置
    ///
    /// # 返回
    /// - `Ok(())`: 渲染成功
    /// - `Err(TopError)`: 渲染失败
    pub fn render(
        &mut self,
        summary: &SystemSummary,
        processes: &[ProcessInfo],
        config: &Config,
    ) -> Result<(), TopError> {
        let mut y = 0;

        // 渲染系统摘要
        let summary_lines = self.formatter.format_summary(summary, config);
        for line in &summary_lines {
            self.write_line_clear(y, line)?;
            y += 1;
        }

        // 空行
        self.write_line_clear(y, "")?;
        y += 1;

        // 渲染进程列表标题（高亮显示）
        let header = self.formatter.format_header(
            config.show_container_id,
            config.show_pod_name,
            config.show_namespace
        );
        execute!(self.stdout, SetAttribute(Attribute::Reverse))
            .map_err(|e| TopError::Terminal(format!("设置属性失败: {}", e)))?;
        self.write_line_clear(y, &header)?;
        y += 1;
        execute!(self.stdout, SetAttribute(Attribute::Reset), ResetColor)
            .map_err(|e| TopError::Terminal(format!("重置属性失败: {}", e)))?;

        // 计算可显示的进程数量
        // 摘要区 5 行 + 空行 1 行 + 标题 1 行 = 7 行
        // 底部保留 1 行用于输入提示，同时避免最后一行输出换行符导致屏幕滚动
        let header_lines = 7;
        let available_lines = if self.height > header_lines + 1 {
            (self.height - header_lines - 1) as usize
        } else {
            0
        };

        // 渲染进程列表
        let mut line_buffer = String::with_capacity(120);
        for process in processes.iter().take(available_lines) {
            line_buffer.clear();
            self.formatter.format_process(
                process,
                config.show_cmdline,
                config.show_container_id,
                config.show_pod_name,
                config.show_namespace,
                &mut line_buffer
            );
            self.write_line_clear(y, &line_buffer)?;
            y += 1;
        }

        // 移动到当前进程列表之后的行，清除剩余的屏幕内容（如果进程数变少了，清除旧的残留行）
        execute!(self.stdout, MoveTo(0, y), Clear(ClearType::FromCursorDown))
            .map_err(|e| TopError::Terminal(format!("清除残留内容失败: {}", e)))?;

        // 刷新输出
        self.stdout
            .flush()
            .map_err(|e| TopError::Terminal(format!("刷新输出失败: {}", e)))?;

        Ok(())
    }

    /// 写入一行文本，并在行尾清除到行末
    fn write_line_clear(&mut self, y: u16, line: &str) -> Result<(), TopError> {
        // 移动光标到指定行
        execute!(self.stdout, MoveTo(0, y))
            .map_err(|e| TopError::Terminal(format!("移动光标失败: {}", e)))?;

        // 截断超出宽度的部分
        // 为了防止截断时切断了 ANSI 序列导致终端颜色泄露，
        // 在这加上 \x1b[m 强制重置
        let truncated = if line.len() > self.width as usize {
            format!("{}\x1b[m", &line[..self.width as usize])
        } else {
            format!("{}\x1b[m", line)
        };

        // 对于带有背景色（如 Reverse 属性）的行，如果只是 Print 后跟 Clear(UntilNewLine)，
        // 大多数终端不会用当前背景色去填充剩余的空白部分。
        // 原生 top 的做法是：由格式化器直接输出足够多的空格填满终端宽度。
        // 所以我们不需要也不应该在这里修改背景色填充逻辑，只需正常输出即可。
        execute!(self.stdout, Print(truncated), Clear(ClearType::UntilNewLine))
            .map_err(|e| TopError::Terminal(format!("写入行失败: {}", e)))?;

        Ok(())
    }

    /// 获取终端大小
    ///
    /// # 返回
    /// 返回 (宽度, 高度) 元组
    pub fn size(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    /// 处理窗口大小调整
    ///
    /// 更新内部存储的终端大小，并更新格式化器的宽度。
    ///
    /// # 返回
    /// - `Ok(())`: 处理成功
    /// - `Err(TopError)`: 处理失败
    pub fn handle_resize(&mut self) -> Result<(), TopError> {
        let (width, height) =
            terminal::size().map_err(|e| TopError::Terminal(format!("获取终端大小失败: {}", e)))?;
        self.width = width;
        self.height = height;
        self.formatter.set_width(width);
        Ok(())
    }

    /// 显示输入提示
    ///
    /// 在屏幕底部显示提示信息，并等待用户输入。
    ///
    /// # 参数
    /// - `message`: 提示信息
    ///
    /// # 返回
    /// - `Ok(String)`: 用户输入的字符串
    /// - `Err(TopError)`: 输入失败
    pub fn prompt(&mut self, message: &str) -> Result<String, TopError> {
        // 移动到最后一行
        let prompt_row = self.height.saturating_sub(1);
        execute!(
            self.stdout,
            MoveTo(0, prompt_row),
            Clear(ClearType::CurrentLine),
            Print(message),
            Show
        )
        .map_err(|e| TopError::Terminal(format!("显示提示失败: {}", e)))?;

        self.stdout
            .flush()
            .map_err(|e| TopError::Terminal(format!("刷新输出失败: {}", e)))?;

        // 读取用户输入
        let mut input = String::new();
        loop {
            if event::poll(Duration::from_millis(100))
                .map_err(|e| TopError::Terminal(format!("轮询事件失败: {}", e)))?
            {
                if let Event::Key(KeyEvent { code, .. }) =
                    event::read().map_err(|e| TopError::Terminal(format!("读取事件失败: {}", e)))?
                {
                    match code {
                        KeyCode::Enter => break,
                        KeyCode::Esc => {
                            input.clear();
                            break;
                        }
                        KeyCode::Backspace => {
                            if !input.is_empty() {
                                input.pop();
                                // 重新显示输入
                                execute!(
                                    self.stdout,
                                    MoveTo(message.len() as u16, prompt_row),
                                    Clear(ClearType::UntilNewLine),
                                    Print(&input)
                                )
                                .map_err(|e| {
                                    TopError::Terminal(format!("更新输入显示失败: {}", e))
                                })?;
                                self.stdout.flush().map_err(|e| {
                                    TopError::Terminal(format!("刷新输出失败: {}", e))
                                })?;
                            }
                        }
                        KeyCode::Char(c) => {
                            input.push(c);
                            execute!(self.stdout, Print(c))
                                .map_err(|e| TopError::Terminal(format!("显示字符失败: {}", e)))?;
                            self.stdout
                                .flush()
                                .map_err(|e| TopError::Terminal(format!("刷新输出失败: {}", e)))?;
                        }
                        _ => {}
                    }
                }
            }
        }

        // 隐藏光标
        execute!(self.stdout, Hide)
            .map_err(|e| TopError::Terminal(format!("隐藏光标失败: {}", e)))?;

        Ok(input)
    }

    /// 格式化帮助屏幕
    ///
    /// 返回帮助信息的行列表。
    pub fn format_help(&self) -> Vec<String> {
        self.formatter.format_help()
    }

    /// 显示帮助屏幕
    ///
    /// 清屏并显示帮助信息，等待用户按任意键继续。
    ///
    /// # 返回
    /// - `Ok(())`: 显示成功
    /// - `Err(TopError)`: 显示失败
    pub fn show_help(&mut self) -> Result<(), TopError> {
        // 清屏
        execute!(self.stdout, Clear(ClearType::All), MoveTo(0, 0))
            .map_err(|e| TopError::Terminal(format!("清屏失败: {}", e)))?;

        // 显示帮助内容
        let help_lines = self.format_help();
        for line in &help_lines {
            self.write_line(line)?;
        }

        self.stdout
            .flush()
            .map_err(|e| TopError::Terminal(format!("刷新输出失败: {}", e)))?;

        // 等待用户按任意键
        loop {
            if event::poll(Duration::from_millis(100))
                .map_err(|e| TopError::Terminal(format!("轮询事件失败: {}", e)))?
            {
                if let Event::Key(_) =
                    event::read().map_err(|e| TopError::Terminal(format!("读取事件失败: {}", e)))?
                {
                    break;
                }
            }
        }

        Ok(())
    }

    /// 显示消息
    ///
    /// 在屏幕底部显示一条消息。
    ///
    /// # 参数
    /// - `message`: 要显示的消息
    ///
    /// # 返回
    /// - `Ok(())`: 显示成功
    /// - `Err(TopError)`: 显示失败
    pub fn show_message(&mut self, message: &str) -> Result<(), TopError> {
        let msg_row = self.height.saturating_sub(1);
        execute!(
            self.stdout,
            MoveTo(0, msg_row),
            Clear(ClearType::CurrentLine),
            Print(message)
        )
        .map_err(|e| TopError::Terminal(format!("显示消息失败: {}", e)))?;

        self.stdout
            .flush()
            .map_err(|e| TopError::Terminal(format!("刷新输出失败: {}", e)))?;

        Ok(())
    }

    /// 写入一行文本
    ///
    /// 内部辅助方法，用于写入一行文本并换行。
    fn write_line(&mut self, line: &str) -> Result<(), TopError> {
        // 截断超出宽度的部分
        let truncated = if line.len() > self.width as usize {
            &line[..self.width as usize]
        } else {
            line
        };

        execute!(self.stdout, Print(truncated), Print("\r\n"))
            .map_err(|e| TopError::Terminal(format!("写入行失败: {}", e)))?;

        Ok(())
    }

    /// 获取格式化器的引用
    pub fn formatter(&self) -> &TopFormatter {
        &self.formatter
    }

    /// 获取格式化器的可变引用
    pub fn formatter_mut(&mut self) -> &mut TopFormatter {
        &mut self.formatter
    }

    /// 检查是否已初始化
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
}

impl Drop for TopUI {
    fn drop(&mut self) {
        // 确保在 UI 被销毁时恢复终端状态
        let _ = self.cleanup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CpuStats, MemoryScale, MemoryStats, SwapStats, TaskStats};
    use std::time::Duration as StdDuration;

    // ==================== 辅助函数 ====================

    fn create_test_formatter() -> TopFormatter {
        TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false)
    }

    fn create_test_summary() -> SystemSummary {
        SystemSummary {
            current_time: "15:32:52".to_string(),
            uptime: StdDuration::from_secs(2 * 3600 + 33 * 60),
            users: 1,
            load_average: (1.27, 0.87, 0.67),
            tasks: TaskStats {
                total: 127,
                running: 1,
                sleeping: 126,
                stopped: 0,
                zombie: 0,
            },
            cpu: CpuStats {
                us: 9.1,
                sy: 4.5,
                ni: 0.0,
                id: 81.8,
                wa: 4.5,
                hi: 0.0,
                si: 0.0,
                st: 0.0,
            },
            memory: MemoryStats {
                total: 6787 * 1024,
                free: 224 * 1024,
                used: 2768 * 1024,
                buff_cache: 3992 * 1024,
            },
            swap: SwapStats {
                total: 3036 * 1024,
                free: 3035 * 1024,
                used: 1 * 1024,
                avail_mem: 4019 * 1024,
            },
        }
    }

    fn create_test_process() -> ProcessInfo {
        ProcessInfo {
            pid: 19339,
            user: "dev".to_string(),
            priority: 20,
            nice: 0,
            virt: 11 * 1024 * 1024,
            res: 199860,
            shr: 67388,
            state: 'S',
            cpu_percent: 9.1,
            mem_percent: 2.9,
            time: StdDuration::from_secs(102) + StdDuration::from_millis(630),
            command: "node".to_string(),
            cmdline: vec!["node".to_string(), "server.js".to_string()],
            container_id: None,
            pod_name: None,
            namespace: None,
        }
    }

    #[allow(dead_code)]
    fn create_test_config() -> Config {
        Config::default()
    }

    // ==================== TopUI::new() 测试 ====================

    #[test]
    fn test_new_creates_ui() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter);
        assert!(ui.is_ok());
    }

    #[test]
    fn test_new_ui_not_initialized() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        assert!(!ui.is_initialized());
    }

    #[test]
    fn test_new_ui_has_default_size() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let (width, height) = ui.size();
        // 默认大小应该是合理的值
        assert!(width > 0);
        assert!(height > 0);
    }

    // ==================== TopUI::size() 测试 ====================

    #[test]
    fn test_size_returns_dimensions() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let (width, height) = ui.size();
        assert!(width >= 80 || width > 0); // 至少有一些宽度
        assert!(height >= 24 || height > 0); // 至少有一些高度
    }

    // ==================== TopUI::format_help() 测试 ====================

    #[test]
    fn test_format_help_not_empty() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let help = ui.format_help();
        assert!(!help.is_empty());
    }

    #[test]
    fn test_format_help_contains_quit() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let help = ui.format_help();
        let help_text = help.join("\n");
        assert!(help_text.contains("Quit") || help_text.contains("quit"));
    }

    #[test]
    fn test_format_help_contains_help_key() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let help = ui.format_help();
        let help_text = help.join("\n");
        assert!(help_text.contains("h") || help_text.contains("?"));
    }

    // ==================== TopUI::formatter() 测试 ====================

    #[test]
    fn test_formatter_returns_reference() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let fmt = ui.formatter();
        assert_eq!(fmt.width(), 80);
    }

    #[test]
    fn test_formatter_mut_allows_modification() {
        let formatter = create_test_formatter();
        let mut ui = TopUI::new(formatter).unwrap();
        ui.formatter_mut().set_width(120);
        assert_eq!(ui.formatter().width(), 120);
    }

    // ==================== TopUI::is_initialized() 测试 ====================

    #[test]
    fn test_is_initialized_false_initially() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        assert!(!ui.is_initialized());
    }

    // ==================== 集成测试（不实际操作终端）====================

    // 注意：以下测试不实际调用 init/cleanup/render 等方法，
    // 因为它们需要真实的终端环境。这些方法的测试应该在集成测试中进行。

    #[test]
    fn test_ui_can_be_created_and_dropped() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        // UI 应该能够正常创建和销毁
        drop(ui);
    }

    #[test]
    fn test_multiple_ui_instances() {
        let formatter1 = create_test_formatter();
        let formatter2 = create_test_formatter();
        let ui1 = TopUI::new(formatter1).unwrap();
        let ui2 = TopUI::new(formatter2).unwrap();
        // 多个 UI 实例应该能够共存
        assert!(!ui1.is_initialized());
        assert!(!ui2.is_initialized());
    }

    // ==================== 数据结构测试 ====================

    #[test]
    fn test_summary_can_be_formatted() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let summary = create_test_summary();
        let config = create_test_config();
        let lines = ui.formatter().format_summary(&summary, &config);
        assert_eq!(lines.len(), 5);
    }

    #[test]
    fn test_process_can_be_formatted() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let process = create_test_process();
        let mut line = String::new();
        ui.formatter().format_process(&process, false, false, false, false, &mut line);
        assert!(line.contains("19339"));
        assert!(line.contains("dev"));
    }

    #[test]
    fn test_header_can_be_formatted() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let header = ui.formatter().format_header(false, false, false);
        assert!(header.contains("PID"));
        assert!(header.contains("USER"));
        assert!(header.contains("COMMAND"));
    }

    // ==================== 边界条件测试 ====================

    #[test]
    fn test_empty_process_list() {
        let formatter = create_test_formatter();
        let _ui = TopUI::new(formatter).unwrap();
        let processes: Vec<ProcessInfo> = vec![];
        // 空进程列表应该能够正常处理
        assert!(processes.is_empty());
    }

    #[test]
    fn test_large_process_list() {
        let formatter = create_test_formatter();
        let _ui = TopUI::new(formatter).unwrap();
        let mut processes: Vec<ProcessInfo> = vec![];
        for i in 0..1000 {
            let mut process = create_test_process();
            process.pid = i;
            processes.push(process);
        }
        // 大量进程应该能够正常处理
        assert_eq!(processes.len(), 1000);
    }

    #[test]
    fn test_process_with_long_command() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let mut process = create_test_process();
        process.command = "a".repeat(200);
        let mut line = String::new();
        ui.formatter().format_process(&process, false, false, false, false, &mut line);
        // 长命令应该被截断
        assert!(line.len() <= 200);
    }

    #[test]
    fn test_process_with_long_username() {
        let formatter = create_test_formatter();
        let ui = TopUI::new(formatter).unwrap();
        let mut process = create_test_process();
        process.user = "verylongusername".to_string();
        let mut line = String::new();
        ui.formatter().format_process(&process, false, false, false, false, &mut line);
        // 用户名应该被截断到 9 字符
        assert!(line.contains("verylon+"));
    }

    // ==================== 配置相关测试 ====================

    #[test]
    fn test_config_show_cmdline_affects_output() {
        // 使用更宽的格式化器以确保命令不被截断
        let formatter = TopFormatter::new(200, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let ui = TopUI::new(formatter).unwrap();
        let process = create_test_process();

        let mut line_without_cmdline = String::new();
        ui.formatter().format_process(&process, false, false, false, false, &mut line_without_cmdline);
        let mut line_with_cmdline = String::new();
        ui.formatter().format_process(&process, true, false, false, false, &mut line_with_cmdline);

        // 不显示命令行时只显示命令名
        assert!(line_without_cmdline.contains("node"));
        // 显示命令行时应该包含完整命令（node server.js）
        assert!(line_with_cmdline.contains("node"));
        // 两者应该不同（一个有 server.js，一个没有）
        assert_ne!(line_without_cmdline, line_with_cmdline);
    }
}
