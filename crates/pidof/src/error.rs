//! pidof 错误处理模块
//!
//! 提供 pidof 命令的统一错误类型和错误处理机制。
//!
//! # 错误类型
//!
//! - [`PidofError::Io`] - I/O 错误（如无法读取 /proc）
//! - [`PidofError::InvalidArgument`] - 无效的命令行参数
//! - [`PidofError::Libproc`] - libproc 库错误
//!
//! # 退出码
//!
//! | 退出码 | 含义 |
//! |--------|------|
//! | 0 | 找到至少一个匹配进程 |
//! | 1 | 未找到匹配进程或运行时错误 |
//! | 2 | 参数错误或使用错误 |
//!
//! # 示例
//!
//! ```rust
//! use pidof::error::{PidofError, Result};
//!
//! fn validate_pid(pid: &str) -> Result<i32> {
//!     pid.parse::<i32>()
//!         .map_err(|_| PidofError::InvalidArgument(format!("invalid PID: {}", pid)))
//! }
//!
//! // 使用示例
//! assert!(validate_pid("1234").is_ok());
//! assert!(validate_pid("abc").is_err());
//! ```

use std::io;
use thiserror::Error;

/// Pidof 错误类型
///
/// 定义了 pidof 命令可能遇到的所有错误情况。
/// 错误消息格式与上游 procps-ng pidof 保持一致。
///
/// # 变体
///
/// - `Io` - I/O 错误，如文件读取失败
/// - `InvalidArgument` - 无效的命令行参数
/// - `Libproc` - libproc 库返回的错误
///
/// # 示例
///
/// ```rust
/// use pidof::error::PidofError;
///
/// // 创建无效参数错误
/// let err = PidofError::InvalidArgument("invalid PID: abc".to_string());
/// assert_eq!(err.exit_code(), 2);
///
/// // 创建 I/O 错误
/// let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
/// let err = PidofError::Io(io_err);
/// assert_eq!(err.exit_code(), 1);
/// ```
#[derive(Debug, Error)]
pub enum PidofError {
    /// I/O 错误
    ///
    /// 包装标准库的 I/O 错误，用于文件读取、/proc 访问等操作失败的情况。
    #[error("I/O 错误: {0}")]
    Io(#[from] io::Error),

    /// 无效参数
    ///
    /// 命令行参数无效，如无效的 PID 格式、缺少必需参数等。
    #[error("无效参数: {0}")]
    InvalidArgument(String),

    /// libproc 错误
    ///
    /// 从 libproc 库获取进程信息时发生的错误。
    #[error("libproc 错误: {0}")]
    Libproc(String),
}

/// Result 类型别名
///
/// 使用 `PidofError` 作为错误类型的 Result 别名，简化函数签名。
///
/// # 示例
///
/// ```rust
/// use pidof::error::{PidofError, Result};
///
/// fn do_something() -> Result<()> {
///     Ok(())
/// }
/// ```
pub type Result<T> = std::result::Result<T, PidofError>;

impl PidofError {
    /// 返回与上游 procps-ng pidof 一致的退出码
    ///
    /// 退出码定义：
    /// - 1: 一般错误（I/O 错误、libproc 错误）
    /// - 2: 参数错误
    ///
    /// # 返回值
    ///
    /// 返回对应的退出码整数值。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::error::PidofError;
    ///
    /// let err = PidofError::InvalidArgument("test".to_string());
    /// assert_eq!(err.exit_code(), 2);
    ///
    /// let err = PidofError::Libproc("test".to_string());
    /// assert_eq!(err.exit_code(), 1);
    /// ```
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::InvalidArgument(_) => 2,
            Self::Io(_) => 1,
            Self::Libproc(_) => 1,
        }
    }

    /// 检查是否为 I/O 错误
    ///
    /// # 返回值
    ///
    /// 如果是 I/O 错误返回 `true`，否则返回 `false`。
    pub fn is_io_error(&self) -> bool {
        matches!(self, PidofError::Io(_))
    }

    /// 检查是否为无效参数错误
    ///
    /// # 返回值
    ///
    /// 如果是无效参数错误返回 `true`，否则返回 `false`。
    pub fn is_invalid_argument(&self) -> bool {
        matches!(self, PidofError::InvalidArgument(_))
    }

    /// 检查是否为 libproc 错误
    ///
    /// # 返回值
    ///
    /// 如果是 libproc 错误返回 `true`，否则返回 `false`。
    pub fn is_libproc_error(&self) -> bool {
        matches!(self, PidofError::Libproc(_))
    }
}

/// 从 libproc::Error 转换为 PidofError
///
/// 将 libproc 库的错误类型转换为 pidof 的错误类型。
///
/// # 示例
///
/// ```rust,ignore
/// use pidof::error::PidofError;
/// use libproc::Error as LibprocError;
///
/// let libproc_err = LibprocError::Other("test error".to_string());
/// let pidof_err: PidofError = libproc_err.into();
/// assert!(pidof_err.is_libproc_error());
/// ```
impl From<libproc::Error> for PidofError {
    fn from(err: libproc::Error) -> Self {
        PidofError::Libproc(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;

    // ==================== PidofError 变体测试 ====================

    #[test]
    fn test_error_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PidofError::Io(io_err);
        assert!(err.is_io_error());
        assert!(!err.is_invalid_argument());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_invalid_argument() {
        let err = PidofError::InvalidArgument("invalid PID".to_string());
        assert!(err.is_invalid_argument());
        assert!(!err.is_io_error());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_libproc() {
        let err = PidofError::Libproc("process not found".to_string());
        assert!(err.is_libproc_error());
        assert!(!err.is_io_error());
        assert!(!err.is_invalid_argument());
    }

    // ==================== exit_code() 测试 ====================

    #[test]
    fn test_exit_code_io_error() {
        let io_err = io::Error::new(io::ErrorKind::Other, "test");
        let err = PidofError::Io(io_err);
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_invalid_argument() {
        let err = PidofError::InvalidArgument("test".to_string());
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn test_exit_code_libproc_error() {
        let err = PidofError::Libproc("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    // ==================== Display trait 测试 ====================

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PidofError::Io(io_err);
        let display = err.to_string();
        assert!(display.contains("I/O 错误"));
        assert!(display.contains("file not found"));
    }

    #[test]
    fn test_display_invalid_argument() {
        let err = PidofError::InvalidArgument("invalid PID: abc".to_string());
        assert_eq!(err.to_string(), "无效参数: invalid PID: abc");
    }

    #[test]
    fn test_display_libproc_error() {
        let err = PidofError::Libproc("process not found".to_string());
        assert_eq!(err.to_string(), "libproc 错误: process not found");
    }

    // ==================== Error trait 测试 ====================

    #[test]
    fn test_error_source_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PidofError::Io(io_err);
        // thiserror 自动实现 source() 方法
        assert!(err.source().is_some());
    }

    #[test]
    fn test_error_source_invalid_argument() {
        let err = PidofError::InvalidArgument("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_libproc() {
        let err = PidofError::Libproc("test".to_string());
        assert!(err.source().is_none());
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err: PidofError = io_err.into();
        assert!(matches!(err, PidofError::Io(_)));
        assert!(err.is_io_error());
    }

    #[test]
    fn test_from_libproc_error() {
        let libproc_err = libproc::Error::Other("test error".to_string());
        let err: PidofError = libproc_err.into();
        assert!(matches!(err, PidofError::Libproc(_)));
        assert!(err.is_libproc_error());
        assert!(err.to_string().contains("test error"));
    }

    #[test]
    fn test_from_libproc_process_not_found() {
        let libproc_err = libproc::Error::ProcessNotFound(1234);
        let err: PidofError = libproc_err.into();
        assert!(err.is_libproc_error());
        assert!(err.to_string().contains("1234"));
    }

    #[test]
    fn test_from_libproc_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let libproc_err = libproc::Error::Io(io_err);
        let err: PidofError = libproc_err.into();
        assert!(err.is_libproc_error());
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
            Err(PidofError::InvalidArgument("test".to_string()))
        }
        assert!(returns_err().is_err());
    }

    #[test]
    fn test_result_with_question_mark_operator() {
        fn inner() -> Result<i32> {
            Err(PidofError::InvalidArgument("test".to_string()))
        }

        fn outer() -> Result<i32> {
            let _ = inner()?;
            Ok(0)
        }

        assert!(outer().is_err());
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_debug_format_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let err = PidofError::Io(io_err);
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Io"));
    }

    #[test]
    fn test_debug_format_invalid_argument() {
        let err = PidofError::InvalidArgument("test".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidArgument"));
        assert!(debug_str.contains("test"));
    }

    #[test]
    fn test_debug_format_libproc() {
        let err = PidofError::Libproc("error".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Libproc"));
        assert!(debug_str.contains("error"));
    }
}
