//! libproc 错误类型与 `Result` 封装
//!
//! 错误域按源头细分，便于定位与对齐原生 procps-ng 的错误文案：
//! - I/O：通用 `Io` 与带路径的 `IoPath`
//! - 解析：通用 `Parse` 与字段级 `ParseField { field, message }`
//! - 能力：`NotImplemented`、`Unsupported`、`ProcfsUnavailable`
//! - 权限与存在性：`PermissionDenied { path }`、`NotFound { entity }`
//! - 其他：`Utf8 { message }`、`SyscallFailed { name, errno }`
//!
//! 建议在外层工具中只在必要时展示错误文案；默认不污染标准输出。
//! 兼容性优先，错误信息应对齐上游行为。
//!
#[derive(Debug)]
pub enum Error {
    /// 功能尚未实现（保持 API 形状，便于后续补齐）
    NotImplemented,
    /// 未带路径的通用 I/O 错误（不推荐对外使用）
    Io,
    /// 未细化字段的通用解析错误（不推荐对外使用）
    Parse,
    /// 带访问路径的 I/O 错误，便于定位绝对路径
    IoPath {
        source: std::io::Error,
        path: String,
    },
    /// 字段级解析错误：指出具体字段与附加信息
    ParseField {
        field: String,
        message: Option<String>,
    },
    /// 目标实体缺失（文件/进程等）
    NotFound {
        entity: String,
    },
    /// 权限不足
    PermissionDenied {
        path: String,
    },
    /// 某特性或平台不受支持
    Unsupported {
        feature: String,
    },
    /// `/proc` 不可用或未挂载
    ProcfsUnavailable,
    /// UTF-8 相关错误
    Utf8 {
        message: String,
    },
    /// 系统调用失败（含 errno）
    SyscallFailed {
        name: &'static str,
        errno: i32,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotImplemented => write!(f, "not implemented"),
            Error::Io => write!(f, "I/O error"),
            Error::Parse => write!(f, "parse error"),
            Error::IoPath { source, path } => write!(f, "I/O error on {}: {}", path, source),
            Error::ParseField { field, message } => match message {
                Some(m) => write!(f, "parse error in field {}: {}", field, m),
                None => write!(f, "parse error in field {}", field),
            },
            Error::NotFound { entity } => write!(f, "not found: {}", entity),
            Error::PermissionDenied { path } => write!(f, "permission denied: {}", path),
            Error::Unsupported { feature } => write!(f, "unsupported: {}", feature),
            Error::ProcfsUnavailable => write!(f, "procfs unavailable"),
            Error::Utf8 { message } => write!(f, "UTF-8 error: {}", message),
            Error::SyscallFailed { name, errno } => {
                write!(f, "syscall {} failed with errno {}", name, errno)
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(_err: std::io::Error) -> Self {
        Error::Io
    }
}

impl From<std::string::FromUtf8Error> for Error {
    fn from(err: std::string::FromUtf8Error) -> Self {
        Error::Utf8 {
            message: err.to_string(),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
