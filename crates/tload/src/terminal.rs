//! 终端控制
//!
//! 本模块负责终端操作，包括：
//! - 光标控制
//! - 屏幕清除
//! - 终端大小查询
//! - 支持指定 TTY 设备

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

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
/// let mut term = Terminal::new().unwrap();
/// let (width, height) = term.size().unwrap();
/// term.clear().unwrap();
/// ```
pub struct Terminal {
    /// 输出目标（标准输出或 TTY 文件）
    output: Box<dyn Write>,
}

impl Terminal {
    /// 创建新的终端控制器（使用标准输出）
    ///
    /// # 返回值
    ///
    /// - `Ok(Terminal)`: 成功创建终端控制器
    /// - `Err(io::Error)`: 创建失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let term = Terminal::new().unwrap();
    /// ```
    pub fn new() -> io::Result<Self> {
        Ok(Terminal {
            output: Box::new(io::stdout()),
        })
    }

    /// 创建使用指定 TTY 设备的终端控制器
    ///
    /// # 参数
    ///
    /// - `path`: TTY 设备路径
    ///
    /// # 返回值
    ///
    /// - `Ok(Terminal)`: 成功创建终端控制器
    /// - `Err(io::Error)`: 创建失败（如文件不存在或无法打开）
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let term = Terminal::with_tty("/dev/tty1").unwrap();
    /// ```
    pub fn with_tty<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let file = File::create(path)?;
        Ok(Terminal {
            output: Box::new(file),
        })
    }

    /// 获取终端大小
    ///
    /// # 返回值
    ///
    /// - `Ok((width, height))`: 成功获取终端尺寸（以字符为单位）
    /// - `Err(io::Error)`: 获取失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let term = Terminal::new().unwrap();
    /// let (width, height) = term.size().unwrap();
    /// println!("终端尺寸: {}x{}", width, height);
    /// ```
    pub fn size(&self) -> io::Result<(usize, usize)> {
        terminal_size::terminal_size()
            .map(|(w, h)| (w.0 as usize, h.0 as usize))
            .ok_or_else(|| io::Error::other("无法获取终端尺寸"))
    }

    /// 清除屏幕
    ///
    /// 使用 ANSI 转义序列清除整个屏幕。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功清除
    /// - `Err(io::Error)`: 清除失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.clear().unwrap();
    /// ```
    pub fn clear(&mut self) -> io::Result<()> {
        write!(self.output, "\x1B[2J")?;
        self.output.flush()
    }

    /// 移动光标到home位置（左上角）
    ///
    /// 使用 ANSI 转义序列移动光标到屏幕左上角。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功移动
    /// - `Err(io::Error)`: 移动失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.home().unwrap();
    /// ```
    pub fn home(&mut self) -> io::Result<()> {
        write!(self.output, "\x1B[H")?;
        self.output.flush()
    }

    /// 移动光标到指定位置
    ///
    /// 使用 ANSI 转义序列移动光标。
    ///
    /// # 参数
    ///
    /// - `row`: 行位置（从 1 开始）
    /// - `col`: 列位置（从 1 开始）
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功移动
    /// - `Err(io::Error)`: 移动失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.move_cursor(1, 1).unwrap();
    /// ```
    pub fn move_cursor(&mut self, row: usize, col: usize) -> io::Result<()> {
        write!(self.output, "\x1B[{};{}H", row, col)?;
        self.output.flush()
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
    /// - `Err(io::Error)`: 写入失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.write("Hello, World!").unwrap();
    /// ```
    pub fn write(&mut self, content: &str) -> io::Result<()> {
        write!(self.output, "{}", content)?;
        self.output.flush()
    }

    /// 隐藏光标
    ///
    /// 使用 ANSI 转义序列隐藏光标。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功隐藏
    /// - `Err(io::Error)`: 隐藏失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.hide_cursor().unwrap();
    /// ```
    pub fn hide_cursor(&mut self) -> io::Result<()> {
        write!(self.output, "\x1B[?25l")?;
        self.output.flush()
    }

    /// 显示光标
    ///
    /// 使用 ANSI 转义序列显示光标。
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 成功显示
    /// - `Err(io::Error)`: 显示失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::terminal::Terminal;
    ///
    /// let mut term = Terminal::new().unwrap();
    /// term.show_cursor().unwrap();
    /// ```
    pub fn show_cursor(&mut self) -> io::Result<()> {
        write!(self.output, "\x1B[?25h")?;
        self.output.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminal_new() {
        let result = Terminal::new();
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_with_tty_invalid() {
        // 尝试打开一个不可能存在的路径（在 /proc 下，这是只读的）
        let result = Terminal::with_tty("/proc/nonexistent_tty_device_12345");
        assert!(result.is_err());
    }

    #[test]
    fn test_terminal_size() {
        let term = Terminal::new().unwrap();
        let result = term.size();

        // 在某些测试环境中可能无法获取终端尺寸
        if let Ok((width, height)) = result {
            assert!(width > 0, "Width should be greater than 0");
            assert!(height > 0, "Height should be greater than 0");
        }
    }

    #[test]
    fn test_terminal_clear() {
        let mut term = Terminal::new().unwrap();
        let result = term.clear();
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_write() {
        let mut term = Terminal::new().unwrap();
        let result = term.write("Hello, World!");
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_write_empty() {
        let mut term = Terminal::new().unwrap();
        let result = term.write("");
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_move_cursor() {
        let mut term = Terminal::new().unwrap();
        assert!(term.move_cursor(1, 1).is_ok());
        assert!(term.move_cursor(10, 5).is_ok());
    }

    #[test]
    fn test_terminal_cursor_visibility() {
        let mut term = Terminal::new().unwrap();

        let result = term.hide_cursor();
        assert!(result.is_ok());

        let result = term.show_cursor();
        assert!(result.is_ok());
    }

    #[test]
    fn test_terminal_operations_combined() {
        let mut term = Terminal::new().unwrap();

        assert!(term.clear().is_ok());
        assert!(term.hide_cursor().is_ok());
        assert!(term.move_cursor(5, 5).is_ok());
        assert!(term.write("Test").is_ok());
        assert!(term.show_cursor().is_ok());
    }
}
