//! # 错误处理模块
//!
//! 提供 sysctl 命令的统一错误类型和错误处理机制。
//!
//! ## 示例
//!
//! ```rust
//! use sysctl::error::{SysctlError, Result};
//!
//! fn read_param(name: &str) -> Result<String> {
//!     Err(SysctlError::NotFound {
//!         key: name.to_string(),
//!     })
//! }
//! ```

use std::fmt;
use std::io;

/// sysctl 错误类型
///
/// 定义了 sysctl 命令可能遇到的所有错误情况。
/// 错误消息格式与上游 procps-ng sysctl 保持一致。
#[derive(Debug)]
pub enum SysctlError {
    /// I/O 错误
    ///
    /// 包装标准库的 I/O 错误
    Io(io::Error),

    /// 解析错误
    ///
    /// 配置文件或参数值解析失败
    Parse {
        /// 错误消息
        message: String,
    },

    /// 权限拒绝
    ///
    /// 尝试读取或写入参数时权限不足
    PermissionDenied {
        /// 参数名
        key: String,
    },

    /// 参数不存在
    ///
    /// 指定的内核参数不存在
    NotFound {
        /// 参数名
        key: String,
    },

    /// 参数只读
    ///
    /// 尝试写入只读参数
    ReadOnly {
        /// 参数名
        key: String,
    },

    /// 无效的参数值
    ///
    /// 写入的值不符合参数要求
    InvalidValue {
        /// 参数名
        key: String,
        /// 错误消息
        message: String,
    },

    /// 操作不允许
    ///
    /// 尝试写入只读参数（即使有 root 权限也无法写入）
    /// 与 PermissionDenied 不同，这种错误返回退出码 0（与上游 sysctl 一致）
    OperationNotPermitted {
        /// 参数名
        key: String,
    },

    /// 多个错误
    ///
    /// 当处理多个参数时发生多个错误
    /// 退出码等于错误数量（与上游 sysctl 一致）
    MultipleErrors {
        /// 错误数量
        count: i32,
    },
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, SysctlError>;

impl SysctlError {
    /// 返回与上游 procps-ng sysctl 一致的退出码
    ///
    /// 退出码定义：
    /// - 0: 成功
    /// - 1: 一般错误（参数不存在、解析错误等）
    /// - 255: 权限错误
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::error::SysctlError;
    ///
    /// let err = SysctlError::NotFound { key: "test".to_string() };
    /// assert_eq!(err.exit_code(), 1);
    ///
    /// let err = SysctlError::PermissionDenied { key: "test".to_string() };
    /// assert_eq!(err.exit_code(), 255);
    /// ```
    pub fn exit_code(&self) -> i32 {
        match self {
            // 权限错误返回 255（与上游一致）
            SysctlError::PermissionDenied { .. } => 255,
            // 操作不允许返回 0（与上游一致，用于只读参数）
            SysctlError::OperationNotPermitted { .. } => 0,
            // 多个错误返回错误数量（与上游一致）
            SysctlError::MultipleErrors { count } => *count,
            // 其他错误返回 1
            SysctlError::Io(_) => 1,
            SysctlError::Parse { .. } => 1,
            SysctlError::NotFound { .. } => 1,
            SysctlError::ReadOnly { .. } => 1,
            SysctlError::InvalidValue { .. } => 1,
        }
    }

    /// 检查是否为权限错误
    pub fn is_permission_denied(&self) -> bool {
        matches!(self, SysctlError::PermissionDenied { .. })
    }

    /// 检查是否为参数不存在错误
    pub fn is_not_found(&self) -> bool {
        matches!(self, SysctlError::NotFound { .. })
    }

    /// 检查是否为解析错误
    pub fn is_parse_error(&self) -> bool {
        matches!(self, SysctlError::Parse { .. })
    }

    /// 检查是否为 I/O 错误
    pub fn is_io_error(&self) -> bool {
        matches!(self, SysctlError::Io(_))
    }
}

impl fmt::Display for SysctlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SysctlError::Io(e) => write!(f, "sysctl: {e}"),
            SysctlError::Parse { message } => write!(f, "sysctl: {message}"),
            SysctlError::PermissionDenied { key } => {
                write!(f, "sysctl: permission denied on key '{key}'")
            }
            SysctlError::NotFound { key } => {
                write!(
                    f,
                    "sysctl: cannot stat /proc/sys/{}: No such file or directory",
                    key.replace('.', "/")
                )
            }
            SysctlError::ReadOnly { key } => {
                write!(f, "sysctl: setting key \"{key}\": Read-only file system")
            }
            SysctlError::InvalidValue { key, message } => {
                write!(f, "sysctl: setting key \"{key}\": {message}")
            }
            SysctlError::OperationNotPermitted { key } => {
                write!(f, "sysctl: setting key \"{key}\": Operation not permitted")
            }
            SysctlError::MultipleErrors { count } => {
                write!(f, "sysctl: {count} errors occurred")
            }
        }
    }
}

impl std::error::Error for SysctlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SysctlError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for SysctlError {
    fn from(e: io::Error) -> Self {
        SysctlError::Io(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;

    // ==================== SysctlError 变体测试 ====================

    #[test]
    fn test_error_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = SysctlError::Io(io_err);
        assert!(err.is_io_error());
        assert!(!err.is_not_found());
        assert!(!err.is_permission_denied());
        assert!(!err.is_parse_error());
    }

    #[test]
    fn test_error_parse() {
        let err = SysctlError::Parse {
            message: "invalid format".to_string(),
        };
        assert!(err.is_parse_error());
        assert!(!err.is_io_error());
        assert!(!err.is_not_found());
        assert!(!err.is_permission_denied());
    }

    #[test]
    fn test_error_permission_denied() {
        let err = SysctlError::PermissionDenied {
            key: "kernel.hostname".to_string(),
        };
        assert!(err.is_permission_denied());
        assert!(!err.is_io_error());
        assert!(!err.is_not_found());
        assert!(!err.is_parse_error());
    }

    #[test]
    fn test_error_not_found() {
        let err = SysctlError::NotFound {
            key: "kernel.nonexistent".to_string(),
        };
        assert!(err.is_not_found());
        assert!(!err.is_io_error());
        assert!(!err.is_permission_denied());
        assert!(!err.is_parse_error());
    }

    #[test]
    fn test_error_read_only() {
        let err = SysctlError::ReadOnly {
            key: "kernel.ostype".to_string(),
        };
        assert!(!err.is_not_found());
        assert!(!err.is_io_error());
        assert!(!err.is_permission_denied());
        assert!(!err.is_parse_error());
    }

    #[test]
    fn test_error_invalid_value() {
        let err = SysctlError::InvalidValue {
            key: "net.ipv4.ip_forward".to_string(),
            message: "Invalid argument".to_string(),
        };
        assert!(!err.is_not_found());
        assert!(!err.is_io_error());
        assert!(!err.is_permission_denied());
        assert!(!err.is_parse_error());
    }

    #[test]
    fn test_error_operation_not_permitted() {
        let err = SysctlError::OperationNotPermitted {
            key: "kernel.ostype".to_string(),
        };
        assert!(!err.is_not_found());
        assert!(!err.is_io_error());
        assert!(!err.is_permission_denied());
        assert!(!err.is_parse_error());
    }

    // ==================== exit_code() 测试 ====================

    #[test]
    fn test_exit_code_io_error() {
        let io_err = io::Error::new(io::ErrorKind::Other, "test");
        let err = SysctlError::Io(io_err);
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_parse_error() {
        let err = SysctlError::Parse {
            message: "test".to_string(),
        };
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_permission_denied() {
        let err = SysctlError::PermissionDenied {
            key: "test".to_string(),
        };
        // 权限错误返回 255（与上游一致）
        assert_eq!(err.exit_code(), 255);
    }

    #[test]
    fn test_exit_code_not_found() {
        let err = SysctlError::NotFound {
            key: "test".to_string(),
        };
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_read_only() {
        let err = SysctlError::ReadOnly {
            key: "test".to_string(),
        };
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_invalid_value() {
        let err = SysctlError::InvalidValue {
            key: "test".to_string(),
            message: "test".to_string(),
        };
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_operation_not_permitted() {
        let err = SysctlError::OperationNotPermitted {
            key: "test".to_string(),
        };
        // 操作不允许返回 0（与上游一致，用于只读参数）
        assert_eq!(err.exit_code(), 0);
    }

    // ==================== Display trait 测试 ====================

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = SysctlError::Io(io_err);
        let display = err.to_string();
        assert!(display.starts_with("sysctl:"));
        assert!(display.contains("file not found"));
    }

    #[test]
    fn test_display_parse_error() {
        let err = SysctlError::Parse {
            message: "invalid format".to_string(),
        };
        assert_eq!(err.to_string(), "sysctl: invalid format");
    }

    #[test]
    fn test_display_permission_denied() {
        let err = SysctlError::PermissionDenied {
            key: "kernel.hostname".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "sysctl: permission denied on key 'kernel.hostname'"
        );
    }

    #[test]
    fn test_display_not_found() {
        let err = SysctlError::NotFound {
            key: "kernel.nonexistent".to_string(),
        };
        // 参数名中的点号应转换为斜杠
        assert_eq!(
            err.to_string(),
            "sysctl: cannot stat /proc/sys/kernel/nonexistent: No such file or directory"
        );
    }

    #[test]
    fn test_display_not_found_with_slash() {
        let err = SysctlError::NotFound {
            key: "kernel/nonexistent".to_string(),
        };
        // 已经是斜杠的保持不变
        assert_eq!(
            err.to_string(),
            "sysctl: cannot stat /proc/sys/kernel/nonexistent: No such file or directory"
        );
    }

    #[test]
    fn test_display_read_only() {
        let err = SysctlError::ReadOnly {
            key: "kernel.ostype".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "sysctl: setting key \"kernel.ostype\": Read-only file system"
        );
    }

    #[test]
    fn test_display_invalid_value() {
        let err = SysctlError::InvalidValue {
            key: "net.ipv4.ip_forward".to_string(),
            message: "Invalid argument".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "sysctl: setting key \"net.ipv4.ip_forward\": Invalid argument"
        );
    }

    #[test]
    fn test_display_operation_not_permitted() {
        let err = SysctlError::OperationNotPermitted {
            key: "kernel.ostype".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "sysctl: setting key \"kernel.ostype\": Operation not permitted"
        );
    }

    // ==================== Error trait 测试 ====================

    #[test]
    fn test_error_source_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = SysctlError::Io(io_err);
        assert!(err.source().is_some());
    }

    #[test]
    fn test_error_source_parse() {
        let err = SysctlError::Parse {
            message: "test".to_string(),
        };
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_permission_denied() {
        let err = SysctlError::PermissionDenied {
            key: "test".to_string(),
        };
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_not_found() {
        let err = SysctlError::NotFound {
            key: "test".to_string(),
        };
        assert!(err.source().is_none());
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err: SysctlError = io_err.into();
        assert!(matches!(err, SysctlError::Io(_)));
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
            Err(SysctlError::NotFound {
                key: "test".to_string(),
            })
        }
        assert!(returns_err().is_err());
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_debug_format() {
        let err = SysctlError::NotFound {
            key: "test".to_string(),
        };
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("NotFound"));
        assert!(debug_str.contains("test"));
    }
}
