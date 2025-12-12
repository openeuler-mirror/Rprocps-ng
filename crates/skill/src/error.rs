//! 错误类型定义
//!
//! 定义 skill 命令的错误类型。

use thiserror::Error;

/// skill 错误类型
#[derive(Debug, Error)]
pub enum SkillError {
    /// 无效信号
    #[error("skill: invalid signal specification")]
    InvalidSignal,

    /// 无效用户名
    #[error("skill: invalid user name: {0}")]
    InvalidUser(String),

    /// 权限拒绝
    #[error("skill: ({pid}) - Operation not permitted")]
    PermissionDenied {
        /// 进程 ID
        pid: i32,
    },

    /// 进程不存在
    #[error("skill: ({pid}) - No such process")]
    NoSuchProcess {
        /// 进程 ID
        pid: i32,
    },

    /// 无匹配进程
    #[error("skill: no matching process found")]
    NoMatchingProcess,

    /// I/O 错误
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl SkillError {
    /// 返回退出码
    pub fn exit_code(&self) -> i32 {
        match self {
            SkillError::InvalidSignal => 1,
            SkillError::InvalidUser(_) => 1,
            SkillError::PermissionDenied { .. } => 1,
            SkillError::NoSuchProcess { .. } => 1,
            SkillError::NoMatchingProcess => 1,
            SkillError::Io(_) => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exit_code_invalid_signal() {
        let err = SkillError::InvalidSignal;
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_invalid_user() {
        let err = SkillError::InvalidUser("nonexistent".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_permission_denied() {
        let err = SkillError::PermissionDenied { pid: 1234 };
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_no_such_process() {
        let err = SkillError::NoSuchProcess { pid: 9999 };
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_no_matching_process() {
        let err = SkillError::NoMatchingProcess;
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_exit_code_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err = SkillError::Io(io_err);
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_error_display_invalid_signal() {
        let err = SkillError::InvalidSignal;
        assert_eq!(err.to_string(), "skill: invalid signal specification");
    }

    #[test]
    fn test_error_display_invalid_user() {
        let err = SkillError::InvalidUser("baduser".to_string());
        assert_eq!(err.to_string(), "skill: invalid user name: baduser");
    }

    #[test]
    fn test_error_display_permission_denied() {
        let err = SkillError::PermissionDenied { pid: 1234 };
        assert_eq!(err.to_string(), "skill: (1234) - Operation not permitted");
    }

    #[test]
    fn test_error_display_no_such_process() {
        let err = SkillError::NoSuchProcess { pid: 9999 };
        assert_eq!(err.to_string(), "skill: (9999) - No such process");
    }

    #[test]
    fn test_error_display_no_matching_process() {
        let err = SkillError::NoMatchingProcess;
        assert_eq!(err.to_string(), "skill: no matching process found");
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "access denied");
        let err: SkillError = io_err.into();
        assert!(matches!(err, SkillError::Io(_)));
    }
}
