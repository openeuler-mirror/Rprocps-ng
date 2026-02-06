//! 错误处理模块
//!
//! 提供统一的错误类型和错误处理机制。
//!
//! ## 示例
//!
//! ```rust
//! use uptime::error::{UptimeError, Result};
//!
//! fn read_data() -> Result<String> {
//!     std::fs::read_to_string("/proc/uptime")
//!         .map_err(UptimeError::from)
//! }
//! ```

use thiserror::Error;

/// Uptime 错误类型
#[derive(Debug, Error)]
pub enum UptimeError {
    /// libproc 错误
    #[error("libproc 错误: {0}")]
    Libproc(#[from] libproc::Error),

    /// I/O 错误
    #[error("I/O 错误: {0}")]
    Io(#[from] std::io::Error),

    /// 时间格式化错误
    #[error("时间格式化错误: {0}")]
    #[allow(dead_code)]
    TimeFormat(String),

    /// 容器模式错误
    #[error("容器模式错误: {0}")]
    #[allow(dead_code)]
    Container(String),

    /// 解析错误
    #[error("解析错误: {0}")]
    Parse(String),

    /// 整数解析错误
    #[error("整数解析错误: {0}")]
    ParseInt(#[from] std::num::ParseIntError),

    /// 浮点数解析错误
    #[error("浮点数解析错误: {0}")]
    ParseFloat(#[from] std::num::ParseFloatError),
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, UptimeError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;

    #[test]
    fn test_error_display_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err = UptimeError::Io(io_err);
        assert!(err.to_string().contains("I/O 错误"));
    }

    #[test]
    fn test_error_display_time_format() {
        let err = UptimeError::TimeFormat("invalid timestamp".to_string());
        assert_eq!(err.to_string(), "时间格式化错误: invalid timestamp");
    }

    #[test]
    fn test_error_display_container() {
        let err = UptimeError::Container("cannot read /proc/1/stat".to_string());
        assert_eq!(err.to_string(), "容器模式错误: cannot read /proc/1/stat");
    }

    #[test]
    fn test_error_display_parse() {
        let err = UptimeError::Parse("invalid data".to_string());
        assert_eq!(err.to_string(), "解析错误: invalid data");
    }

    #[test]
    fn test_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: UptimeError = io_err.into();
        assert!(matches!(err, UptimeError::Io(_)));
        assert!(err.to_string().contains("I/O 错误"));
    }

    #[test]
    fn test_error_from_parse_int() {
        let parse_err = "not_a_number".parse::<u64>().unwrap_err();
        let err: UptimeError = parse_err.into();
        assert!(matches!(err, UptimeError::ParseInt(_)));
        assert!(err.to_string().contains("整数解析错误"));
    }

    #[test]
    fn test_error_from_parse_float() {
        let parse_err = "not_a_number".parse::<f64>().unwrap_err();
        let err: UptimeError = parse_err.into();
        assert!(matches!(err, UptimeError::ParseFloat(_)));
        assert!(err.to_string().contains("浮点数解析错误"));
    }

    #[test]
    fn test_error_source_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err = UptimeError::Io(io_err);
        assert!(err.source().is_some());
    }

    #[test]
    fn test_error_source_time_format() {
        let err = UptimeError::TimeFormat("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_container() {
        let err = UptimeError::Container("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_parse() {
        let err = UptimeError::Parse("test".to_string());
        assert!(err.source().is_none());
    }

    #[test]
    fn test_error_source_parse_int() {
        let parse_err = "not_a_number".parse::<u64>().unwrap_err();
        let err = UptimeError::ParseInt(parse_err);
        assert!(err.source().is_some());
    }

    #[test]
    fn test_error_source_parse_float() {
        let parse_err = "not_a_number".parse::<f64>().unwrap_err();
        let err = UptimeError::ParseFloat(parse_err);
        assert!(err.source().is_some());
    }

    #[test]
    fn test_result_type() {
        fn returns_result() -> Result<i32> {
            Ok(42)
        }

        fn returns_error() -> Result<i32> {
            Err(UptimeError::TimeFormat("test".to_string()))
        }

        assert!(returns_result().is_ok());
        assert!(returns_error().is_err());
    }

    #[test]
    fn test_error_debug() {
        let err = UptimeError::TimeFormat("test".to_string());
        let debug_str = format!("{err:?}");
        assert!(!debug_str.is_empty());
        assert!(debug_str.contains("TimeFormat"));
    }

    #[test]
    fn test_error_variants() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "test");
        let err1 = UptimeError::Io(io_err);
        let err2 = UptimeError::TimeFormat("test".to_string());
        let err3 = UptimeError::Container("test".to_string());
        let err4 = UptimeError::Parse("test".to_string());

        assert!(matches!(err1, UptimeError::Io(_)));
        assert!(matches!(err2, UptimeError::TimeFormat(_)));
        assert!(matches!(err3, UptimeError::Container(_)));
        assert!(matches!(err4, UptimeError::Parse(_)));
    }
}
