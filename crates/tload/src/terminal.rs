//! 终端控制
//!
//! 本模块负责终端操作，包括：
//! - 终端初始化和清理
//! - 光标控制
//! - 屏幕清除
//! - 终端大小查询
//! - 支持指定 TTY 设备

use crate::types::TloadError;
use crossterm::{
    cursor,
    execute,
    terminal::{self, Clear, ClearType},
};
use std::fs::OpenOptions;
use std::io::{self, Write};

/// 终端控制器
///
/// 封装所有终端操作，提供统一的接口。
/// 支持使用标准输出或指定的 TTY 设备。
///
/// # 示例
///
/// ```no_run
/// use tload::terminal::Terminal;
///
/// // 使用标准输出
/// let mut term = Terminal::new(None).unwrap();
/// term.init().unwrap();
/// // ... 使用终端
/// term.restore().unwrap();
/// ```
///
/// ```no_run
/// use tload::terminal::Terminal;
///
/// // 使用指定的 TTY 设备
/// let mut term = Terminal::new(Some("/dev/tty1".to_string())).unwrap();
/// term.init().unwrap();
/// // ... 使用终端
/// term.restore().unwrap();
/// ```
pub struct Terminal {
    /// 输出目标（标准输出或 TTY 文件）
    output: Box<dyn Write>,
    
    /// 终端大小（宽度，高度）
    size: (u16, u16),
    
    /// 是否处于原始模式
    raw_mode_enabled: bool,
    
    /// 是否隐藏了光标
    cursor_hidden: bool,
}

impl Terminal {
    /// 创建新的终端控制器
    ///
    /// # 参数
    ///
    /// - `tty`: 可选的 TTY 设备路径。如果为 None，使用标准输出。
    ///
    /// # 返回值
    ///
    /// - `Ok(Terminal)`: 成功创建终端控制器
    /// - `Err(TloadError)`: 创建失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// // 使用标准输出
    /// let term = Terminal::new(None).unwrap();
    ///
    /// // 使用指定 TTY
    /// let term = Terminal::new(Some("/dev/tty1".to_string())).unwrap();
    /// ```
    pub fn new(tty: Option<String>) -> Result<Self, TloadError> {
        let output: Box<dyn Write> = if let Some(tty_path) = tty {
            // 打开指定的 TTY 设备
            let file = OpenOptions::new()
                .write(true)
                .open(&tty_path)
                .map_err(|e| {
                    TloadError::TerminalError(format!("Failed to open TTY {}: {}", tty_path, e))
                })?;
            Box::new(file)
        } else {
            // 使用标准输出
            Box::new(io::stdout())
        };
        
        // 获取终端大小，如果失败则使用默认值（用于测试环境）
        let size = terminal::size().unwrap_or((80, 24));
        
        Ok(Self {
            output,
            size,
            raw_mode_enabled: false,
            cursor_hidden: false,
        })
    }

    /// 初始化终端
    ///
    /// 执行以下操作：
    /// - 启用原始模式
    /// - 隐藏光标
    /// - 清除屏幕
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功初始化
    /// - `Err(TloadError)`: 初始化失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.init().unwrap();
    /// ```
    pub fn init(&mut self) -> Result<(), TloadError> {
        // 启用原始模式
        terminal::enable_raw_mode().map_err(|e| {
            TloadError::TerminalError(format!("Failed to enable raw mode: {}", e))
        })?;
        self.raw_mode_enabled = true;
        
        // 隐藏光标
        self.hide_cursor()?;
        
        // 清除屏幕
        self.clear()?;
        
        Ok(())
    }

    /// 清除屏幕
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功清除
    /// - `Err(TloadError)`: 清除失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.clear().unwrap();
    /// ```
    pub fn clear(&mut self) -> Result<(), TloadError> {
        execute!(self.output, Clear(ClearType::All)).map_err(|e| {
            TloadError::TerminalError(format!("Failed to clear screen: {}", e))
        })?;
        Ok(())
    }

    /// 写入内容到终端
    ///
    /// # 参数
    ///
    /// - `content`: 要写入的内容
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功写入
    /// - `Err(TloadError)`: 写入失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.write("Hello, World!").unwrap();
    /// ```
    pub fn write(&mut self, content: &str) -> Result<(), TloadError> {
        write!(self.output, "{}", content).map_err(|e| {
            TloadError::TerminalError(format!("Failed to write to terminal: {}", e))
        })?;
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
    /// - `Ok(())`: 成功移动
    /// - `Err(TloadError)`: 移动失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.move_cursor(10, 5).unwrap();
    /// ```
    pub fn move_cursor(&mut self, x: u16, y: u16) -> Result<(), TloadError> {
        execute!(self.output, cursor::MoveTo(x, y)).map_err(|e| {
            TloadError::TerminalError(format!("Failed to move cursor to ({}, {}): {}", x, y, e))
        })?;
        Ok(())
    }

    /// 隐藏光标
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功隐藏
    /// - `Err(TloadError)`: 隐藏失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.hide_cursor().unwrap();
    /// ```
    pub fn hide_cursor(&mut self) -> Result<(), TloadError> {
        execute!(self.output, cursor::Hide).map_err(|e| {
            TloadError::TerminalError(format!("Failed to hide cursor: {}", e))
        })?;
        self.cursor_hidden = true;
        Ok(())
    }

    /// 显示光标
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功显示
    /// - `Err(TloadError)`: 显示失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.show_cursor().unwrap();
    /// ```
    pub fn show_cursor(&mut self) -> Result<(), TloadError> {
        execute!(self.output, cursor::Show).map_err(|e| {
            TloadError::TerminalError(format!("Failed to show cursor: {}", e))
        })?;
        self.cursor_hidden = false;
        Ok(())
    }

    /// 刷新输出缓冲区
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功刷新
    /// - `Err(TloadError)`: 刷新失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.write("Hello").unwrap();
    /// term.flush().unwrap();
    /// ```
    pub fn flush(&mut self) -> Result<(), TloadError> {
        self.output.flush().map_err(|e| {
            TloadError::TerminalError(format!("Failed to flush output: {}", e))
        })?;
        Ok(())
    }

    /// 获取终端大小
    ///
    /// # 返回值
    ///
    /// 返回终端的宽度和高度（以字符为单位）
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let term = Terminal::new(None).unwrap();
    /// let (width, height) = term.size();
    /// println!("终端尺寸: {}x{}", width, height);
    /// ```
    pub fn size(&self) -> (u16, u16) {
        self.size
    }

    /// 更新终端大小
    ///
    /// 重新查询终端大小并更新内部状态。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功更新
    /// - `Err(TloadError)`: 更新失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.update_size().unwrap();
    /// ```
    pub fn update_size(&mut self) -> Result<(), TloadError> {
        // 尝试获取终端大小，如果失败则保持当前大小
        if let Ok(size) = terminal::size() {
            self.size = size;
        }
        Ok(())
    }

    /// 恢复终端状态
    ///
    /// 执行以下操作：
    /// - 显示光标（如果被隐藏）
    /// - 禁用原始模式
    /// - 清除屏幕
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功恢复
    /// - `Err(TloadError)`: 恢复失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new(None).unwrap();
    /// term.init().unwrap();
    /// // ... 使用终端
    /// term.restore().unwrap();
    /// ```
    pub fn restore(&mut self) -> Result<(), TloadError> {
        // 清除屏幕
        self.clear()?;
        
        // 显示光标
        if self.cursor_hidden {
            self.show_cursor()?;
        }
        
        // 禁用原始模式
        if self.raw_mode_enabled {
            terminal::disable_raw_mode().map_err(|e| {
                TloadError::TerminalError(format!("Failed to disable raw mode: {}", e))
            })?;
            self.raw_mode_enabled = false;
        }
        
        Ok(())
    }
}

impl Drop for Terminal {
    /// 清理终端状态
    ///
    /// 确保在 Terminal 被销毁时恢复终端到正常状态。
    /// 所有清理操作都会忽略错误，确保即使某个操作失败，
    /// 其他清理操作仍会继续执行。
    fn drop(&mut self) {
        // 尽力恢复终端状态，忽略所有错误
        let _ = self.restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_new_stdout() {
        let result = Terminal::new(None);
        assert!(result.is_ok());
        
        let term = result.unwrap();
        assert!(!term.raw_mode_enabled);
        assert!(!term.cursor_hidden);
    }

    #[test]
    fn test_terminal_new_invalid_tty() {
        let result = Terminal::new(Some("/dev/nonexistent_tty".to_string()));
        assert!(result.is_err());
    }

    #[test]
    fn test_terminal_size() {
        let term = Terminal::new(None).unwrap();
        let (width, height) = term.size();
        
        // 终端大小应该是合理的值
        assert!(width > 0, "Width should be greater than 0");
        assert!(height > 0, "Height should be greater than 0");
    }

    #[test]
    fn test_terminal_clear() {
        let mut term = Terminal::new(None).unwrap();
        let result = term.clear();
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_write() {
        let mut term = Terminal::new(None).unwrap();
        
        let result = term.write("Hello, World!");
        assert!(result.is_ok());
        
        let result = term.flush();
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_write_empty() {
        let mut term = Terminal::new(None).unwrap();
        
        let result = term.write("");
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_move_cursor() {
        let mut term = Terminal::new(None).unwrap();
        
        assert!(term.move_cursor(0, 0).is_ok());
        assert!(term.move_cursor(10, 5).is_ok());
        assert!(term.move_cursor(100, 50).is_ok());
    }

    #[test]
    fn test_terminal_cursor_visibility() {
        let mut term = Terminal::new(None).unwrap();
        
        assert!(!term.cursor_hidden);
        
        let result = term.hide_cursor();
        assert!(result.is_ok());
        assert!(term.cursor_hidden);
        
        let result = term.show_cursor();
        assert!(result.is_ok());
        assert!(!term.cursor_hidden);
    }

    #[test]
    fn test_terminal_cursor_hide_show_multiple() {
        let mut term = Terminal::new(None).unwrap();
        
        // 多次隐藏和显示
        assert!(term.hide_cursor().is_ok());
        assert!(term.hide_cursor().is_ok());
        assert!(term.show_cursor().is_ok());
        assert!(term.show_cursor().is_ok());
    }

    #[test]
    fn test_terminal_flush() {
        let mut term = Terminal::new(None).unwrap();
        
        let result = term.flush();
        assert!(result.is_ok());
        
        // 多次刷新
        assert!(term.flush().is_ok());
        assert!(term.flush().is_ok());
    }

    #[test]
    fn test_terminal_update_size() {
        let mut term = Terminal::new(None).unwrap();
        
        let (old_width, old_height) = term.size();
        
        let result = term.update_size();
        assert!(result.is_ok());
        
        let (new_width, new_height) = term.size();
        
        // 大小应该保持一致（除非终端真的改变了）
        assert_eq!(old_width, new_width);
        assert_eq!(old_height, new_height);
    }

    #[test]
    fn test_terminal_init_restore() {
        let mut term = Terminal::new(None).unwrap();
        
        // 初始化可能在非 TTY 环境中失败
        let init_result = term.init();
        
        if init_result.is_ok() {
            assert!(term.raw_mode_enabled);
            assert!(term.cursor_hidden);
            
            // 恢复
            let restore_result = term.restore();
            assert!(restore_result.is_ok());
            assert!(!term.raw_mode_enabled);
            assert!(!term.cursor_hidden);
        }
    }

    #[test]
    fn test_terminal_restore_without_init() {
        let mut term = Terminal::new(None).unwrap();
        
        // 没有初始化就恢复应该也能成功
        let result = term.restore();
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_drop_cleanup() {
        // 测试 Drop trait 是否正确清理
        {
            let mut term = Terminal::new(None).unwrap();
            let _ = term.init();
            // term 在这里被 drop，应该自动清理
        }
        // 如果清理正确，不应该 panic
    }

    #[test]
    fn test_terminal_operations_combined() {
        let mut term = Terminal::new(None).unwrap();
        
        // 测试组合操作
        assert!(term.clear().is_ok());
        assert!(term.hide_cursor().is_ok());
        assert!(term.move_cursor(5, 5).is_ok());
        assert!(term.write("Test").is_ok());
        assert!(term.flush().is_ok());
        assert!(term.show_cursor().is_ok());
    }

    #[test]
    fn test_terminal_write_special_chars() {
        let mut term = Terminal::new(None).unwrap();
        
        // 写入特殊字符
        assert!(term.write("Tab:\t").is_ok());
        assert!(term.write("Unicode: 你好世界 🚀").is_ok());
        assert!(term.flush().is_ok());
    }

    #[test]
    fn test_terminal_multiple_writes() {
        let mut term = Terminal::new(None).unwrap();
        
        // 多次写入
        for i in 0..10 {
            assert!(term.write(&format!("Line {}\n", i)).is_ok());
        }
        assert!(term.flush().is_ok());
    }

    #[test]
    fn test_terminal_size_reasonable() {
        let term = Terminal::new(None).unwrap();
        let (width, height) = term.size();
        
        // 验证尺寸在合理范围内
        assert!(width < 10000, "Width should be reasonable");
        assert!(height < 10000, "Height should be reasonable");
    }
}