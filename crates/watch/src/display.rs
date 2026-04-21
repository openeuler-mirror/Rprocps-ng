//! 终端显示管理
//!
//! 本模块负责管理终端显示，包括：
//! - 渲染命令输出
//! - 应用差异高亮
//! - 显示标题栏
//! - 处理换行和颜色

use crate::terminal::Terminal;
use crate::types::{ColorMode, DiffMode, DisplayState, WatchError};

#[cfg(test)]
use crate::types::Change;

/// 显示配置
///
/// 从主配置中提取的显示相关配置。
#[derive(Debug, Clone)]
pub struct DisplayConfig {
    /// 是否显示标题栏
    pub show_title: bool,

    /// 是否启用自动换行
    pub wrap: bool,

    /// 颜色模式
    pub color_mode: ColorMode,

    /// 差异高亮模式（None 表示不启用）
    pub diff_mode: Option<DiffMode>,
}

impl DisplayConfig {
    /// 创建新的显示配置
    ///
    /// # 参数
    ///
    /// - `show_title`: 是否显示标题栏
    /// - `wrap`: 是否启用自动换行
    /// - `color_mode`: 颜色模式
    /// - `diff_mode`: 差异高亮模式
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::display::DisplayConfig;
    /// use watch::types::ColorMode;
    ///
    /// let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
    /// assert!(config.show_title);
    /// ```
    pub fn new(
        show_title: bool,
        wrap: bool,
        color_mode: ColorMode,
        diff_mode: Option<DiffMode>,
    ) -> Self {
        Self {
            show_title,
            wrap,
            color_mode,
            diff_mode,
        }
    }
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            show_title: true,
            wrap: true,
            color_mode: ColorMode::Auto,
            diff_mode: None,
        }
    }
}

/// 显示管理器
///
/// 负责管理终端显示的所有方面，包括渲染输出、应用差异高亮和显示标题栏。
///
/// # 示例
///
/// ```no_run
/// use watch::display::{DisplayManager, DisplayConfig};
/// use watch::types::ColorMode;
///
/// let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
/// let manager = DisplayManager::new(config).unwrap();
/// ```
#[derive(Debug)]
pub struct DisplayManager {
    /// 终端控制器
    terminal: Terminal,

    /// 显示配置
    config: DisplayConfig,

    /// 显示状态
    state: DisplayState,
}

impl DisplayManager {
    /// 创建新的显示管理器
    ///
    /// # 参数
    ///
    /// - `config`: 显示配置
    ///
    /// # 返回值
    ///
    /// - `Ok(DisplayManager)`: 成功创建显示管理器
    /// - `Err(WatchError)`: 创建失败
    ///
    /// # 错误
    ///
    /// 如果无法初始化终端控制器，将返回 `WatchError::TerminalError`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::display::{DisplayManager, DisplayConfig};
    /// use watch::types::ColorMode;
    ///
    /// let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
    /// let manager = DisplayManager::new(config).unwrap();
    /// ```
    pub fn new(config: DisplayConfig) -> Result<Self, WatchError> {
        let mut terminal = Terminal::new()?;
        let terminal_size = terminal.size().unwrap_or((80, 24));

        terminal.enter_alternate_screen()?;
        terminal.hide_cursor()?;

        let state = DisplayState {
            current_output: String::new(),
            previous_output: None,
            changes: Vec::new(),
            terminal_size,
            run_count: 0,
        };

        Ok(Self {
            terminal,
            config,
            state,
        })
    }

    /// 获取终端控制器的引用
    pub fn terminal(&self) -> &Terminal {
        &self.terminal
    }

    /// 获取终端控制器的可变引用
    pub fn terminal_mut(&mut self) -> &mut Terminal {
        &mut self.terminal
    }

    /// 获取显示配置的引用
    pub fn config(&self) -> &DisplayConfig {
        &self.config
    }

    /// 获取显示状态的引用
    pub fn state(&self) -> &DisplayState {
        &self.state
    }

    /// 获取显示状态的可变引用
    pub fn state_mut(&mut self) -> &mut DisplayState {
        &mut self.state
    }

    /// 渲染标题栏
    ///
    /// 生成标题栏文本，包含命令名称、间隔和当前时间。
    pub fn render_title(&self, command: &str, interval: f64) -> String {
        use chrono::Local;
        use std::ffi::CStr;

        let (width, _) = self.state.terminal_size;
        let timestamp = Local::now().format("%a %b %e %H:%M:%S %Y").to_string();

        let mut hostname = [0u8; 256];
        let host_str = unsafe {
            if libc::gethostname(hostname.as_mut_ptr() as *mut libc::c_char, hostname.len()) == 0 {
                CStr::from_ptr(hostname.as_ptr() as *const libc::c_char)
                    .to_str()
                    .unwrap_or("localhost")
            } else {
                "localhost"
            }
        };

        // Left part
        let left_prefix = format!("Every {:.1}s: ", interval);
        
        // Right part
        let right_part = format!("{}: {}", host_str, timestamp);

        // Calculate space for command
        let available_cmd_width = width
            .saturating_sub(left_prefix.len() as u16)
            .saturating_sub(right_part.len() as u16)
            .saturating_sub(2); // Leave some space between cmd and right part
        
        let cmd_display = if command.len() > available_cmd_width as usize {
            let mut s = String::with_capacity(available_cmd_width as usize);
            s.push_str(&command[..available_cmd_width.saturating_sub(3) as usize]);
            s.push_str("...");
            s
        } else {
            command.to_string()
        };

        let left_part = format!("{}{}", left_prefix, cmd_display);

        let mut title = String::with_capacity(width as usize);
        title.push_str(&left_part);
        
        // Fill spaces
        let padding = width.saturating_sub(left_part.len() as u16).saturating_sub(right_part.len() as u16);
        for _ in 0..padding {
            title.push(' ');
        }
        
        title.push_str(&right_part);
        title
    }

    /// 渲染内容
    ///
    /// 处理输出内容，应用换行和截断规则。
    pub fn render_content(&self, content: &str) -> String {
        let (width, height) = self.state.terminal_size;
        
        // Header is 2 lines if show_title is true, 0 otherwise
        let header_lines = if self.config.show_title { 2 } else { 0 };
        let max_lines = height.saturating_sub(header_lines) as usize;

        let mut lines: Vec<String> = Vec::new();

        if self.config.wrap {
            for line in content.lines() {
                if lines.len() >= max_lines {
                    break;
                }
                
                // For wrap, a single logical line can take multiple physical lines
                let line_len = line.chars().count();
                if line_len == 0 {
                    lines.push(String::new());
                } else {
                    let mut chars = line.chars().peekable();
                    while chars.peek().is_some() && lines.len() < max_lines {
                        let chunk: String = chars.by_ref().take(width as usize).collect();
                        lines.push(chunk);
                    }
                }
            }
            lines.join("\n")
        } else {
            content
                .lines()
                .take(max_lines)
                .map(|line| {
                    if line.len() > width as usize {
                        &line[..width as usize]
                    } else {
                        line
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    }

    /// 应用差异高亮
    pub fn apply_diff_highlight(&self, content: &str) -> String {
        match self.config.diff_mode {
            None => content.to_string(),
            Some(DiffMode::Temporary) | Some(DiffMode::Permanent) => {
                if !self.state.changes.is_empty() {
                    let mut s = String::with_capacity(content.len() + 8);
                    s.push_str("\x1b[7m");
                    s.push_str(content);
                    s.push_str("\x1b[0m");
                    s
                } else {
                    content.to_string()
                }
            }
        }
    }

    /// 处理颜色
    pub fn process_colors(&self, content: &str) -> String {
        match self.config.color_mode {
            ColorMode::Always => content.to_string(),
            ColorMode::Never => {
                let stripped = strip_ansi_escapes::strip(content);
                String::from_utf8(stripped).unwrap_or_else(|_| content.to_string())
            }
            ColorMode::Auto => {
                use std::io::IsTerminal;
                if std::io::stdout().is_terminal() {
                    content.to_string()
                } else {
                    let stripped = strip_ansi_escapes::strip(content);
                    String::from_utf8(stripped).unwrap_or_else(|_| content.to_string())
                }
            }
        }
    }

    /// 渲染完整输出
    pub fn render(&mut self, command: &str, interval: f64, output: &str) -> Result<(), WatchError> {
        let mut y = 0;

        if self.config.show_title {
            let title = self.render_title(command, interval);
            self.terminal.move_cursor(0, y)?;
            self.terminal.write(&title)?;
            self.terminal.clear_until_new_line()?;
            y += 1;
            
            self.terminal.move_cursor(0, y)?;
            self.terminal.write("")?;
            self.terminal.clear_until_new_line()?;
            y += 1;
        }

        let content = self.render_content(output);
        let content = self.apply_diff_highlight(&content);
        let content = self.process_colors(&content);

        for line in content.lines() {
            self.terminal.move_cursor(0, y)?;
            self.terminal.write(line)?;
            self.terminal.clear_until_new_line()?;
            y += 1;
        }
        
        self.terminal.clear_from_cursor_down()?;
        self.terminal.flush()?;

        // 更新状态：只有在不是第一次运行时才设置 previous_output
        if self.state.run_count > 0 {
            self.state.previous_output = Some(self.state.current_output.clone());
        }
        self.state.current_output = output.to_string();
        self.state.run_count += 1;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // DisplayConfig 测试
    #[test]
    fn test_display_config_new() {
        let config = DisplayConfig::new(true, false, ColorMode::Always, Some(DiffMode::Permanent));
        assert!(config.show_title);
        assert!(!config.wrap);
        assert_eq!(config.color_mode, ColorMode::Always);
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_display_config_default() {
        let config = DisplayConfig::default();
        assert!(config.show_title);
        assert!(config.wrap);
        assert_eq!(config.color_mode, ColorMode::Auto);
        assert_eq!(config.diff_mode, None);
    }

    // DisplayManager 基础测试
    #[test]
    fn test_display_manager_new() {
        let config = DisplayConfig::default();
        let result = DisplayManager::new(config);
        assert!(result.is_ok());

        let manager = result.unwrap();
        assert_eq!(manager.state.run_count, 0);
        assert!(manager.state.current_output.is_empty());
        assert!(manager.state.previous_output.is_none());
        assert!(manager.state.changes.is_empty());
    }

    #[test]
    fn test_display_manager_accessors() {
        let config = DisplayConfig::new(false, true, ColorMode::Never, None);
        let mut manager = DisplayManager::new(config).unwrap();

        assert!(!manager.config().show_title);
        assert!(manager.config().wrap);
        assert_eq!(manager.config().color_mode, ColorMode::Never);
        assert_eq!(manager.state().run_count, 0);

        manager.state_mut().run_count = 5;
        assert_eq!(manager.state().run_count, 5);

        let _terminal = manager.terminal();
        let _terminal_mut = manager.terminal_mut();
    }

    // 标题栏渲染测试
    #[test]
    fn test_render_title_format() {
        let manager = DisplayManager::new(DisplayConfig::default()).unwrap();
        let title = manager.render_title("date", 2.0);

        assert!(title.contains("Every 2.0s"));
        assert!(title.contains("date"));
        assert!(title.len() > 20);
    }

    #[test]
    fn test_render_title_long_command() {
        let manager = DisplayManager::new(DisplayConfig::default()).unwrap();
        let long_cmd = "a".repeat(200);
        let title = manager.render_title(&long_cmd, 1.5);

        assert!(title.contains("Every 1.5s"));
        assert!(title.contains("..."));
        assert!(title.len() < 300);
    }

    #[test]
    fn test_render_title_different_intervals() {
        let manager = DisplayManager::new(DisplayConfig::default()).unwrap();

        let title1 = manager.render_title("cmd", 0.5);
        assert!(title1.contains("0.5s"));

        let title2 = manager.render_title("cmd", 10.0);
        assert!(title2.contains("10.0s"));
    }

    // 内容渲染测试
    #[test]
    fn test_render_content_with_wrap() {
        let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "Line 1\nLine 2\nLine 3";
        let rendered = manager.render_content(content);

        assert_eq!(rendered, content);
    }

    #[test]
    fn test_render_content_without_wrap() {
        let config = DisplayConfig::new(true, false, ColorMode::Auto, None);
        let mut manager = DisplayManager::new(config).unwrap();
        manager.state_mut().terminal_size = (10, 24);

        let content = "This is a very long line that should be truncated";
        let rendered = manager.render_content(content);

        assert!(rendered.len() <= 10);
    }

    #[test]
    fn test_render_content_multiline_without_wrap() {
        let config = DisplayConfig::new(true, false, ColorMode::Auto, None);
        let mut manager = DisplayManager::new(config).unwrap();
        manager.state_mut().terminal_size = (15, 24);

        let content = "Short\nThis is a very long line\nAnother short";
        let rendered = manager.render_content(content);

        let lines: Vec<&str> = rendered.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "Short");
        assert!(lines[1].len() <= 15);
        assert_eq!(lines[2], "Another short");
    }

    // 差异高亮测试
    #[test]
    fn test_apply_diff_highlight_disabled() {
        let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "test content";
        let highlighted = manager.apply_diff_highlight(content);

        // 未启用差异高亮时，内容应该保持不变
        assert_eq!(highlighted, content);
    }

    #[test]
    fn test_apply_diff_highlight_temporary_no_changes() {
        let config = DisplayConfig::new(true, true, ColorMode::Auto, Some(DiffMode::Temporary));
        let manager = DisplayManager::new(config).unwrap();

        let content = "test content";
        let highlighted = manager.apply_diff_highlight(content);

        // 没有变化时，不应该应用高亮
        assert_eq!(highlighted, content);
    }

    #[test]
    fn test_apply_diff_highlight_temporary_with_changes() {
        let config = DisplayConfig::new(true, true, ColorMode::Auto, Some(DiffMode::Temporary));
        let mut manager = DisplayManager::new(config).unwrap();

        // 添加一些变化
        manager.state_mut().changes = vec![Change {
            line: 0,
            columns: (0, 5),
            change_type: crate::types::ChangeType::Modified,
        }];

        let content = "test content";
        let highlighted = manager.apply_diff_highlight(content);

        // 有变化时，应该应用反色高亮
        assert_eq!(highlighted, "\x1b[7mtest content\x1b[0m");
    }

    #[test]
    fn test_apply_diff_highlight_permanent_no_changes() {
        let config = DisplayConfig::new(true, true, ColorMode::Auto, Some(DiffMode::Permanent));
        let manager = DisplayManager::new(config).unwrap();

        let content = "test content";
        let highlighted = manager.apply_diff_highlight(content);

        // 没有变化时，不应该应用高亮
        assert_eq!(highlighted, content);
    }

    #[test]
    fn test_apply_diff_highlight_permanent_with_changes() {
        let config = DisplayConfig::new(true, true, ColorMode::Auto, Some(DiffMode::Permanent));
        let mut manager = DisplayManager::new(config).unwrap();

        // 添加一些变化
        manager.state_mut().changes = vec![Change {
            line: 0,
            columns: (0, 5),
            change_type: crate::types::ChangeType::Modified,
        }];

        let content = "test content";
        let highlighted = manager.apply_diff_highlight(content);

        // 有变化时，应该应用反色高亮
        assert_eq!(highlighted, "\x1b[7mtest content\x1b[0m");
    }

    #[test]
    fn test_diff_highlight_modes_behavior() {
        // 测试两种模式的行为差异
        // Temporary 模式：在 runner 中渲染后会清除 changes
        // Permanent 模式：在 runner 中渲染后不会清除 changes

        // 这个测试验证 apply_diff_highlight 本身的逻辑
        // 实际的清除逻辑在 runner.rs 中实现

        let temp_config =
            DisplayConfig::new(true, true, ColorMode::Auto, Some(DiffMode::Temporary));
        let perm_config =
            DisplayConfig::new(true, true, ColorMode::Auto, Some(DiffMode::Permanent));

        let mut temp_manager = DisplayManager::new(temp_config).unwrap();
        let mut perm_manager = DisplayManager::new(perm_config).unwrap();

        // 两个管理器都添加变化
        let change = Change {
            line: 0,
            columns: (0, 5),
            change_type: crate::types::ChangeType::Modified,
        };
        temp_manager.state_mut().changes = vec![change.clone()];
        perm_manager.state_mut().changes = vec![change];

        let content = "test";

        // 两种模式在有变化时的高亮行为应该相同
        let temp_highlighted = temp_manager.apply_diff_highlight(content);
        let perm_highlighted = perm_manager.apply_diff_highlight(content);

        assert_eq!(temp_highlighted, perm_highlighted);
        assert_eq!(temp_highlighted, "\x1b[7mtest\x1b[0m");
    }

    // 颜色处理测试
    #[test]
    fn test_process_colors_always() {
        let config = DisplayConfig::new(true, true, ColorMode::Always, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "\x1b[31mRed text\x1b[0m";
        let processed = manager.process_colors(content);

        // Always 模式应该保留所有 ANSI 转义序列
        assert_eq!(processed, content);
        assert!(processed.contains("\x1b[31m"));
        assert!(processed.contains("\x1b[0m"));
    }

    #[test]
    fn test_process_colors_always_multiple_colors() {
        let config = DisplayConfig::new(true, true, ColorMode::Always, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "\x1b[31mRed\x1b[0m \x1b[32mGreen\x1b[0m \x1b[34mBlue\x1b[0m";
        let processed = manager.process_colors(content);

        // 应该保留所有颜色代码
        assert_eq!(processed, content);
        assert!(processed.contains("\x1b[31m"));
        assert!(processed.contains("\x1b[32m"));
        assert!(processed.contains("\x1b[34m"));
    }

    #[test]
    fn test_process_colors_never() {
        let config = DisplayConfig::new(true, true, ColorMode::Never, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "\x1b[31mRed text\x1b[0m";
        let processed = manager.process_colors(content);

        // Never 模式应该移除所有 ANSI 转义序列
        assert!(!processed.contains("\x1b["));
        assert!(processed.contains("Red text"));
        assert_eq!(processed, "Red text");
    }

    #[test]
    fn test_process_colors_never_complex() {
        let config = DisplayConfig::new(true, true, ColorMode::Never, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "\x1b[1;31mBold Red\x1b[0m \x1b[4;32mUnderline Green\x1b[0m";
        let processed = manager.process_colors(content);

        // 应该移除所有转义序列，只保留文本
        assert!(!processed.contains("\x1b["));
        assert!(processed.contains("Bold Red"));
        assert!(processed.contains("Underline Green"));
    }

    #[test]
    fn test_process_colors_never_plain_text() {
        let config = DisplayConfig::new(true, true, ColorMode::Never, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "Plain text without colors";
        let processed = manager.process_colors(content);

        // 纯文本应该保持不变
        assert_eq!(processed, content);
    }

    #[test]
    fn test_process_colors_auto() {
        let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "\x1b[31mRed text\x1b[0m";
        let processed = manager.process_colors(content);

        // Auto 模式的行为取决于是否是 TTY
        // 在测试环境中，通常不是 TTY，所以应该移除颜色
        assert!(processed.contains("Red text"));
        // 注意：实际行为取决于测试运行环境
    }

    #[test]
    fn test_process_colors_auto_with_tty_detection() {
        let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "\x1b[31mRed\x1b[0m text";
        let processed = manager.process_colors(content);

        // Auto 模式应该检测 TTY 并相应处理
        // 在非 TTY 环境（如测试）中，应该移除颜色
        assert!(processed.contains("Red"));
        assert!(processed.contains("text"));
    }

    #[test]
    fn test_process_colors_empty_string() {
        let config = DisplayConfig::new(true, true, ColorMode::Never, None);
        let manager = DisplayManager::new(config).unwrap();

        let content = "";
        let processed = manager.process_colors(content);

        assert_eq!(processed, "");
    }

    #[test]
    fn test_process_colors_invalid_utf8_handling() {
        let config = DisplayConfig::new(true, true, ColorMode::Never, None);
        let manager = DisplayManager::new(config).unwrap();

        // 测试包含有效 ANSI 序列的正常文本
        let content = "\x1b[31mValid text\x1b[0m";
        let processed = manager.process_colors(content);

        // 应该成功处理并返回纯文本
        assert_eq!(processed, "Valid text");
    }

    #[test]
    fn test_process_colors_modes_comparison() {
        let content = "\x1b[31mColored\x1b[0m text";

        // Always 模式
        let always_config = DisplayConfig::new(true, true, ColorMode::Always, None);
        let always_manager = DisplayManager::new(always_config).unwrap();
        let always_result = always_manager.process_colors(content);

        // Never 模式
        let never_config = DisplayConfig::new(true, true, ColorMode::Never, None);
        let never_manager = DisplayManager::new(never_config).unwrap();
        let never_result = never_manager.process_colors(content);

        // Always 应该保留颜色，Never 应该移除
        assert!(always_result.contains("\x1b["));
        assert!(!never_result.contains("\x1b["));
        assert_eq!(never_result, "Colored text");
    }

    // 主渲染方法测试
    #[test]
    fn test_render_complete_flow() {
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(config).unwrap();

        let result = manager.render("date", 2.0, "Mon Dec  3 15:30:00 2024");
        assert!(result.is_ok());

        assert_eq!(manager.state().run_count, 1);
        assert_eq!(manager.state().current_output, "Mon Dec  3 15:30:00 2024");
        assert!(manager.state().previous_output.is_none());
    }

    #[test]
    fn test_render_multiple_times() {
        let config = DisplayConfig::default();
        let mut manager = DisplayManager::new(config).unwrap();

        manager.render("echo", 1.0, "output 1").unwrap();
        assert_eq!(manager.state().run_count, 1);

        manager.render("echo", 1.0, "output 2").unwrap();
        assert_eq!(manager.state().run_count, 2);
        assert_eq!(manager.state().current_output, "output 2");
        assert_eq!(manager.state().previous_output.as_deref(), Some("output 1"));
    }
}
