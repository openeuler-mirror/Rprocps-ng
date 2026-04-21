//! 终端控制
//!
//! 本模块负责底层终端操作，包括：
//! - 终端初始化和清理
//! - 全屏模式切换
//! - 光标控制
//! - 终端大小查询

use crate::types::WatchError;
use crossterm::{
    cursor, execute,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};

/// 终端控制器
///
/// 封装所有终端操作，提供统一的接口。
///
/// # 示例
///
/// ```no_run
/// use watch::terminal::Terminal;
///
/// let mut term = Terminal::new().unwrap();
/// term.enter_alternate_screen().unwrap();
/// // ... 使用终端
/// term.leave_alternate_screen().unwrap();
/// ```
#[derive(Debug)]
pub struct Terminal {
    /// 标准输出句柄
    stdout: io::Stdout,

    /// 是否处于备用屏幕模式
    in_alternate_screen: bool,

    /// 是否处于原始模式
    in_raw_mode: bool,
}

impl Terminal {
    /// 创建新的终端控制器
    ///
    /// # 返回值
    ///
    /// - `Ok(Terminal)`: 成功创建终端控制器
    /// - `Err(WatchError)`: 创建失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let term = Terminal::new().unwrap();
    /// ```
    pub fn new() -> Result<Self, WatchError> {
        Ok(Self {
            stdout: io::stdout(),
            in_alternate_screen: false,
            in_raw_mode: false,
        })
    }

    /// 进入备用屏幕模式
    ///
    /// 备用屏幕模式允许程序使用独立的屏幕缓冲区，
    /// 退出时不会影响原有的终端内容。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功进入备用屏幕
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.enter_alternate_screen().unwrap();
    /// ```
    pub fn enter_alternate_screen(&mut self) -> Result<(), WatchError> {
        if !self.in_alternate_screen {
            execute!(self.stdout, EnterAlternateScreen).map_err(|e| {
                WatchError::TerminalError("Failed to enter alternate screen", Some(e))
            })?;
            self.in_alternate_screen = true;
        }
        Ok(())
    }

    /// 离开备用屏幕模式
    ///
    /// 恢复到正常的终端屏幕。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功离开备用屏幕
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.enter_alternate_screen().unwrap();
    /// term.leave_alternate_screen().unwrap();
    /// ```
    pub fn leave_alternate_screen(&mut self) -> Result<(), WatchError> {
        if self.in_alternate_screen {
            execute!(self.stdout, LeaveAlternateScreen).map_err(|e| {
                WatchError::TerminalError("Failed to leave alternate screen", Some(e))
            })?;
            self.in_alternate_screen = false;
        }
        Ok(())
    }

    /// 启用原始模式
    ///
    /// 原始模式禁用行缓冲和回显，允许程序直接处理键盘输入。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功启用原始模式
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.enable_raw_mode().unwrap();
    /// ```
    pub fn enable_raw_mode(&mut self) -> Result<(), WatchError> {
        if !self.in_raw_mode {
            terminal::enable_raw_mode().map_err(|e| {
                WatchError::TerminalError("Failed to enable raw mode", Some(e))
            })?;
            self.in_raw_mode = true;
        }
        Ok(())
    }

    /// 禁用原始模式
    ///
    /// 恢复正常的终端输入处理。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功禁用原始模式
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.enable_raw_mode().unwrap();
    /// term.disable_raw_mode().unwrap();
    /// ```
    pub fn disable_raw_mode(&mut self) -> Result<(), WatchError> {
        if self.in_raw_mode {
            terminal::disable_raw_mode().map_err(|e| {
                WatchError::TerminalError("Failed to disable raw mode", Some(e))
            })?;
            self.in_raw_mode = false;
        }
        Ok(())
    }

    /// 检查是否处于备用屏幕模式
    ///
    /// # 返回值
    ///
    /// - `true`: 处于备用屏幕模式
    /// - `false`: 不在备用屏幕模式
    pub fn is_in_alternate_screen(&self) -> bool {
        self.in_alternate_screen
    }

    /// 检查是否处于原始模式
    ///
    /// # 返回值
    ///
    /// - `true`: 处于原始模式
    /// - `false`: 不在原始模式
    pub fn is_in_raw_mode(&self) -> bool {
        self.in_raw_mode
    }

    /// 清除屏幕
    ///
    /// 清除整个屏幕内容。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功清除屏幕
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.clear().unwrap();
    /// ```
    pub fn clear(&mut self) -> Result<(), WatchError> {
        execute!(self.stdout, Clear(ClearType::All))
            .map_err(|e| WatchError::TerminalError("Failed to clear screen", Some(e)))?;
        Ok(())
    }

    /// 清除当前行光标之后的内容
    pub fn clear_until_new_line(&mut self) -> Result<(), WatchError> {
        execute!(self.stdout, Clear(ClearType::UntilNewLine))
            .map_err(|e| WatchError::TerminalError("Failed to clear line", Some(e)))?;
        Ok(())
    }

    /// 清除光标之后的屏幕内容
    pub fn clear_from_cursor_down(&mut self) -> Result<(), WatchError> {
        execute!(self.stdout, Clear(ClearType::FromCursorDown))
            .map_err(|e| WatchError::TerminalError("Failed to clear from cursor down", Some(e)))?;
        Ok(())
    }

    /// 移动光标到指定位置
    ///
    /// # 参数
    ///
    /// - `x`: 列位置（从 0 开始）
    /// - `y`: 行位置（从 0 开始）
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功移动光标
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.move_cursor(0, 0).unwrap(); // 移动到左上角
    /// ```
    pub fn move_cursor(&mut self, x: u16, y: u16) -> Result<(), WatchError> {
        execute!(self.stdout, cursor::MoveTo(x, y)).map_err(|e| {
            WatchError::TerminalError("Failed to move cursor", Some(e))
        })?;
        Ok(())
    }

    /// 隐藏光标
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功隐藏光标
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.hide_cursor().unwrap();
    /// ```
    pub fn hide_cursor(&mut self) -> Result<(), WatchError> {
        execute!(self.stdout, cursor::Hide)
            .map_err(|e| WatchError::TerminalError("Failed to hide cursor", Some(e)))?;
        Ok(())
    }

    /// 显示光标
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功显示光标
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.show_cursor().unwrap();
    /// ```
    pub fn show_cursor(&mut self) -> Result<(), WatchError> {
        execute!(self.stdout, cursor::Show)
            .map_err(|e| WatchError::TerminalError("Failed to show cursor", Some(e)))?;
        Ok(())
    }

    /// 刷新输出缓冲区
    ///
    /// 确保所有待输出的内容都被写入终端。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功刷新
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.flush().unwrap();
    /// ```
    pub fn flush(&mut self) -> Result<(), WatchError> {
        self.stdout
            .flush()
            .map_err(|e| WatchError::TerminalError("Failed to flush output", Some(e)))?;
        Ok(())
    }

    /// 获取终端尺寸
    ///
    /// 返回终端的宽度和高度（以字符为单位）。
    ///
    /// # 返回值
    ///
    /// - `Ok((width, height))`: 成功获取尺寸
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let term = Terminal::new().unwrap();
    /// let (width, height) = term.size().unwrap();
    /// println!("终端尺寸: {}x{}", width, height);
    /// ```
    pub fn size(&self) -> Result<(u16, u16), WatchError> {
        terminal::size()
            .map_err(|e| WatchError::TerminalError("Failed to get terminal size", Some(e)))
    }

    /// 获取终端宽度
    ///
    /// 返回终端的宽度（以字符为单位）。
    ///
    /// # 返回值
    ///
    /// - `Ok(width)`: 成功获取宽度
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let term = Terminal::new().unwrap();
    /// let width = term.width().unwrap();
    /// println!("终端宽度: {}", width);
    /// ```
    pub fn width(&self) -> Result<u16, WatchError> {
        self.size().map(|(w, _)| w)
    }

    /// 获取终端高度
    ///
    /// 返回终端的高度（以字符为单位）。
    ///
    /// # 返回值
    ///
    /// - `Ok(height)`: 成功获取高度
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let term = Terminal::new().unwrap();
    /// let height = term.height().unwrap();
    /// println!("终端高度: {}", height);
    /// ```
    pub fn height(&self) -> Result<u16, WatchError> {
        self.size().map(|(_, h)| h)
    }

    /// 写入内容到终端
    ///
    /// 将字符串内容写入终端，不自动换行。
    ///
    /// # 参数
    ///
    /// - `content`: 要写入的内容
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功写入
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.write("Hello, ").unwrap();
    /// term.write("World!").unwrap();
    /// term.flush().unwrap();
    /// ```
    pub fn write(&mut self, content: &str) -> Result<(), WatchError> {
        write!(self.stdout, "{}", content).map_err(|e| {
            WatchError::TerminalError("Failed to write to terminal", Some(e))
        })?;
        Ok(())
    }

    /// 写入一行内容到终端
    ///
    /// 将字符串内容写入终端，并自动换行。
    ///
    /// # 参数
    ///
    /// - `content`: 要写入的内容
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功写入
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.write_line("Hello, World!").unwrap();
    /// term.flush().unwrap();
    /// ```
    pub fn write_line(&mut self, content: &str) -> Result<(), WatchError> {
        writeln!(self.stdout, "{}", content).map_err(|e| {
            WatchError::TerminalError("Failed to write line to terminal", Some(e))
        })?;
        Ok(())
    }

    /// 在指定位置写入内容
    ///
    /// 先移动光标到指定位置，然后写入内容。
    ///
    /// # 参数
    ///
    /// - `x`: 列位置（从 0 开始）
    /// - `y`: 行位置（从 0 开始）
    /// - `content`: 要写入的内容
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功写入
    /// - `Err(WatchError)`: 操作失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.write_at(10, 5, "Hello at (10, 5)").unwrap();
    /// term.flush().unwrap();
    /// ```
    pub fn write_at(&mut self, x: u16, y: u16, content: &str) -> Result<(), WatchError> {
        self.move_cursor(x, y)?;
        self.write(content)?;
        Ok(())
    }
}

impl Drop for Terminal {
    /// 清理终端状态
    ///
    /// 确保在 Terminal 被销毁时恢复终端到正常状态。
    ///
    /// 清理操作包括：
    /// - 显示光标（如果被隐藏）
    /// - 离开备用屏幕模式
    /// - 禁用原始模式
    ///
    /// 所有清理操作都会忽略错误，确保即使某个操作失败，
    /// 其他清理操作仍会继续执行。
    fn drop(&mut self) {
        // 尽力恢复终端状态，忽略所有错误
        // 按照相反的顺序清理，确保终端状态正确恢复

        // 1. 显示光标（防止光标被隐藏）
        let _ = self.show_cursor();

        // 2. 离开备用屏幕
        let _ = self.leave_alternate_screen();

        // 3. 禁用原始模式
        let _ = self.disable_raw_mode();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_new() {
        let term = Terminal::new();
        assert!(term.is_ok());

        let term = term.unwrap();
        assert!(!term.is_in_alternate_screen());
        assert!(!term.is_in_raw_mode());
    }

    #[test]
    fn test_terminal_alternate_screen_state() {
        let mut term = Terminal::new().unwrap();

        // 初始状态
        assert!(!term.is_in_alternate_screen());

        // 进入备用屏幕
        let result = term.enter_alternate_screen();
        assert!(result.is_ok());
        assert!(term.is_in_alternate_screen());

        // 重复进入应该是幂等的
        let result = term.enter_alternate_screen();
        assert!(result.is_ok());
        assert!(term.is_in_alternate_screen());

        // 离开备用屏幕
        let result = term.leave_alternate_screen();
        assert!(result.is_ok());
        assert!(!term.is_in_alternate_screen());

        // 重复离开应该是幂等的
        let result = term.leave_alternate_screen();
        assert!(result.is_ok());
        assert!(!term.is_in_alternate_screen());
    }

    #[test]
    fn test_terminal_raw_mode_state() {
        let mut term = Terminal::new().unwrap();

        // 初始状态
        assert!(!term.is_in_raw_mode());

        // 启用原始模式（在非 TTY 环境中可能失败）
        let result = term.enable_raw_mode();
        if result.is_ok() {
            assert!(term.is_in_raw_mode());

            // 重复启用应该是幂等的
            let result = term.enable_raw_mode();
            assert!(result.is_ok());
            assert!(term.is_in_raw_mode());

            // 禁用原始模式
            let result = term.disable_raw_mode();
            assert!(result.is_ok());
            assert!(!term.is_in_raw_mode());

            // 重复禁用应该是幂等的
            let result = term.disable_raw_mode();
            assert!(result.is_ok());
            assert!(!term.is_in_raw_mode());
        } else {
            // 在非 TTY 环境中，原始模式操作应该失败
            assert!(result.is_err());
            assert!(!term.is_in_raw_mode());
        }
    }

    #[test]
    fn test_terminal_drop_cleanup() {
        // 测试 Drop trait 是否正确清理
        {
            let mut term = Terminal::new().unwrap();
            term.enter_alternate_screen().unwrap();

            // 只在 TTY 环境中测试原始模式
            let _ = term.enable_raw_mode();

            assert!(term.is_in_alternate_screen());
            // term 在这里被 drop，应该自动清理
        }

        // 如果清理正确，终端应该恢复正常状态
        // 这个测试主要确保 drop 不会 panic
    }

    #[test]
    fn test_terminal_drop_with_hidden_cursor() {
        // 测试隐藏光标后的清理
        {
            let mut term = Terminal::new().unwrap();
            term.enter_alternate_screen().unwrap();
            term.hide_cursor().unwrap();
            // Drop 应该显示光标
        }
    }

    #[test]
    fn test_terminal_drop_partial_state() {
        // 测试部分状态下的清理
        {
            let mut term = Terminal::new().unwrap();
            // 只进入备用屏幕，不启用原始模式
            term.enter_alternate_screen().unwrap();
            // Drop 应该正确清理
        }

        {
            let mut term = Terminal::new().unwrap();
            // 只尝试启用原始模式（可能失败）
            let _ = term.enable_raw_mode();
            // Drop 应该正确清理
        }
    }

    #[test]
    fn test_terminal_drop_no_state_change() {
        // 测试没有状态改变时的清理
        {
            let _term = Terminal::new().unwrap();
            // 没有任何状态改变
            // Drop 应该安全执行
        }
    }

    #[test]
    fn test_terminal_multiple_operations() {
        let mut term = Terminal::new().unwrap();

        // 测试备用屏幕操作
        assert!(term.enter_alternate_screen().is_ok());
        assert!(term.is_in_alternate_screen());

        // 尝试启用原始模式（在非 TTY 环境中可能失败）
        let raw_mode_result = term.enable_raw_mode();

        if raw_mode_result.is_ok() {
            assert!(term.is_in_raw_mode());
            assert!(term.disable_raw_mode().is_ok());
            assert!(!term.is_in_raw_mode());
        }

        assert!(term.leave_alternate_screen().is_ok());
        assert!(!term.is_in_alternate_screen());
    }

    // 屏幕操作测试
    #[test]
    fn test_terminal_clear() {
        let mut term = Terminal::new().unwrap();

        // 清屏操作应该成功
        let result = term.clear();
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_move_cursor() {
        let mut term = Terminal::new().unwrap();

        // 移动光标到不同位置
        assert!(term.move_cursor(0, 0).is_ok());
        assert!(term.move_cursor(10, 5).is_ok());
        assert!(term.move_cursor(100, 50).is_ok());
    }

    #[test]
    fn test_terminal_cursor_visibility() {
        let mut term = Terminal::new().unwrap();

        // 隐藏光标
        let result = term.hide_cursor();
        assert!(result.is_ok());

        // 显示光标
        let result = term.show_cursor();
        assert!(result.is_ok());

        // 重复操作应该也能成功
        assert!(term.hide_cursor().is_ok());
        assert!(term.hide_cursor().is_ok());
        assert!(term.show_cursor().is_ok());
        assert!(term.show_cursor().is_ok());
    }

    #[test]
    fn test_terminal_flush() {
        let mut term = Terminal::new().unwrap();

        // 刷新操作应该成功
        let result = term.flush();
        assert!(result.is_ok());

        // 多次刷新也应该成功
        assert!(term.flush().is_ok());
        assert!(term.flush().is_ok());
    }

    #[test]
    fn test_terminal_screen_operations_combined() {
        let mut term = Terminal::new().unwrap();

        // 测试组合操作
        assert!(term.enter_alternate_screen().is_ok());
        assert!(term.clear().is_ok());
        assert!(term.hide_cursor().is_ok());
        assert!(term.move_cursor(5, 5).is_ok());
        assert!(term.flush().is_ok());
        assert!(term.show_cursor().is_ok());
        assert!(term.leave_alternate_screen().is_ok());
    }

    // 终端尺寸测试
    #[test]
    fn test_terminal_size() {
        let term = Terminal::new().unwrap();

        // 获取终端尺寸（在某些环境中可能失败）
        let result = term.size();

        if result.is_ok() {
            let (width, height) = result.unwrap();
            // 终端尺寸应该是合理的值
            assert!(width > 0, "Width should be greater than 0");
            assert!(height > 0, "Height should be greater than 0");
            assert!(width < 10000, "Width should be reasonable");
            assert!(height < 10000, "Height should be reasonable");
        } else {
            // 在非 TTY 环境中，获取尺寸可能失败
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_terminal_width() {
        let term = Terminal::new().unwrap();

        let result = term.width();

        if result.is_ok() {
            let width = result.unwrap();
            assert!(width > 0, "Width should be greater than 0");
            assert!(width < 10000, "Width should be reasonable");
        }
    }

    #[test]
    fn test_terminal_height() {
        let term = Terminal::new().unwrap();

        let result = term.height();

        if result.is_ok() {
            let height = result.unwrap();
            assert!(height > 0, "Height should be greater than 0");
            assert!(height < 10000, "Height should be reasonable");
        }
    }

    #[test]
    fn test_terminal_size_consistency() {
        let term = Terminal::new().unwrap();

        // 测试 size()、width() 和 height() 的一致性
        let size_result = term.size();
        let width_result = term.width();
        let height_result = term.height();

        // 如果 size() 成功，width() 和 height() 也应该成功
        if size_result.is_ok() {
            let (w, h) = size_result.unwrap();

            assert!(width_result.is_ok());
            assert!(height_result.is_ok());

            assert_eq!(w, width_result.unwrap());
            assert_eq!(h, height_result.unwrap());
        }
    }

    // 输出写入测试
    #[test]
    fn test_terminal_write() {
        let mut term = Terminal::new().unwrap();

        // 写入操作应该成功
        let result = term.write("Hello");
        assert!(result.is_ok());

        // 多次写入
        assert!(term.write(" ").is_ok());
        assert!(term.write("World").is_ok());

        // 刷新输出
        assert!(term.flush().is_ok());
    }

    #[test]
    fn test_terminal_write_line() {
        let mut term = Terminal::new().unwrap();

        // 写入行操作应该成功
        let result = term.write_line("Hello, World!");
        assert!(result.is_ok());

        // 多行写入
        assert!(term.write_line("Line 1").is_ok());
        assert!(term.write_line("Line 2").is_ok());
        assert!(term.write_line("Line 3").is_ok());

        // 刷新输出
        assert!(term.flush().is_ok());
    }

    #[test]
    fn test_terminal_write_at() {
        let mut term = Terminal::new().unwrap();

        // 在指定位置写入
        let result = term.write_at(5, 5, "At (5,5)");
        assert!(result.is_ok());

        // 在不同位置写入
        assert!(term.write_at(10, 10, "At (10,10)").is_ok());
        assert!(term.write_at(0, 0, "At (0,0)").is_ok());

        // 刷新输出
        assert!(term.flush().is_ok());
    }

    #[test]
    fn test_terminal_write_empty() {
        let mut term = Terminal::new().unwrap();

        // 写入空字符串应该成功
        assert!(term.write("").is_ok());
        assert!(term.write_line("").is_ok());
        assert!(term.write_at(0, 0, "").is_ok());
    }

    #[test]
    fn test_terminal_write_special_chars() {
        let mut term = Terminal::new().unwrap();

        // 写入特殊字符
        assert!(term.write("Tab:\t").is_ok());
        assert!(term.write_line("Newline in content\n").is_ok());
        assert!(term.write("Unicode: 你好世界 🚀").is_ok());

        // 刷新输出
        assert!(term.flush().is_ok());
    }

    #[test]
    fn test_terminal_write_operations_combined() {
        let mut term = Terminal::new().unwrap();

        // 测试组合写入操作
        assert!(term.enter_alternate_screen().is_ok());
        assert!(term.clear().is_ok());
        assert!(term.write_at(0, 0, "Header").is_ok());
        assert!(term.write_at(0, 2, "Content line 1").is_ok());
        assert!(term.write_at(0, 3, "Content line 2").is_ok());
        assert!(term.flush().is_ok());
        assert!(term.leave_alternate_screen().is_ok());
    }
}
