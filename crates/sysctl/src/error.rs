//! 错误处理模块
//!
//! 提供 sysctl 命令的统一错误类型和错误处理机制。

use std::fmt;
use std::io;
use std::path::PathBuf;

/// sysctl 错误类型
///
/// 定义了 sysctl 命令可能遇到的所有错误情况。
#[derive(Debug)]
pub enum Error {
    /// 无法访问文件
    CannotStat(PathBuf, io::Error),

    /// 权限拒绝
    PermissionDenied { key: String },

    /// 未知的参数键（用于空参数名）
    UnknownKey { key: String },

    /// 参数不存在
    NotFound { key: String },

    /// 参数只读
    ReadOnly { key: String },

    /// 无效的参数值
    InvalidValue { key: String, message: String },

    /// 操作不允许
    OperationNotPermitted { key: String },

    /// 多个错误
    MultipleErrors { count: i32 },

    /// 无法打开文件
    CannotOpenFile(PathBuf, io::Error),

    /// 冲突的输出选项
    ConflictingOptions,

    /// 解析错误
    Parse { message: String },

    /// 解析错误（已输出帮助信息）
    ParseWithHelp,

    /// 无效的正则表达式模式
    InvalidPattern(regex::Error),

    /// I/O 错误
    Io(io::Error),

    /// Libproc 错误
    Libproc(libproc::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::CannotStat(path, err) => {
                // 格式化 IO 错误，去掉 "(os error N)" 部分
                let err_msg = format_io_error_kind(err);
                write!(f, "sysctl: cannot stat {}: {}", path.display(), err_msg)
            }
            Error::PermissionDenied { key } => {
                write!(f, "sysctl: permission denied reading key '{}'", key)
            }
            Error::UnknownKey { key } => {
                write!(f, "sysctl: \"{}\" is an unknown key", key)
            }
            Error::NotFound { key } => {
                write!(
                    f,
                    "sysctl: cannot stat /proc/sys/{}: No such file or directory",
                    key.replace('.', "/")
                )
            }
            Error::ReadOnly { key } => {
                write!(f, "sysctl: setting key \"{}\": Read-only file system", key)
            }
            Error::InvalidValue { key, message } => {
                write!(f, "sysctl: setting key \"{}\": {}", key, message)
            }
            Error::OperationNotPermitted { key } => {
                write!(
                    f,
                    "sysctl: setting key \"{}\": Operation not permitted",
                    key
                )
            }
            Error::MultipleErrors { count } => {
                write!(f, "sysctl: {} errors occurred", count)
            }
            Error::CannotOpenFile(path, err) => {
                let err_msg = format_io_error_kind(err);
                write!(f, "sysctl: cannot open \"{}\": {}", path.display(), err_msg)
            }
            Error::ConflictingOptions => {
                write!(f, "sysctl: conflicting output options")
            }
            Error::Parse { message } => {
                write!(f, "sysctl: {}", message)
            }
            Error::ParseWithHelp => {
                // 帮助信息已经输出，不需要额外的错误消息
                Ok(())
            }
            Error::InvalidPattern(err) => {
                write!(f, "sysctl: invalid pattern: {}", err)
            }
            Error::Io(err) => {
                write!(f, "sysctl: {}", err)
            }
            Error::Libproc(err) => {
                write!(f, "sysctl: libproc error: {}", err)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::CannotStat(_, err) | Error::CannotOpenFile(_, err) | Error::Io(err) => {
                Some(err)
            }
            Error::InvalidPattern(err) => Some(err),
            Error::Libproc(err) => Some(err),
            _ => None,
        }
    }
}

impl From<regex::Error> for Error {
    fn from(err: regex::Error) -> Self {
        Error::InvalidPattern(err)
    }
}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        Error::Io(err)
    }
}

impl From<libproc::Error> for Error {
    fn from(err: libproc::Error) -> Self {
        Error::Libproc(err)
    }
}

/// 格式化 IO 错误类型，去掉 "(os error N)" 部分
fn format_io_error_kind(err: &io::Error) -> String {
    match err.kind() {
        io::ErrorKind::NotFound => "No such file or directory".to_string(),
        io::ErrorKind::PermissionDenied => "Permission denied".to_string(),
        io::ErrorKind::AlreadyExists => "File exists".to_string(),
        io::ErrorKind::InvalidInput => "Invalid argument".to_string(),
        io::ErrorKind::InvalidData => "Invalid data".to_string(),
        io::ErrorKind::NotADirectory => "Not a directory".to_string(),
        _ => {
            // 对于其他错误，尝试从错误消息中提取描述
            let msg = err.to_string();
            // 如果消息包含 "(os error N)"，去掉它
            if let Some(pos) = msg.find(" (os error ") {
                msg[..pos].to_string()
            } else {
                msg
            }
        }
    }
}

impl Error {
    /// 返回与上游 procps-ng sysctl 一致的退出码
    pub fn exit_code(&self) -> i32 {
        match self {
            Error::PermissionDenied { .. } => 255,
            Error::UnknownKey { .. } => 255,
            Error::Parse { .. } => 1,
            Error::ParseWithHelp => 0, // 解析错误但已输出帮助信息，退出码为 0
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
