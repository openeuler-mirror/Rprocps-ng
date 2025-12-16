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
