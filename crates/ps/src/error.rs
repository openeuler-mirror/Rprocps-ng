//! ps 错误处理模块
//!
//! 提供 ps 命令的统一错误类型和错误处理机制。
//!
//! # 错误类型
//!
//! [`PsError`] 枚举定义了所有可能的错误情况：
//!
//! - 参数错误（无效选项、选项冲突）
//! - 运行时错误（无效 PID、无效用户、I/O 错误）
//!
//! # 退出码
//!
//! 与上游 procps-ng ps 保持一致：
//!
//! - `0`: 成功
//! - `1`: 一般错误
//! - `2`: 参数错误
//!
//! # 示例
//!
//! ```rust
//! use ps::error::{PsError, Result};
//!
//! fn validate_pid(pid: &str) -> Result<i32> {
//!     pid.parse::<i32>()
//!         .map_err(|_| PsError::InvalidPid(pid.to_string()))
//! }
//! ```

use std::io;
use thiserror::Error;

/// ps 错误类型
///
/// 定义了 ps 命令可能遇到的所有错误情况。
/// 错误消息格式与上游 procps-ng ps 保持一致。
#[derive(Debug, Error)]
pub enum PsError {
    /// 无效的选项
    #[error("invalid option -- '{0}'")]
    InvalidOption(String),

    /// 无效的 PID
    #[error("error: process ID list syntax error")]
    InvalidPid(String),

    /// 无效的用户
    #[error("error: user name does not exist")]
    InvalidUser(String),

    /// 无效的组
    #[error("error: group name does not exist")]
    InvalidGroup(String),

    /// 无效的格式说明符
    #[error("error: unknown user-defined format specifier \"{0}\"")]
    InvalidFormat(String),

    /// 无效的排序键
    #[error("error: unknown sort specifier")]
    InvalidSortKey(String),

    /// 选项冲突
    #[error("conflicting options: {0}")]
    ConflictingOptions(String),

    /// I/O 错误
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    /// libproc 错误
    #[error("libproc error: {0}")]
    Libproc(String),
}

impl PsError {
    /// 返回与上游 procps-ng ps 一致的退出码
    ///
    /// 退出码定义：
    /// - 0: 成功
    /// - 1: 一般错误
    /// - 2: 参数错误
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::InvalidOption(_) => 2,
            Self::ConflictingOptions(_) => 2,
            Self::InvalidPid(_) => 1,
            Self::InvalidUser(_) => 1,
            Self::InvalidGroup(_) => 1,
            Self::InvalidFormat(_) => 1,
            Self::InvalidSortKey(_) => 1,
            Self::Io(_) => 1,
            Self::Libproc(_) => 1,
        }
    }
}

/// 从 libproc::Error 转换
impl From<libproc::Error> for PsError {
    fn from(err: libproc::Error) -> Self {
        PsError::Libproc(err.to_string())
    }
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, PsError>;
