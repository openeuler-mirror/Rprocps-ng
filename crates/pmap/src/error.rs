//! pmap 错误处理模块
//!
//! 提供 pmap 命令的统一错误类型和错误处理机制。
//!
//! # 示例
//!
//! ```rust
//! use pmap::error::{PmapError, Result};
//!
//! fn read_process_maps(pid: i32) -> Result<()> {
//!     if pid <= 0 {
//!         return Err(PmapError::InvalidArgument(
//!             format!("invalid pid: {}", pid)
//!         ));
//!     }
//!     Ok(())
//! }
//! ```

use std::io;
use thiserror::Error;

/// Pmap 错误类型
///
/// 定义了 pmap 命令可能遇到的所有错误情况。
/// 错误消息格式与上游 procps-ng pmap 保持一致。
#[derive(Debug, Error)]
pub enum PmapError {
    /// 无效参数
    ///
    /// 命令行参数无效时的错误
    #[error("无效参数: {0}")]
    InvalidArgument(String),

    /// I/O 错误
    ///
    /// 包装标准库的 I/O 错误，用于文件读取等操作
    #[error("I/O 错误: {0}")]
    Io(#[from] io::Error),

    /// 解析错误
    ///
    /// 解析地址范围、RC 文件或其他数据时发生的错误
    #[error("解析错误: {0}")]
    Parse(String),

    /// 进程不存在
    ///
    /// 指定的进程 ID 不存在
    #[error("进程不存在: {0}")]
    ProcessNotFound(i32),

    /// 权限不足
    ///
    /// 无权访问指定进程的内存映射信息
    #[error("权限不足: {0}")]
    PermissionDenied(String),
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, PmapError>;

impl PmapError {
    /// 返回与上游 procps-ng pmap 一致的退出码
    ///
    /// 退出码定义：
    /// - 1: 一般错误（无效参数、I/O 错误、解析错误、权限不足）
    /// - 42: 进程不存在
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pmap::error::PmapError;
    ///
    /// let err = PmapError::InvalidArgument("invalid pid".to_string());
    /// assert_eq!(err.exit_code(), 1);
    ///
    /// let err = PmapError::ProcessNotFound(12345);
    /// assert_eq!(err.exit_code(), 42);
    /// ```
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::InvalidArgument(_) => 1,
            Self::Io(_) => 1,
            Self::Parse(_) => 1,
            Self::ProcessNotFound(_) => 42,
            Self::PermissionDenied(_) => 1,
        }
    }

    /// 检查是否为无效参数错误
    pub fn is_invalid_argument(&self) -> bool {
        matches!(self, PmapError::InvalidArgument(_))
    }

    /// 检查是否为 I/O 错误
    pub fn is_io_error(&self) -> bool {
        matches!(self, PmapError::Io(_))
    }

    /// 检查是否为解析错误
    pub fn is_parse_error(&self) -> bool {
        matches!(self, PmapError::Parse(_))
    }

    /// 检查是否为进程不存在错误
    pub fn is_process_not_found(&self) -> bool {
        matches!(self, PmapError::ProcessNotFound(_))
    }

    /// 检查是否为权限不足错误
    pub fn is_permission_denied(&self) -> bool {
        matches!(self, PmapError::PermissionDenied(_))
    }
}

/// 从 libproc::Error 转换
impl From<libproc::Error> for PmapError {
    fn from(err: libproc::Error) -> Self {
        // 根据 libproc 错误类型转换为对应的 PmapError
        let msg = err.to_string();
        if msg.contains("No such process") || msg.contains("不存在") {
            // 尝试从错误消息中提取 PID
            PmapError::ProcessNotFound(0)
        } else if msg.contains("Permission denied") || msg.contains("权限") {
            PmapError::PermissionDenied(msg)
        } else {
            PmapError::Io(io::Error::other(msg))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;

    // ==================== PmapError 变体测试 ====================

    #[test]
    fn test_error_invalid_argument() {
        let err = PmapError::InvalidArgument("invalid pid".to_string());
        assert!(err.is_invalid_argument());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_process_not_found());
        assert!(!err.is_permission_denied());
    }

    #[test]
    fn test_error_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PmapError::Io(io_err);
        assert!(err.is_io_error());
        assert!(!err.is_invalid_argument());
        assert!(!err.is_parse_error());
        assert!(!err.is_process_not_found());
        assert!(!err.is_permission_denied());
    }

    #[test]
    fn test_error_parse() {
        let err = PmapError::Parse("invalid format".to_string());
        assert!(err.is_parse_error());
        assert!(!err.is_invalid_argument());
        assert!(!err.is_io_error());
        assert!(!err.is_process_not_found());
        assert!(!err.is_permission_denied());
    }

    #[test]
    fn test_error_process_not_found() {
        let err = PmapError::ProcessNotFound(12345);
        assert!(err.is_process_not_found());
        assert!(!err.is_invalid_argument());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_permission_denied());
    }

    #[test]
    fn test_error_permission_denied() {
        let err = PmapError::PermissionDenied("cannot access /proc/1/maps".to_string());
        assert!(err.is_permission_denied());
        assert!(!err.is_invalid_argument());
        assert!(!err.is_io_error());
        assert!(!err.is_parse_error());
        assert!(!err.is_process_not_found());
    }

    // ==================== exit_code() 测试 ====================

    #[test]
    fn test_exit_code_invalid_argument() {
        let err = PmapError::InvalidArgument("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_io_error() {
        let io_err = io::Error::new(io::ErrorKind::Other, "test");
        let err = PmapError::Io(io_err);
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_parse_error() {
        let err = PmapError::Parse("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_process_not_found() {
        let err = PmapError::ProcessNotFound(12345);
        assert_eq!(err.exit_code(), 42);
    }

    #[test]
    fn test_exit_code_permission_denied() {
        let err = PmapError::PermissionDenied("test".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    // ==================== Display trait 测试 ====================

    #[test]
    fn test_display_invalid_argument() {
        let err = PmapError::InvalidArgument("invalid pid".to_string());
        assert_eq!(err.to_string(), "无效参数: invalid pid");
    }

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PmapError::Io(io_err);
        let display = err.to_string();
        assert!(display.contains("I/O 错误"));
        assert!(display.contains("file not found"));
    }

    #[test]
    fn test_display_parse_error() {
        let err = PmapError::Parse("invalid format".to_string());
        assert_eq!(err.to_string(), "解析错误: invalid format");
    }

    #[test]
    fn test_display_process_not_found() {
        let err = PmapError::ProcessNotFound(12345);
        assert_eq!(err.to_string(), "进程不存在: 12345");
    }

    #[test]
    fn test_display_permission_denied() {
        let err = PmapError::PermissionDenied("cannot access".to_string());
        assert_eq!(err.to_string(), "权限不足: cannot access");
    }

    // ==================== Error trait 测试 ====================

    #[test]
    fn test_error_source_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PmapError::Io(io_err);
        // thiserror 自动实现 source() 方法
        assert!(err.source().is_some());
    }

    #[test]
    fn test_error_source_invalid_argument() {
        let err = PmapError::InvalidArgument("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_parse() {
        let err = PmapError::Parse("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_process_not_found() {
        let err = PmapError::ProcessNotFound(12345);
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_permission_denied() {
        let err = PmapError::PermissionDenied("test".to_string());
        assert!(err.source().is_none());
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err: PmapError = io_err.into();
        assert!(matches!(err, PmapError::Io(_)));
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
            Err(PmapError::InvalidArgument("test".to_string()))
        }
        assert!(returns_err().is_err());
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_debug_format() {
        let err = PmapError::InvalidArgument("test".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidArgument"));
        assert!(debug_str.contains("test"));
    }

    #[test]
    fn test_debug_format_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let err = PmapError::Io(io_err);
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Io"));
    }

    #[test]
    fn test_debug_format_parse() {
        let err = PmapError::Parse("invalid".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Parse"));
        assert!(debug_str.contains("invalid"));
    }

    #[test]
    fn test_debug_format_process_not_found() {
        let err = PmapError::ProcessNotFound(12345);
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("ProcessNotFound"));
        assert!(debug_str.contains("12345"));
    }

    #[test]
    fn test_debug_format_permission_denied() {
        let err = PmapError::PermissionDenied("denied".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("PermissionDenied"));
        assert!(debug_str.contains("denied"));
    }
}
