//! # 错误处理模块
//!
//! 提供统一的错误类型和错误处理机制。
//!
//! ## 示例
//!
//! ```rust
//! use uptime::error::{Error, Result};
//!
//! fn read_data() -> Result<String> {
//!     std::fs::read_to_string("/proc/uptime")
//!         .map_err(Error::from)
//! }
//! ```

use std::fmt;
use std::io;
use std::num::{ParseFloatError, ParseIntError};

/// uptime 错误类型
#[derive(Debug)]
pub enum Error {
    /// I/O 错误
    Io(io::Error),
    /// 解析错误
    ParseError(&'static str),
    /// 数据未找到
    NotFound(&'static str),
    /// 浮点数解析错误
    ParseFloat(ParseFloatError),
    /// 整数解析错误
    ParseInt(ParseIntError),
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "I/O error: {}", e),
            Error::ParseError(field) => write!(f, "failed to parse {}", field),
            Error::NotFound(field) => write!(f, "{} not found", field),
            Error::ParseFloat(e) => write!(f, "float parse error: {}", e),
            Error::ParseInt(e) => write!(f, "int parse error: {}", e),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            Error::ParseFloat(e) => Some(e),
            Error::ParseInt(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<ParseFloatError> for Error {
    fn from(e: ParseFloatError) -> Self {
        Error::ParseFloat(e)
    }
}

impl From<ParseIntError> for Error {
    fn from(e: ParseIntError) -> Self {
        Error::ParseInt(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;

    #[test]
    fn test_error_display() {
        let err = Error::ParseError("uptime");
        assert_eq!(err.to_string(), "failed to parse uptime");
    }

    #[test]
    fn test_error_not_found() {
        let err = Error::NotFound("boot time");
        assert_eq!(err.to_string(), "boot time not found");
    }

    #[test]
    fn test_error_from_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err: Error = io_err.into();
        assert!(matches!(err, Error::Io(_)));
        assert!(err.to_string().contains("I/O error"));
    }

    #[test]
    fn test_error_from_parse_float() {
        let parse_err = "not_a_number".parse::<f64>().unwrap_err();
        let err: Error = parse_err.into();
        assert!(matches!(err, Error::ParseFloat(_)));
    }

    #[test]
    fn test_error_from_parse_int() {
        let parse_err = "not_a_number".parse::<u64>().unwrap_err();
        let err: Error = parse_err.into();
        assert!(matches!(err, Error::ParseInt(_)));
    }

    #[test]
    fn test_error_source() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = Error::Io(io_err);
        assert!(err.source().is_some());

        let err = Error::ParseError("test");
        assert!(err.source().is_none());
    }

    #[test]
    fn test_result_type() {
        fn returns_result() -> Result<i32> {
            Ok(42)
        }

        fn returns_error() -> Result<i32> {
            Err(Error::NotFound("test"))
        }

        assert!(returns_result().is_ok());
        assert!(returns_error().is_err());
    }
}
