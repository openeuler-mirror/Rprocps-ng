//! top 错误类型定义

use thiserror::Error;

/// Top 错误类型
#[derive(Debug, Error)]
pub enum TopError {
    #[error("I/O 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("解析错误: {0}")]
    Parse(String),

    #[error("终端错误: {0}")]
    Terminal(String),

    #[error("无效用户: {0}")]
    InvalidUser(String),

    #[error("无效 PID: {0}")]
    InvalidPid(String),

    #[error("无效选项: {0}")]
    InvalidOption(String),

    #[error("libproc 错误: {0}")]
    LibProc(String),
}

impl TopError {
    /// 获取退出码
    pub fn exit_code(&self) -> i32 {
        1 // 所有错误返回 1
    }
}
