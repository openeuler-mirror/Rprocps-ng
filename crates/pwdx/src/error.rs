//! 错误类型定义

use thiserror::Error;

/// pwdx 错误类型
#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum PwdxError {
    /// 未提供 PID
    #[error("pwdx: no process id specified")]
    NoPidsProvided,

    /// libproc 错误
    #[error("libproc error: {0}")]
    Libproc(String),
}

/// Result 类型别名
#[allow(dead_code)]
pub type Result<T> = std::result::Result<T, PwdxError>;

impl PwdxError {
    /// 获取退出码
    #[allow(dead_code)]
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::NoPidsProvided => 1,
            Self::Libproc(_) => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_pids_provided_display() {
        let error = PwdxError::NoPidsProvided;
        assert_eq!(error.to_string(), "pwdx: no process id specified");
    }

    #[test]
    fn test_libproc_error_display() {
        let error = PwdxError::Libproc("test error".to_string());
        assert_eq!(error.to_string(), "libproc error: test error");
    }

    #[test]
    fn test_no_pids_provided_exit_code() {
        let error = PwdxError::NoPidsProvided;
        assert_eq!(error.exit_code(), 1);
    }

    #[test]
    fn test_libproc_error_exit_code() {
        let error = PwdxError::Libproc("test error".to_string());
        assert_eq!(error.exit_code(), 1);
    }

    #[test]
    fn test_error_is_debug() {
        let error = PwdxError::NoPidsProvided;
        let debug_str = format!("{:?}", error);
        assert!(debug_str.contains("NoPidsProvided"));
    }
}
