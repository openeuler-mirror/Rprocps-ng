//! 错误类型定义
//!
//! 定义 pgrep 使用的错误类型。

use thiserror::Error;

/// pgrep 错误类型
///
/// 定义了 pgrep 命令可能遇到的所有错误情况。
/// 错误消息格式与上游 procps-ng pgrep 保持一致。
#[derive(Debug, Error)]
pub enum PgrepError {
    /// 无效的正则表达式
    #[error("pgrep: invalid regular expression: {0}")]
    InvalidRegex(String),

    /// 无效的用户名
    #[error("pgrep: invalid user name: {0}")]
    InvalidUser(String),

    /// 无效的组名
    #[error("pgrep: invalid group name: {0}")]
    InvalidGroup(String),

    /// 无效的参数
    #[error("pgrep: {0}")]
    InvalidArgument(String),

    /// 无效的运行状态（需求 4.8）
    #[error("pgrep: invalid runstate: {0}")]
    InvalidRunstate(String),

    /// PID 文件未锁定（需求 5.2）
    #[error("pgrep: pidfile not locked")]
    PidfileNotLocked,

    /// 无效的 PID 文件（需求 5.1）
    #[error("pgrep: invalid pidfile: {0}")]
    InvalidPidfile(String),

    /// I/O 错误
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl PgrepError {
    /// 返回退出码
    ///
    /// 根据需求 5.3，pgrep 错误返回退出码 2
    ///
    /// # 退出码定义
    ///
    /// - 0: 找到匹配进程
    /// - 1: 未找到匹配进程
    /// - 2: 发生错误
    pub fn exit_code(&self) -> i32 {
        2
    }
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, PgrepError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    // ==================== exit_code() 测试 ====================

    #[test]
    fn test_exit_code_invalid_regex() {
        let err = PgrepError::InvalidRegex("invalid pattern".to_string());
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn test_exit_code_invalid_user() {
        let err = PgrepError::InvalidUser("nonexistent".to_string());
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn test_exit_code_invalid_group() {
        let err = PgrepError::InvalidGroup("nonexistent".to_string());
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn test_exit_code_invalid_argument() {
        let err = PgrepError::InvalidArgument("bad argument".to_string());
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn test_exit_code_invalid_runstate() {
        let err = PgrepError::InvalidRunstate("Q".to_string());
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn test_exit_code_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PgrepError::Io(io_err);
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn test_exit_code_pidfile_not_locked() {
        let err = PgrepError::PidfileNotLocked;
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn test_exit_code_invalid_pidfile() {
        let err = PgrepError::InvalidPidfile("bad content".to_string());
        assert_eq!(err.exit_code(), 2);
    }

    // ==================== Display trait 测试 ====================

    #[test]
    fn test_display_invalid_regex() {
        let err = PgrepError::InvalidRegex("[invalid".to_string());
        assert_eq!(
            err.to_string(),
            "pgrep: invalid regular expression: [invalid"
        );
    }

    #[test]
    fn test_display_invalid_user() {
        let err = PgrepError::InvalidUser("nobody123".to_string());
        assert_eq!(err.to_string(), "pgrep: invalid user name: nobody123");
    }

    #[test]
    fn test_display_invalid_group() {
        let err = PgrepError::InvalidGroup("nogroup123".to_string());
        assert_eq!(err.to_string(), "pgrep: invalid group name: nogroup123");
    }

    #[test]
    fn test_display_invalid_argument() {
        let err = PgrepError::InvalidArgument("missing pattern".to_string());
        assert_eq!(err.to_string(), "pgrep: missing pattern");
    }

    #[test]
    fn test_display_invalid_runstate() {
        let err = PgrepError::InvalidRunstate("Q".to_string());
        assert_eq!(err.to_string(), "pgrep: invalid runstate: Q");
    }

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err = PgrepError::Io(io_err);
        let display = err.to_string();
        assert!(display.contains("I/O error"));
        assert!(display.contains("access denied"));
    }

    #[test]
    fn test_display_pidfile_not_locked() {
        let err = PgrepError::PidfileNotLocked;
        assert_eq!(err.to_string(), "pgrep: pidfile not locked");
    }

    #[test]
    fn test_display_invalid_pidfile() {
        let err = PgrepError::InvalidPidfile("not a number".to_string());
        assert_eq!(err.to_string(), "pgrep: invalid pidfile: not a number");
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let err: PgrepError = io_err.into();
        assert!(matches!(err, PgrepError::Io(_)));
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_debug_format() {
        let err = PgrepError::InvalidRegex("test".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidRegex"));
        assert!(debug_str.contains("test"));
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
            Err(PgrepError::InvalidRegex("test".to_string()))
        }
        assert!(returns_err().is_err());
    }
}
