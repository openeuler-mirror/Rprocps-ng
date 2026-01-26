//! 错误类型定义
//!
//! 定义 snice 命令的错误类型。

use thiserror::Error;

/// snice 错误类型
#[derive(Debug, Error)]
pub enum SniceError {
    /// 无效 nice 值
    #[error("snice: invalid nice value: {0}")]
    InvalidNice(i32),

    /// 无效用户名
    #[error("snice: invalid user name: {0}")]
    InvalidUser(String),

    /// 未指定进程选择条件
    #[error("snice: no process selection criteria")]
    NoProcessSelectionCriteria,

    /// 权限拒绝
    #[error("snice: ({pid}) - Operation not permitted")]
    PermissionDenied {
        /// 进程 ID
        pid: i32,
    },

    /// 进程不存在
    #[error("snice: ({pid}) - No such process")]
    NoSuchProcess {
        /// 进程 ID
        pid: i32,
    },

    /// I/O 错误
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl SniceError {
    /// 返回退出码
    pub fn exit_code(&self) -> i32 {
        match self {
            SniceError::InvalidNice(_) => 1,
            SniceError::InvalidUser(_) => 1,
            SniceError::NoProcessSelectionCriteria => 1,
            SniceError::PermissionDenied { .. } => 1,
            SniceError::NoSuchProcess { .. } => 1,
            SniceError::Io(_) => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 退出码测试

    #[test]
    fn test_exit_code_invalid_nice() {
        let err = SniceError::InvalidNice(100);
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_invalid_user() {
        let err = SniceError::InvalidUser("nonexistent".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_no_process_selection_criteria() {
        let err = SniceError::NoProcessSelectionCriteria;
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_permission_denied() {
        let err = SniceError::PermissionDenied { pid: 1234 };
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_no_such_process() {
        let err = SniceError::NoSuchProcess { pid: 9999 };
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err = SniceError::Io(io_err);
        assert_eq!(err.exit_code(), 1);
    }

    // 错误消息格式测试（对齐上游）

    #[test]
    fn test_error_display_invalid_nice() {
        let err = SniceError::InvalidNice(100);
        assert_eq!(err.to_string(), "snice: invalid nice value: 100");
    }

    #[test]
    fn test_error_display_invalid_nice_negative() {
        let err = SniceError::InvalidNice(-50);
        assert_eq!(err.to_string(), "snice: invalid nice value: -50");
    }

    #[test]
    fn test_error_display_invalid_user() {
        let err = SniceError::InvalidUser("baduser".to_string());
        assert_eq!(err.to_string(), "snice: invalid user name: baduser");
    }

    #[test]
    fn test_error_display_no_process_selection_criteria() {
        let err = SniceError::NoProcessSelectionCriteria;
        assert_eq!(err.to_string(), "snice: no process selection criteria");
    }

    #[test]
    fn test_error_display_permission_denied() {
        let err = SniceError::PermissionDenied { pid: 1234 };
        assert_eq!(err.to_string(), "snice: (1234) - Operation not permitted");
    }

    #[test]
    fn test_error_display_no_such_process() {
        let err = SniceError::NoSuchProcess { pid: 9999 };
        assert_eq!(err.to_string(), "snice: (9999) - No such process");
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
        let err: SniceError = io_err.into();
        assert!(matches!(err, SniceError::Io(_)));
    }

    #[test]
    fn test_error_is_debug() {
        let err = SniceError::InvalidNice(100);
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidNice"));
        assert!(debug_str.contains("100"));
    }
}
