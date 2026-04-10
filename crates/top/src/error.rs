//! # 错误处理模块
//!
//! 提供 top 命令的统一错误类型和错误处理机制。
//!
//! ## 示例
//!
//! ```rust
//! use top::error::{TopError, Result};
//!
//! fn parse_pid(s: &str) -> Result<i32> {
//!     s.parse().map_err(|_| TopError::InvalidPid(s.to_string()))
//! }
//! ```

use thiserror::Error;

/// Top 错误类型
///
/// 定义了 top 命令可能遇到的所有错误情况。
/// 错误消息格式与上游 procps-ng top 保持一致。
#[derive(Debug, Error)]
pub enum TopError {
    /// I/O 错误
    ///
    /// 包装标准库的 I/O 错误，用于文件读取、终端操作等
    #[error("I/O 错误: {0}")]
    Io(#[from] std::io::Error),

    /// 解析错误
    ///
    /// 配置文件或数据解析失败
    #[error("解析错误: {0}")]
    Parse(String),

    /// 终端错误
    ///
    /// 终端初始化、渲染或输入处理失败
    #[error("终端错误: {0}")]
    Terminal(String),

    /// 无效用户
    ///
    /// 指定的用户名不存在或无效
    #[error("top: Invalid user")]
    InvalidUser(String),

    /// 无效 PID
    ///
    /// 指定的进程 ID 无效或不存在
    #[error("无效 PID: {0}")]
    InvalidPid(String),

    /// 无效选项
    ///
    /// 命令行选项无效或参数错误
    #[error("top: {0}")]
    InvalidOption(String),

    /// libproc 错误
    ///
    /// 从 libproc 库获取进程信息时发生错误
    #[error("libproc 错误: {0}")]
    LibProc(String),
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, TopError>;

impl TopError {
    /// 返回与上游 procps-ng top 一致的退出码
    ///
    /// 退出码定义：
    /// - 0: 成功
    /// - 1: 一般错误（无效选项、无效 PID、无效用户等）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::error::TopError;
    ///
    /// let err = TopError::InvalidPid("abc".to_string());
    /// assert_eq!(err.exit_code(), 1);
    ///
    /// let err = TopError::InvalidUser("nonexistent".to_string());
    /// assert_eq!(err.exit_code(), 1);
    /// ```
    pub fn exit_code(&self) -> i32 {
        // 所有错误返回 1（与上游 top 一致）
        1
    }

    /// 检查是否为 I/O 错误
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::error::TopError;
    /// use std::io;
    ///
    /// let err = TopError::Io(io::Error::new(io::ErrorKind::NotFound, "file not found"));
    /// assert!(err.is_io_error());
    ///
    /// let err = TopError::Parse("invalid".to_string());
    /// assert!(!err.is_io_error());
    /// ```
    pub fn is_io_error(&self) -> bool {
        matches!(self, TopError::Io(_))
    }

    /// 检查是否为解析错误
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::error::TopError;
    ///
    /// let err = TopError::Parse("invalid format".to_string());
    /// assert!(err.is_parse_error());
    ///
    /// let err = TopError::InvalidPid("abc".to_string());
    /// assert!(!err.is_parse_error());
    /// ```
    pub fn is_parse_error(&self) -> bool {
        matches!(self, TopError::Parse(_))
    }

    /// 检查是否为终端错误
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::error::TopError;
    ///
    /// let err = TopError::Terminal("failed to init".to_string());
    /// assert!(err.is_terminal_error());
    ///
    /// let err = TopError::Io(std::io::Error::new(std::io::ErrorKind::Other, "test"));
    /// assert!(!err.is_terminal_error());
    /// ```
    pub fn is_terminal_error(&self) -> bool {
        matches!(self, TopError::Terminal(_))
    }

    /// 检查是否为无效用户错误
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::error::TopError;
    ///
    /// let err = TopError::InvalidUser("nonexistent".to_string());
    /// assert!(err.is_invalid_user());
    ///
    /// let err = TopError::InvalidPid("abc".to_string());
    /// assert!(!err.is_invalid_user());
    /// ```
    pub fn is_invalid_user(&self) -> bool {
        matches!(self, TopError::InvalidUser(_))
    }

    /// 检查是否为无效 PID 错误
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::error::TopError;
    ///
    /// let err = TopError::InvalidPid("abc".to_string());
    /// assert!(err.is_invalid_pid());
    ///
    /// let err = TopError::InvalidUser("test".to_string());
    /// assert!(!err.is_invalid_pid());
    /// ```
    pub fn is_invalid_pid(&self) -> bool {
        matches!(self, TopError::InvalidPid(_))
    }

    /// 检查是否为无效选项错误
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::error::TopError;
    ///
    /// let err = TopError::InvalidOption("unknown option".to_string());
    /// assert!(err.is_invalid_option());
    ///
    /// let err = TopError::Parse("test".to_string());
    /// assert!(!err.is_invalid_option());
    /// ```
    pub fn is_invalid_option(&self) -> bool {
        matches!(self, TopError::InvalidOption(_))
    }

    /// 检查是否为 libproc 错误
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::error::TopError;
    ///
    /// let err = TopError::LibProc("process not found".to_string());
    /// assert!(err.is_libproc_error());
    ///
    /// let err = TopError::Io(std::io::Error::new(std::io::ErrorKind::Other, "test"));
    /// assert!(!err.is_libproc_error());
    /// ```
    pub fn is_libproc_error(&self) -> bool {
        matches!(self, TopError::LibProc(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;
    use std::io;

    // ==================== TopError 变体测试 ====================

    #[test]
    fn test_error_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = TopError::Io(io_err);
        assert!(err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_user());
        assert!(!err.is_invalid_pid());
        assert!(!err.is_invalid_option());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_parse() {
        let err = TopError::Parse("invalid format".to_string());
        assert!(err.is_parse_error());
        assert!(!err.is_io_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_user());
        assert!(!err.is_invalid_pid());
        assert!(!err.is_invalid_option());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_terminal() {
        let err = TopError::Terminal("failed to initialize".to_string());
        assert!(err.is_terminal_error());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_invalid_user());
        assert!(!err.is_invalid_pid());
        assert!(!err.is_invalid_option());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_invalid_user() {
        let err = TopError::InvalidUser("nonexistent".to_string());
        assert!(err.is_invalid_user());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_pid());
        assert!(!err.is_invalid_option());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_invalid_pid() {
        let err = TopError::InvalidPid("abc".to_string());
        assert!(err.is_invalid_pid());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_user());
        assert!(!err.is_invalid_option());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_invalid_option() {
        let err = TopError::InvalidOption("unknown option -x".to_string());
        assert!(err.is_invalid_option());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_user());
        assert!(!err.is_invalid_pid());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_libproc() {
        let err = TopError::LibProc("process not found".to_string());
        assert!(err.is_libproc_error());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_user());
        assert!(!err.is_invalid_pid());
        assert!(!err.is_invalid_option());
    }

    // ==================== exit_code() 测试 ====================

    #[test]
    fn test_exit_code_io_error() {
        let io_err = io::Error::new(io::ErrorKind::Other, "test");
        let err = TopError::Io(io_err);
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_parse_error() {
        let err = TopError::Parse("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_terminal_error() {
        let err = TopError::Terminal("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_invalid_user() {
        let err = TopError::InvalidUser("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_invalid_pid() {
        let err = TopError::InvalidPid("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_invalid_option() {
        let err = TopError::InvalidOption("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_libproc_error() {
        let err = TopError::LibProc("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    // ==================== Display trait 测试 ====================

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = TopError::Io(io_err);
        let display = err.to_string();
        assert!(display.contains("I/O 错误"));
        assert!(display.contains("file not found"));
    }

    #[test]
    fn test_display_parse_error() {
        let err = TopError::Parse("invalid format".to_string());
        assert_eq!(err.to_string(), "解析错误: invalid format");
    }

    #[test]
    fn test_display_terminal_error() {
        let err = TopError::Terminal("failed to initialize".to_string());
        assert_eq!(err.to_string(), "终端错误: failed to initialize");
    }

    #[test]
    fn test_display_invalid_user() {
        let err = TopError::InvalidUser("nonexistent".to_string());
        assert_eq!(err.to_string(), "top: Invalid user");
    }

    #[test]
    fn test_display_invalid_pid() {
        let err = TopError::InvalidPid("abc".to_string());
        assert_eq!(err.to_string(), "无效 PID: abc");
    }

    #[test]
    fn test_display_invalid_option() {
        let err = TopError::InvalidOption("unknown option -x".to_string());
        assert_eq!(err.to_string(), "top: unknown option -x");
    }

    #[test]
    fn test_display_libproc_error() {
        let err = TopError::LibProc("process not found".to_string());
        assert_eq!(err.to_string(), "libproc 错误: process not found");
    }

    // ==================== Error trait 测试 ====================

    #[test]
    fn test_error_source_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = TopError::Io(io_err);
        // thiserror 自动实现 source() 方法
        assert!(err.source().is_some());
    }

    #[test]
    fn test_error_source_parse() {
        let err = TopError::Parse("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_terminal() {
        let err = TopError::Terminal("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_invalid_user() {
        let err = TopError::InvalidUser("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_invalid_pid() {
        let err = TopError::InvalidPid("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_invalid_option() {
        let err = TopError::InvalidOption("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_libproc() {
        let err = TopError::LibProc("test".to_string());
        assert!(err.source().is_none());
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err: TopError = io_err.into();
        assert!(matches!(err, TopError::Io(_)));
    }

    // ==================== Result 类型测试 ====================

    #[test]
    fn test_result_ok() {
        fn returns_ok() -> Result<i32> {
            Ok(42)
        }
        assert!(returns_ok().is_ok());
        assert_eq!(returns_ok().unwrap(), 42);
    }

    #[test]
    fn test_result_err() {
        fn returns_err() -> Result<i32> {
            Err(TopError::InvalidPid("test".to_string()))
        }
        assert!(returns_err().is_err());
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_debug_format() {
        let err = TopError::InvalidPid("test".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidPid"));
        assert!(debug_str.contains("test"));
    }

    #[test]
    fn test_debug_format_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let err = TopError::Io(io_err);
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Io"));
    }

    #[test]
    fn test_debug_format_parse() {
        let err = TopError::Parse("invalid".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Parse"));
        assert!(debug_str.contains("invalid"));
    }

    #[test]
    fn test_debug_format_terminal() {
        let err = TopError::Terminal("failed".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Terminal"));
        assert!(debug_str.contains("failed"));
    }

    #[test]
    fn test_debug_format_invalid_user() {
        let err = TopError::InvalidUser("nobody".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidUser"));
        assert!(debug_str.contains("nobody"));
    }

    #[test]
    fn test_debug_format_invalid_option() {
        let err = TopError::InvalidOption("-x".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidOption"));
        assert!(debug_str.contains("-x"));
    }

    #[test]
    fn test_debug_format_libproc() {
        let err = TopError::LibProc("error".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("LibProc"));
        assert!(debug_str.contains("error"));
    }
}
