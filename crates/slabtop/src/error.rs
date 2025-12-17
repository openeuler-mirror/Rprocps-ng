//! slabtop 错误处理模块
//!
//! 提供 slabtop 命令的统一错误类型和错误处理机制。
//!
//! # 示例
//!
//! ```rust
//! use slabtop::error::{SlabtopError, Result};
//!
//! fn read_data() -> Result<()> {
//!     Err(SlabtopError::Io(std::io::Error::new(
//!         std::io::ErrorKind::NotFound,
//!         "file not found"
//!     )))
//! }
//! ```

use std::io;
use thiserror::Error;

/// Slabtop 错误类型
///
/// 定义了 slabtop 命令可能遇到的所有错误情况。
/// 错误消息格式与上游 procps-ng slabtop 保持一致。
#[derive(Debug, Error)]
pub enum SlabtopError {
    /// I/O 错误
    ///
    /// 包装标准库的 I/O 错误，用于文件读取、终端操作等
    #[error("I/O 错误: {0}")]
    Io(#[from] io::Error),

    /// 解析错误
    ///
    /// /proc/slabinfo 或其他数据解析失败
    #[error("解析错误: {0}")]
    Parse(String),

    /// 终端错误
    ///
    /// 终端初始化、渲染或输入处理失败
    #[error("终端错误: {0}")]
    Terminal(String),

    /// 无效参数
    ///
    /// 命令行参数无效
    #[error("无效参数: {0}")]
    InvalidArgument(String),

    /// libproc 错误
    ///
    /// 从 libproc 库获取 slab 信息时发生错误
    #[error("libproc 错误: {0}")]
    Libproc(String),
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, SlabtopError>;

impl SlabtopError {
    /// 返回与上游 procps-ng slabtop 一致的退出码
    ///
    /// 退出码定义：
    /// - 0: 成功
    /// - 1: 一般错误（I/O 错误、解析错误、无效参数等）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use slabtop::error::SlabtopError;
    ///
    /// let err = SlabtopError::InvalidArgument("invalid sort key".to_string());
    /// assert_eq!(err.exit_code(), 1);
    /// ```
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Io(_) => 1,
            Self::Parse(_) => 1,
            Self::Terminal(_) => 1,
            Self::InvalidArgument(_) => 1,
            Self::Libproc(_) => 1,
        }
    }

    /// 检查是否为 I/O 错误
    pub fn is_io_error(&self) -> bool {
        matches!(self, SlabtopError::Io(_))
    }

    /// 检查是否为解析错误
    pub fn is_parse_error(&self) -> bool {
        matches!(self, SlabtopError::Parse(_))
    }

    /// 检查是否为终端错误
    pub fn is_terminal_error(&self) -> bool {
        matches!(self, SlabtopError::Terminal(_))
    }

    /// 检查是否为无效参数错误
    pub fn is_invalid_argument(&self) -> bool {
        matches!(self, SlabtopError::InvalidArgument(_))
    }

    /// 检查是否为 libproc 错误
    pub fn is_libproc_error(&self) -> bool {
        matches!(self, SlabtopError::Libproc(_))
    }
}

/// 从 libproc::Error 转换
impl From<libproc::Error> for SlabtopError {
    fn from(err: libproc::Error) -> Self {
        SlabtopError::Libproc(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;

    // ==================== SlabtopError 变体测试 ====================

    #[test]
    fn test_error_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = SlabtopError::Io(io_err);
        assert!(err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_argument());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_parse() {
        let err = SlabtopError::Parse("invalid format".to_string());
        assert!(err.is_parse_error());
        assert!(!err.is_io_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_argument());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_terminal() {
        let err = SlabtopError::Terminal("failed to initialize".to_string());
        assert!(err.is_terminal_error());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_invalid_argument());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_invalid_argument() {
        let err = SlabtopError::InvalidArgument("invalid sort key".to_string());
        assert!(err.is_invalid_argument());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_libproc_error());
    }

    #[test]
    fn test_error_libproc() {
        let err = SlabtopError::Libproc("slabinfo read failed".to_string());
        assert!(err.is_libproc_error());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_terminal_error());
        assert!(!err.is_invalid_argument());
    }

    // ==================== exit_code() 测试 ====================

    #[test]
    fn test_exit_code_io_error() {
        let io_err = io::Error::new(io::ErrorKind::Other, "test");
        let err = SlabtopError::Io(io_err);
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_parse_error() {
        let err = SlabtopError::Parse("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_terminal_error() {
        let err = SlabtopError::Terminal("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_invalid_argument() {
        let err = SlabtopError::InvalidArgument("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_libproc_error() {
        let err = SlabtopError::Libproc("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    // ==================== Display trait 测试 ====================

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = SlabtopError::Io(io_err);
        let display = err.to_string();
        assert!(display.contains("I/O 错误"));
        assert!(display.contains("file not found"));
    }

    #[test]
    fn test_display_parse_error() {
        let err = SlabtopError::Parse("invalid format".to_string());
        assert_eq!(err.to_string(), "解析错误: invalid format");
    }

    #[test]
    fn test_display_terminal_error() {
        let err = SlabtopError::Terminal("failed to initialize".to_string());
        assert_eq!(err.to_string(), "终端错误: failed to initialize");
    }

    #[test]
    fn test_display_invalid_argument() {
        let err = SlabtopError::InvalidArgument("invalid sort key".to_string());
        assert_eq!(err.to_string(), "无效参数: invalid sort key");
    }

    #[test]
    fn test_display_libproc_error() {
        let err = SlabtopError::Libproc("slabinfo read failed".to_string());
        assert_eq!(err.to_string(), "libproc 错误: slabinfo read failed");
    }

    // ==================== Error trait 测试 ====================

    #[test]
    fn test_error_source_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = SlabtopError::Io(io_err);
        // thiserror 自动实现 source() 方法
        assert!(err.source().is_some());
    }

    #[test]
    fn test_error_source_parse() {
        let err = SlabtopError::Parse("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_terminal() {
        let err = SlabtopError::Terminal("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_invalid_argument() {
        let err = SlabtopError::InvalidArgument("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_libproc() {
        let err = SlabtopError::Libproc("test".to_string());
        assert!(err.source().is_none());
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err: SlabtopError = io_err.into();
        assert!(matches!(err, SlabtopError::Io(_)));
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
            Err(SlabtopError::InvalidArgument("test".to_string()))
        }
        assert!(returns_err().is_err());
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_debug_format() {
        let err = SlabtopError::InvalidArgument("test".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidArgument"));
        assert!(debug_str.contains("test"));
    }

    #[test]
    fn test_debug_format_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let err = SlabtopError::Io(io_err);
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Io"));
    }

    #[test]
    fn test_debug_format_parse() {
        let err = SlabtopError::Parse("invalid".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Parse"));
        assert!(debug_str.contains("invalid"));
    }

    #[test]
    fn test_debug_format_terminal() {
        let err = SlabtopError::Terminal("failed".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Terminal"));
        assert!(debug_str.contains("failed"));
    }

    #[test]
    fn test_debug_format_libproc() {
        let err = SlabtopError::Libproc("error".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Libproc"));
        assert!(debug_str.contains("error"));
    }
}
