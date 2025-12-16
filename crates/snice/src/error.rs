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
            SniceError::PermissionDenied { .. } => 1,
            SniceError::NoSuchProcess { .. } => 1,
            SniceError::Io(_) => 1,
        }
    }
}
