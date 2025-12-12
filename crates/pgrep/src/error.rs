//! 错误类型定义
//!
//! 定义 pgrep 使用的错误类型。

use thiserror::Error;

/// pgrep 错误类型
#[derive(Debug, Error)]
pub enum PgrepError {
    /// 无效的正则表达式
    #[error("pgrep: invalid regular expression: {0}")]
    InvalidRegex(String),

    /// 无效的用户名
    #[error("pgrep: invalid user name: {0}")]
    InvalidUser(String),

    /// 无效的参数
    #[error("pgrep: {0}")]
    InvalidArgument(String),

    /// I/O 错误
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl PgrepError {
    /// 返回退出码
    ///
    /// pgrep 错误返回 2
    pub fn exit_code(&self) -> i32 {
        2
    }
}
