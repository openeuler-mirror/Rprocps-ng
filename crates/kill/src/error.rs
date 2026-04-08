//! kill 错误处理模块
//!
//! 本模块定义了 kill 命令使用的错误类型，使用 `thiserror` 库提供
//! 类型安全的错误处理。
//!
//! # 错误类型
//!
//! - [`KillError`]: kill 命令的统一错误类型
//! - [`Result`]: 使用 `KillError` 的 Result 类型别名
//!
//! # 设计原则
//!
//! - 错误消息格式与 util-linux kill 保持一致
//! - 使用 `thiserror` 自动实现 `std::error::Error` trait
//! - 提供 `exit_code()` 方法返回适当的退出码

use std::fmt;
use std::io;

/// Kill 错误类型
///
/// 该枚举定义了 kill 命令可能遇到的所有错误类型，错误消息格式
/// 与 util-linux kill 保持一致。
#[derive(Debug)]
pub enum KillError {
    /// 进程不存在
    NoSuchProcess {
        /// 不存在的进程 ID
        pid: i32,
    },

    /// 权限不足
    PermissionDenied {
        /// 目标进程 ID
        pid: i32,
    },

    /// 无效信号
    InvalidSignal {
        /// 无效的信号名称或编号
        signal: String,
        /// 有效信号列表
        valid_signals: String,
    },

    /// 无效信号名称或编号（简短格式）
    InvalidSignalShort {
        /// 无效的信号名称或编号
        signal: String,
    },

    /// 未知信号（用于 -l 查询）
    UnknownSignal {
        /// 未知的信号名称或编号
        signal: String,
    },

    /// 无效 PID 或找不到进程
    InvalidPid {
        /// 无效的进程名称
        name: String,
    },

    /// 参数错误
    ArgumentError {
        /// 错误的参数
        argument: String,
    },

    /// 参数超出范围
    ArgumentOutOfRange {
        /// 超出范围的参数
        argument: String,
    },

    /// 缺少参数
    NotEnoughArguments,

    /// 选项互斥
    MutuallyExclusive {
        /// 第一个选项
        option1: String,
        /// 第二个选项
        option2: String,
    },

    /// I/O 错误
    Io(io::Error),
}

impl fmt::Display for KillError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KillError::NoSuchProcess { .. } => write!(f, "No such process"),
            KillError::PermissionDenied { .. } => write!(f, "Operation not permitted"),
            KillError::InvalidSignal {
                signal,
                valid_signals,
            } => write!(f, "unknown signal {}; valid signals:\n{}", signal, valid_signals),
            KillError::InvalidSignalShort { signal } => {
                write!(f, "invalid signal name or number: {}", signal)
            }
            KillError::UnknownSignal { signal } => write!(f, "unknown signal: {}", signal),
            KillError::InvalidPid { name } => write!(f, "cannot find process \"{}\"", name),
            KillError::ArgumentError { argument } => write!(f, "argument error: '{}'", argument),
            KillError::ArgumentOutOfRange { argument } => write!(
                f,
                "argument error: '{}': Numerical result out of range",
                argument
            ),
            KillError::NotEnoughArguments => write!(f, "not enough arguments"),
            KillError::MutuallyExclusive { option1, option2 } => {
                write!(f, "{} and {} are mutually exclusive", option1, option2)
            }
            KillError::Io(e) => write!(f, "I/O error: {}", e),
        }
    }
}

impl std::error::Error for KillError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            KillError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for KillError {
    fn from(e: io::Error) -> Self {
        KillError::Io(e)
    }
}

impl KillError {
    /// 返回错误对应的退出码
    ///
    /// 退出码与 util-linux kill 保持一致：
    /// - 0: 成功
    /// - 1: 一般错误
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::NoSuchProcess { pid: 12345 };
    /// assert_eq!(err.exit_code(), 1);
    ///
    /// let err = KillError::PermissionDenied { pid: 12345 };
    /// assert_eq!(err.exit_code(), 1);
    /// ```
    #[inline]
    pub const fn exit_code(&self) -> i32 {
        1
    }

    /// 创建 NoSuchProcess 错误
    ///
    /// # 参数
    ///
    /// * `pid` - 不存在的进程 ID
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::no_such_process(12345);
    /// assert_eq!(format!("{}", err), "No such process");
    /// ```
    #[inline]
    pub const fn no_such_process(pid: i32) -> Self {
        Self::NoSuchProcess { pid }
    }

    /// 创建 PermissionDenied 错误
    ///
    /// # 参数
    ///
    /// * `pid` - 目标进程 ID
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::permission_denied(12345);
    /// assert_eq!(format!("{}", err), "Operation not permitted");
    /// ```
    #[inline]
    pub const fn permission_denied(pid: i32) -> Self {
        Self::PermissionDenied { pid }
    }

    /// 创建 InvalidSignal 错误
    ///
    /// # 参数
    ///
    /// * `signal` - 无效的信号名称或编号
    /// * `valid_signals` - 有效信号列表
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::invalid_signal("INVALID", "HUP INT QUIT ...");
    /// ```
    #[inline]
    pub fn invalid_signal(signal: impl Into<String>, valid_signals: impl Into<String>) -> Self {
        Self::InvalidSignal {
            signal: signal.into(),
            valid_signals: valid_signals.into(),
        }
    }

    /// 创建 InvalidSignalShort 错误
    ///
    /// 用于以 -X 格式指定的无效信号。
    ///
    /// # 参数
    ///
    /// * `signal` - 无效的信号名称或编号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::invalid_signal_short("x");
    /// assert_eq!(format!("{}", err), "invalid signal name or number: x");
    /// ```
    #[inline]
    pub fn invalid_signal_short(signal: impl Into<String>) -> Self {
        Self::InvalidSignalShort {
            signal: signal.into(),
        }
    }

    /// 创建 UnknownSignal 错误
    ///
    /// 用于 -l 选项查询未知信号时。
    ///
    /// # 参数
    ///
    /// * `signal` - 未知的信号名称或编号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::unknown_signal("-L");
    /// assert_eq!(format!("{}", err), "unknown signal: -L");
    /// ```
    #[inline]
    pub fn unknown_signal(signal: impl Into<String>) -> Self {
        Self::UnknownSignal {
            signal: signal.into(),
        }
    }

    /// 创建 InvalidPid 错误
    ///
    /// # 参数
    ///
    /// * `name` - 无效的进程名称
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::invalid_pid("nonexistent");
    /// assert_eq!(format!("{}", err), "cannot find process \"nonexistent\"");
    /// ```
    #[inline]
    pub fn invalid_pid(name: impl Into<String>) -> Self {
        Self::InvalidPid { name: name.into() }
    }

    /// 创建 ArgumentError 错误
    ///
    /// # 参数
    ///
    /// * `argument` - 错误的参数
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::argument_error("invalid");
    /// assert_eq!(format!("{}", err), "argument error: 'invalid'");
    /// ```
    #[inline]
    pub fn argument_error(argument: impl Into<String>) -> Self {
        Self::ArgumentError {
            argument: argument.into(),
        }
    }

    /// 创建 ArgumentOutOfRange 错误
    ///
    /// # 参数
    ///
    /// * `argument` - 超出范围的参数
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::error::KillError;
    ///
    /// let err = KillError::argument_out_of_range("99999999999");
    /// assert_eq!(
    ///     format!("{}", err),
    ///     "argument error: '99999999999': Numerical result out of range"
    /// );
    /// ```
    #[inline]
    pub fn argument_out_of_range(argument: impl Into<String>) -> Self {
        Self::ArgumentOutOfRange {
            argument: argument.into(),
        }
    }
}

/// Result 类型别名
///
/// 使用 `KillError` 作为错误类型的 Result 别名，简化函数签名。
///
/// # 示例
///
/// ```
/// use kill::error::{KillError, Result};
///
/// fn send_signal(pid: i32) -> Result<()> {
///     if pid <= 0 {
///         return Err(KillError::no_such_process(pid));
///     }
///     Ok(())
/// }
/// ```
pub type Result<T> = std::result::Result<T, KillError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_such_process_error() {
        let err = KillError::no_such_process(12345);
        assert_eq!(format!("{}", err), "No such process");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_permission_denied_error() {
        let err = KillError::permission_denied(12345);
        assert_eq!(format!("{}", err), "Operation not permitted");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_invalid_signal_error() {
        let err = KillError::invalid_signal("INVALID", "HUP INT QUIT");
        assert!(format!("{}", err).contains("unknown signal INVALID"));
        assert!(format!("{}", err).contains("HUP INT QUIT"));
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_invalid_signal_short_error() {
        let err = KillError::invalid_signal_short("x");
        assert_eq!(format!("{}", err), "invalid signal name or number: x");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_invalid_pid_error() {
        let err = KillError::invalid_pid("nonexistent");
        assert_eq!(format!("{}", err), "cannot find process \"nonexistent\"");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_argument_error() {
        let err = KillError::argument_error("invalid");
        assert_eq!(format!("{}", err), "argument error: 'invalid'");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_argument_out_of_range_error() {
        let err = KillError::argument_out_of_range("99999999999");
        assert_eq!(
            format!("{}", err),
            "argument error: '99999999999': Numerical result out of range"
        );
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_not_enough_arguments_error() {
        let err = KillError::NotEnoughArguments;
        assert_eq!(format!("{}", err), "not enough arguments");
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = KillError::from(io_err);
        assert!(format!("{}", err).contains("I/O error"));
        assert_eq!(err.exit_code(), 1);
    }

    #[test]
    fn test_result_type_alias() {
        fn test_fn() -> Result<i32> {
            Ok(42)
        }

        fn test_err_fn() -> Result<i32> {
            Err(KillError::NotEnoughArguments)
        }

        assert_eq!(test_fn().unwrap(), 42);
        assert!(test_err_fn().is_err());
    }
}
