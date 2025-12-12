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
