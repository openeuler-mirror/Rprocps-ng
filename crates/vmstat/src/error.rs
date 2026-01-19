//! vmstat 错误类型定义

use thiserror::Error;

/// vmstat 错误类型
#[derive(Debug, Error)]
pub enum VmstatError {
    /// I/O 错误
    #[error("I/O 错误: {0}")]
    Io(#[from] std::io::Error),

    /// 解析错误
    #[error("解析错误: {0}")]
    Parse(String),

    /// 无效参数
    #[error("无效参数: {0}")]
    InvalidArgument(String),

    /// 文件未找到
    #[error("文件未找到: {0}")]
    FileNotFound(String),

    /// 数据格式错误
    #[error("数据格式错误: {0}")]
    InvalidFormat(String),
}

impl VmstatError {
    /// 获取错误对应的退出码
    pub fn exit_code(&self) -> i32 {
        match self {
            VmstatError::Io(_) => 1,
            VmstatError::Parse(_) => 1,
            VmstatError::InvalidArgument(_) => 1,
            VmstatError::FileNotFound(_) => 1,
            VmstatError::InvalidFormat(_) => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn test_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "文件未找到");
        let err = VmstatError::from(io_err);
        assert!(matches!(err, VmstatError::Io(_)));
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_parse_error() {
        let err = VmstatError::Parse("无效的数字".to_string());
        assert_eq!(err.to_string(), "解析错误: 无效的数字");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_invalid_argument_error() {
        let err = VmstatError::InvalidArgument("无效的延迟值".to_string());
        assert_eq!(err.to_string(), "无效参数: 无效的延迟值");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_file_not_found_error() {
        let err = VmstatError::FileNotFound("/proc/stat".to_string());
        assert_eq!(err.to_string(), "文件未找到: /proc/stat");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_invalid_format_error() {
        let err = VmstatError::InvalidFormat("期望数字，得到字符串".to_string());
        assert_eq!(err.to_string(), "数据格式错误: 期望数字，得到字符串");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_error_debug() {
        let err = VmstatError::Parse("测试".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("Parse"));
    }

    #[test]
    fn test_all_exit_codes() {
        let errors = vec![
            VmstatError::Io(io::Error::new(io::ErrorKind::Other, "test")),
            VmstatError::Parse("test".to_string()),
            VmstatError::InvalidArgument("test".to_string()),
            VmstatError::FileNotFound("test".to_string()),
            VmstatError::InvalidFormat("test".to_string()),
        ];

        for err in errors {
            assert_eq!(err.exit_code(), 1);
        }
    }
}
