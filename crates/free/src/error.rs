//! 错误类型定义
//!
//! 定义 free 命令使用的错误类型和退出码。

use std::io;
use thiserror::Error;

/// Free 错误类型
///
/// 定义了 free 命令可能遇到的所有错误情况。
#[derive(Debug, Error)]
pub enum FreeError {
    /// I/O 错误
    ///
    /// 读取 /proc/meminfo 或其他文件时发生的错误。
    #[error("I/O 错误: {0}")]
    Io(#[from] io::Error),

    /// 解析错误
    ///
    /// 解析内存信息时发生的错误。
    #[error("解析错误: {0}")]
    Parse(String),

    /// 无效参数
    ///
    /// 命令行参数无效时的错误。
    #[error("无效参数: {0}")]
    InvalidArgument(String),

    /// libproc 错误
    ///
    /// 调用 libproc 库时发生的错误。
    #[error("libproc 错误: {0}")]
    Libproc(String),
}

impl FreeError {
    /// 获取退出码
    ///
    /// 返回与上游 procps-ng 一致的退出码。
    ///
    /// # 返回值
    ///
    /// - I/O 错误: 1
    /// - 解析错误: 1
    /// - 无效参数: 1
    /// - libproc 错误: 1
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Io(_) => 1,
            Self::Parse(_) => 1,
            Self::InvalidArgument(_) => 1,
            Self::Libproc(_) => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试 I/O 错误退出码
    #[test]
    fn test_io_error_exit_code() {
        let err = FreeError::Io(io::Error::new(io::ErrorKind::NotFound, "file not found"));
        assert_eq!(err.exit_code(), 1);
    }

    /// 测试解析错误退出码
    #[test]
    fn test_parse_error_exit_code() {
        let err = FreeError::Parse("invalid format".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    /// 测试无效参数错误退出码
    #[test]
    fn test_invalid_argument_exit_code() {
        let err = FreeError::InvalidArgument("invalid option".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    /// 测试 libproc 错误退出码
    #[test]
    fn test_libproc_error_exit_code() {
        let err = FreeError::Libproc("failed to read meminfo".to_string());
        assert_eq!(err.exit_code(), 1);
    }

    /// 测试错误消息格式
    #[test]
    fn test_error_display() {
        let io_err = FreeError::Io(io::Error::new(io::ErrorKind::NotFound, "file not found"));
        assert!(io_err.to_string().contains("I/O 错误"));

        let parse_err = FreeError::Parse("invalid format".to_string());
        assert!(parse_err.to_string().contains("解析错误"));

        let arg_err = FreeError::InvalidArgument("invalid option".to_string());
        assert!(arg_err.to_string().contains("无效参数"));

        let lib_err = FreeError::Libproc("failed".to_string());
        assert!(lib_err.to_string().contains("libproc 错误"));
    }

    /// 测试从 io::Error 转换
    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "permission denied");
        let free_err: FreeError = io_err.into();
        assert!(matches!(free_err, FreeError::Io(_)));
    }
}
