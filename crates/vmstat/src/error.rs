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

    /// libproc 库错误
    #[error("libproc 错误: {0}")]
    Libproc(String),

    /// 设备不存在
    #[error("设备不存在: {0}")]
    DeviceNotFound(String),
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, VmstatError>;

impl VmstatError {
    /// 获取错误对应的退出码
    pub fn exit_code(&self) -> i32 {
        match self {
            VmstatError::Io(_) => 1,
            VmstatError::Parse(_) => 1,
            VmstatError::InvalidArgument(_) => 1,
            VmstatError::Libproc(_) => 1,
            VmstatError::DeviceNotFound(_) => 1,
        }
    }
}

impl From<libproc::Error> for VmstatError {
    fn from(err: libproc::Error) -> Self {
        VmstatError::Libproc(err.to_string())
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
    fn test_libproc_error() {
        let err = VmstatError::Libproc("libproc 读取失败".to_string());
        assert_eq!(err.to_string(), "libproc 错误: libproc 读取失败");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_device_not_found_error() {
        let err = VmstatError::DeviceNotFound("sda99".to_string());
        assert_eq!(err.to_string(), "设备不存在: sda99");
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
            VmstatError::Libproc("test".to_string()),
            VmstatError::DeviceNotFound("test".to_string()),
        ];

        for err in errors {
            assert_eq!(err.exit_code(), 1);
        }
    }

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "权限被拒绝");
        let vmstat_err: VmstatError = io_err.into();
        assert!(matches!(vmstat_err, VmstatError::Io(_)));
    }

    #[test]
    fn test_display_trait() {
        let err = VmstatError::Parse("解析失败".to_string());
        let display_str = format!("{}", err);
        assert_eq!(display_str, "解析错误: 解析失败");
    }
}
