//! 错误类型定义
//!
//! 定义 pkill 的错误类型和退出码。

use thiserror::Error;

/// pkill 错误类型
#[derive(Debug, Error)]
pub enum PkillError {
    /// 无效的正则表达式
    #[error("pkill: invalid regular expression: {0}")]
    InvalidRegex(String),

    /// 无效的信号
    #[error("pkill: invalid signal specification")]
    InvalidSignal,

    /// 无效的用户名
    #[error("pkill: invalid user name: {0}")]
    InvalidUser(String),

    /// 无效的参数
    #[error("pkill: {0}")]
    InvalidArgument(String),

    /// 权限拒绝
    #[error("pkill: ({pid}) - Operation not permitted")]
    PermissionDenied {
        /// 进程 ID
        pid: i32,
    },

    /// 进程不存在
    #[error("pkill: ({pid}) - No such process")]
    NoSuchProcess {
        /// 进程 ID
        pid: i32,
    },

    /// I/O 错误
    #[error("{0}")]
    Io(#[from] std::io::Error),

    /// pgrep 错误
    #[error("{0}")]
    Pgrep(#[from] pgrep::error::PgrepError),
}

impl PkillError {
    /// 返回退出码
    pub fn exit_code(&self) -> i32 {
        match self {
            PkillError::InvalidRegex(_)
            | PkillError::InvalidSignal
            | PkillError::InvalidUser(_)
            | PkillError::InvalidArgument(_) => exit_code::SYNTAX_ERROR,
            PkillError::PermissionDenied { .. } | PkillError::NoSuchProcess { .. } => {
                exit_code::FATAL_ERROR
            }
            PkillError::Io(_) | PkillError::Pgrep(_) => exit_code::FATAL_ERROR,
        }
    }
}

/// 退出码常量
pub mod exit_code {
    /// 成功发送信号
    pub const SUCCESS: i32 = 0;
    /// 未找到匹配进程
    pub const NO_MATCH: i32 = 1;
    /// 语法错误或无效参数
    pub const SYNTAX_ERROR: i32 = 2;
    /// 致命错误
    pub const FATAL_ERROR: i32 = 3;
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, PkillError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    // ==================== exit_code() 测试 ====================

    #[test]
    fn test_exit_code_invalid_regex() {
        let err = PkillError::InvalidRegex("invalid pattern".to_string());
        assert_eq!(err.exit_code(), exit_code::SYNTAX_ERROR);
    }

    #[test]
    fn test_exit_code_invalid_signal() {
        let err = PkillError::InvalidSignal;
        assert_eq!(err.exit_code(), exit_code::SYNTAX_ERROR);
    }

    #[test]
    fn test_exit_code_invalid_user() {
        let err = PkillError::InvalidUser("nonexistent".to_string());
        assert_eq!(err.exit_code(), exit_code::SYNTAX_ERROR);
    }

    #[test]
    fn test_exit_code_invalid_argument() {
        let err = PkillError::InvalidArgument("bad argument".to_string());
        assert_eq!(err.exit_code(), exit_code::SYNTAX_ERROR);
    }

    #[test]
    fn test_exit_code_permission_denied() {
        let err = PkillError::PermissionDenied { pid: 1234 };
        assert_eq!(err.exit_code(), exit_code::FATAL_ERROR);
    }

    #[test]
    fn test_exit_code_no_such_process() {
        let err = PkillError::NoSuchProcess { pid: 1234 };
        assert_eq!(err.exit_code(), exit_code::FATAL_ERROR);
    }

    #[test]
    fn test_exit_code_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PkillError::Io(io_err);
        assert_eq!(err.exit_code(), exit_code::FATAL_ERROR);
    }

    // ==================== Display trait 测试 (错误消息格式) ====================

    #[test]
    fn test_display_invalid_regex() {
        let err = PkillError::InvalidRegex("[invalid".to_string());
        assert_eq!(
            err.to_string(),
            "pkill: invalid regular expression: [invalid"
        );
    }

    #[test]
    fn test_display_invalid_signal() {
        let err = PkillError::InvalidSignal;
        assert_eq!(err.to_string(), "pkill: invalid signal specification");
    }

    #[test]
    fn test_display_invalid_user() {
        let err = PkillError::InvalidUser("nobody123".to_string());
        assert_eq!(err.to_string(), "pkill: invalid user name: nobody123");
    }

    #[test]
    fn test_display_invalid_argument() {
        let err = PkillError::InvalidArgument("missing pattern".to_string());
        assert_eq!(err.to_string(), "pkill: missing pattern");
    }

    #[test]
    fn test_display_permission_denied() {
        let err = PkillError::PermissionDenied { pid: 1234 };
        assert_eq!(err.to_string(), "pkill: (1234) - Operation not permitted");
    }

    #[test]
    fn test_display_no_such_process() {
        let err = PkillError::NoSuchProcess { pid: 5678 };
        assert_eq!(err.to_string(), "pkill: (5678) - No such process");
    }

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err = PkillError::Io(io_err);
        let display = err.to_string();
        assert!(display.contains("access denied"));
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let err: PkillError = io_err.into();
        assert!(matches!(err, PkillError::Io(_)));
    }

    // ==================== 退出码常量测试 ====================

    #[test]
    fn test_exit_code_constants() {
        assert_eq!(exit_code::SUCCESS, 0);
        assert_eq!(exit_code::NO_MATCH, 1);
        assert_eq!(exit_code::SYNTAX_ERROR, 2);
        assert_eq!(exit_code::FATAL_ERROR, 3);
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
            Err(PkillError::InvalidRegex("test".to_string()))
        }
        assert!(returns_err().is_err());
    }
}
