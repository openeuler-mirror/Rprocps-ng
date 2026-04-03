//! 错误类型定义

use std::fmt;
use std::io;

#[cfg(feature = "procinfo")]
use super::ItemId;

/// libproc v2 的结果类型
pub type Result<T> = std::result::Result<T, Error>;

/// libproc v2 的错误类型
#[derive(Debug)]
pub enum Error {
    /// I/O 错误
    Io(io::Error),

    /// 进程不存在
    ProcessNotFound(i32),

    /// 线程不存在
    ThreadNotFound { pid: i32, tid: i32 },

    /// 字段不可用
    #[cfg(feature = "procinfo")]
    ItemNotAvailable(ItemId),
    #[cfg(not(feature = "procinfo"))]
    ItemNotAvailable(u32),

    /// 解析错误
    ParseError { field: String, message: String },

    /// 权限不足
    PermissionDenied { path: String },

    /// 其他错误
    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "I/O error: {e}"),
            Error::ProcessNotFound(pid) => write!(f, "Process {pid} not found"),
            Error::ThreadNotFound { pid, tid } => {
                write!(f, "Thread {pid}/{tid} not found")
            }
            #[cfg(feature = "procinfo")]
            Error::ItemNotAvailable(item) => {
                write!(f, "Item {item:?} not available")
            }
            #[cfg(not(feature = "procinfo"))]
            Error::ItemNotAvailable(_) => {
                write!(f, "Item not available")
            }
            Error::ParseError { field, message } => {
                write!(f, "Parse error in field '{field}': {message}")
            }
            Error::PermissionDenied { path } => {
                write!(f, "Permission denied: {path}")
            }
            Error::Other(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::NotFound => {
                // 尝试从路径中提取 PID
                Error::Io(e)
            }
            io::ErrorKind::PermissionDenied => Error::Io(e),
            _ => Error::Io(e),
        }
    }
}
