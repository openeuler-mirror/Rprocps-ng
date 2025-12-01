//! 终端控制
//!
//! 本模块负责底层终端操作，包括：
//! - 终端初始化和清理
//! - 全屏模式切换
//! - 光标控制
//! - 终端大小查询

use crate::types::WatchError;
use crossterm::{
    cursor,
    execute,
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
            execute!(self.stdout, EnterAlternateScreen)
                .map_err(|e| WatchError::TerminalError(format!("Failed to enter alternate screen: {}", e)))?;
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
            execute!(self.stdout, LeaveAlternateScreen)
                .map_err(|e| WatchError::TerminalError(format!("Failed to leave alternate screen: {}", e)))?;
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
            terminal::enable_raw_mode()
                .map_err(|e| WatchError::TerminalError(format!("Failed to enable raw mode: {}", e)))?;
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
            terminal::disable_raw_mode()
                .map_err(|e| WatchError::TerminalError(format!("Failed to disable raw mode: {}", e)))?;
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
            .map_err(|e| WatchError::TerminalError(format!("Failed to clear screen: {}", e)))?;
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
        execute!(self.stdout, cursor::MoveTo(x, y))
            .map_err(|e| WatchError::TerminalError(format!("Failed to move cursor to ({}, {}): {}", x, y, e)))?;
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
            .map_err(|e| WatchError::TerminalError(format!("Failed to hide cursor: {}", e)))?;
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
            .map_err(|e| WatchError::TerminalError(format!("Failed to show cursor: {}", e)))?;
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
        self.stdout.flush()
            .map_err(|e| WatchError::TerminalError(format!("Failed to flush output: {}", e)))?;
        Ok(())
    }
}

impl Drop for Terminal {
    /// 清理终端状态
    ///
    /// 确保在 Terminal 被销毁时恢复终端到正常状态。
    fn drop(&mut self) {
        // 尽力恢复终端状态，忽略错误
        let _ = self.leave_alternate_screen();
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
}
