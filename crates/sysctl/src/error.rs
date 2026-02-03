//! 错误处理模块
//!
//! 提供 sysctl 命令的统一错误类型和错误处理机制。

use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// sysctl 错误类型
///
/// 定义了 sysctl 命令可能遇到的所有错误情况。
#[derive(Debug, Error)]
pub enum Error {
    /// 无法访问文件
    #[error("sysctl: cannot stat {0}: {1}")]
    CannotStat(PathBuf, io::Error),

    /// 权限拒绝
    #[error("sysctl: permission denied reading key '{key}'")]
    PermissionDenied { key: String },

    /// 未知的参数键（用于空参数名）
    #[error("sysctl: \"{key}\" is an unknown key")]
    UnknownKey { key: String },

    /// 参数不存在
    #[error("sysctl: cannot stat /proc/sys/{}: No such file or directory", .key.replace('.', "/"))]
    NotFound { key: String },

    /// 参数只读
    #[error("sysctl: setting key \"{key}\": Read-only file system")]
    ReadOnly { key: String },

    /// 无效的参数值
    #[error("sysctl: setting key \"{key}\": {message}")]
    InvalidValue { key: String, message: String },

    /// 操作不允许
    #[error("sysctl: setting key \"{key}\": Operation not permitted")]
    OperationNotPermitted { key: String },

    /// 多个错误
    #[error("sysctl: {count} errors occurred")]
    MultipleErrors { count: i32 },

    /// 无法打开文件
    #[error("sysctl: cannot open \"{0}\": {1}")]
    CannotOpenFile(PathBuf, io::Error),

    /// 冲突的输出选项
    #[error("sysctl: conflicting output options")]
    ConflictingOptions,

    /// 解析错误
    #[error("sysctl: {message}")]
    Parse { message: String },

    /// 无效的正则表达式模式
    #[error("sysctl: invalid pattern: {0}")]
    InvalidPattern(#[from] regex::Error),

    /// I/O 错误
    #[error("sysctl: {0}")]
    Io(#[from] io::Error),

    /// Libproc 错误
    #[error("sysctl: libproc error: {0}")]
    Libproc(#[from] libproc::Error),
}

impl Error {
    /// 返回与上游 procps-ng sysctl 一致的退出码
    pub fn exit_code(&self) -> i32 {
        match self {
            Error::PermissionDenied { .. } => 255,
            Error::UnknownKey { .. } => 255,
            Error::Parse { .. } => 1,
            Error::OperationNotPermitted { .. } => 0,
            Error::MultipleErrors { count } => *count,
            _ => 1,
        }
    }

    /// 检查是否为 NotFound 错误
    pub fn is_not_found(&self) -> bool {
        matches!(self, Error::NotFound { .. })
    }

    /// 检查是否为 PermissionDenied 错误
    pub fn is_permission_denied(&self) -> bool {
        matches!(self, Error::PermissionDenied { .. })
    }

    /// 检查是否为 Parse 错误
    pub fn is_parse_error(&self) -> bool {
        matches!(self, Error::Parse { .. })
    }
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, Error>;

// ==================== 向后兼容的类型别名 ====================

/// SysctlError 的别名，用于向后兼容
///
/// 推荐使用 Error
pub type SysctlError = Error;
