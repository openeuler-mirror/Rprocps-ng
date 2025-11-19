#[derive(Debug)]
pub enum Error {
    NotImplemented,
    Io,
    Parse,
    IoPath {
        source: std::io::Error,
        path: String,
    },
    ParseField {
        field: String,
        message: Option<String>,
    },
    NotFound {
        entity: String,
    },
    PermissionDenied {
        path: String,
    },
    Unsupported {
        feature: String,
    },
    ProcfsUnavailable,
    Utf8 {
        message: String,
    },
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
