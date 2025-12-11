//! 错误处理模块
//!
//! 定义 w 命令的错误类型。

use thiserror::Error;

/// W 命令错误类型
#[derive(Debug, Error)]
pub enum WError {
    /// I/O 错误
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// 解析错误
    #[error("Parse error: {0}")]
    Parse(String),

    /// utmp 错误
    #[error("utmp error: {0}")]
    Utmp(String),
}

impl WError {
    /// 返回与上游一致的退出码
    pub fn exit_code(&self) -> i32 {
        match self {
            WError::Io(_) => 1,
            WError::Parse(_) => 1,
            WError::Utmp(_) => 1,
        }
    }
}
