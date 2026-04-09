//! 错误类型定义
//!
//! 定义 pkill 命令的错误类型和退出码。
//!
//! # 退出码规范
//!
//! 与 procps-ng pkill 保持一致：
//! - `0`: 成功发送信号到至少一个进程
//! - `1`: 未找到匹配进程
//! - `2`: 语法错误（无效参数、无效正则表达式、无效信号等）
//! - `3`: 致命错误（I/O 错误等）
//!
//! # 错误消息格式
//!
//! 错误消息格式与原生 pkill 保持一致：
//!
//! ```text
//! pkill: invalid regular expression: [invalid
//! pkill: invalid signal specification
//! pkill: invalid user name: nonexistent
//! pkill: (1234) - Operation not permitted
//! pkill: (1234) - No such process
//! ```
//!
//! # 示例
//!
//! ```rust
//! use pkill::error::{PkillError, exit_code, Result};
//!
//! // 创建错误
//! let err = PkillError::InvalidRegex("[invalid".to_string());
//! assert_eq!(err.exit_code(), exit_code::SYNTAX_ERROR);
//!
//! // 错误消息格式
//! assert_eq!(err.to_string(), "pkill: invalid regular expression: [invalid");
//! ```

use thiserror::Error;

/// pkill 错误类型
///
/// 定义 pkill 命令可能遇到的所有错误类型。
/// 每种错误类型都有对应的退出码和错误消息格式，
/// 与 procps-ng pkill 保持一致。
///
/// # 错误分类
///
/// - **语法错误**（退出码 2）：无效的正则表达式、信号、用户名、参数
/// - **运行时错误**（退出码 3）：权限拒绝、进程不存在、I/O 错误
///
/// # 示例
///
/// ```rust
/// use pkill::error::{PkillError, exit_code};
///
/// // 无效正则表达式
/// let err = PkillError::InvalidRegex("[invalid".to_string());
/// assert_eq!(err.exit_code(), exit_code::SYNTAX_ERROR);
///
/// // 权限拒绝
/// let err = PkillError::PermissionDenied { pid: 1234 };
/// assert_eq!(err.exit_code(), exit_code::FATAL_ERROR);
/// ```
#[derive(Debug, Error)]
pub enum PkillError {
    /// 无效的正则表达式
    ///
    /// 当用户提供的模式不是有效的正则表达式时返回此错误。
    /// 与 procps-ng 保持一致，错误消息格式为：
    /// `pkill: invalid regular expression: <pattern>`
    ///
    /// # 退出码
    ///
    /// 返回退出码 2（语法错误）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::PkillError;
    ///
    /// let err = PkillError::InvalidRegex("[invalid".to_string());
    /// assert_eq!(err.to_string(), "pkill: invalid regular expression: [invalid");
    /// ```
    #[error("pkill: invalid regular expression: {0}")]
    InvalidRegex(String),

    /// 无效的信号规范
    ///
    /// 当用户提供的信号名称或编号无效时返回此错误。
    /// 与 procps-ng 保持一致，错误消息格式为：
    /// `Unknown signal "<signal>".`
    ///
    /// # 退出码
    ///
    /// 返回退出码 2（语法错误）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::PkillError;
    ///
    /// let err = PkillError::InvalidSignal("INVALID".to_string());
    /// assert_eq!(err.to_string(), "Unknown signal \"INVALID\".");
    /// ```
    #[error("Unknown signal \"{0}\".")]
    InvalidSignal(String),

    /// 无效的用户名
    ///
    /// 当用户提供的用户名不存在时返回此错误。
    /// 与 procps-ng 保持一致，错误消息格式为：
    /// `pkill: invalid user name: <username>`
    ///
    /// # 退出码
    ///
    /// 返回退出码 2（语法错误）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::PkillError;
    ///
    /// let err = PkillError::InvalidUser("nonexistent".to_string());
    /// assert_eq!(err.to_string(), "pkill: invalid user name: nonexistent");
    /// ```
    #[error("pkill: invalid user name: {0}")]
    InvalidUser(String),

    /// 无效的组名
    ///
    /// 当用户提供的组名不存在时返回此错误。
    /// 与 procps-ng 保持一致，错误消息格式为：
    /// `pkill: invalid group name: <groupname>`
    ///
    /// # 退出码
    ///
    /// 返回退出码 2（语法错误）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::PkillError;
    ///
    /// let err = PkillError::InvalidGroup("nonexistent".to_string());
    /// assert_eq!(err.to_string(), "pkill: invalid group name: nonexistent");
    /// ```
    #[error("pkill: invalid group name: {0}")]
    InvalidGroup(String),

    #[error("pkill: unrecognized option '{0}'")]
    UnrecognizedOption(String),

    #[error("pkill: invalid option -- '{0}'")]
    InvalidOption(String),

    #[error("pkill: option requires an argument -- '{0}'")]
    OptionRequiresArgument(String),

    /// 无效的参数
    ///
    /// 当用户提供的参数无效时返回此错误。
    /// 这是一个通用错误类型，用于处理其他特定错误类型未覆盖的情况。
    /// 错误消息格式为：`pkill: <message>`
    ///
    /// # 退出码
    ///
    /// 返回退出码 2（语法错误）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::PkillError;
    ///
    /// let err = PkillError::InvalidArgument("missing pattern".to_string());
    /// assert_eq!(err.to_string(), "pkill: missing pattern");
    /// ```
    #[error("pkill: {0}")]
    InvalidArgument(String),

    /// 权限拒绝
    ///
    /// 当尝试向进程发送信号但权限被拒绝时返回此错误。
    /// 这通常发生在尝试向其他用户的进程发送信号时。
    /// 与 procps-ng 保持一致，错误消息格式为：
    /// `pkill: (<pid>) - Operation not permitted`
    ///
    /// # 退出码
    ///
    /// 返回退出码 3（致命错误）
    ///
    /// # 注意
    ///
    /// 此错误不会导致程序立即退出。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::PkillError;
    ///
    /// let err = PkillError::PermissionDenied { pid: 1234 };
    /// assert_eq!(err.to_string(), "pkill: (1234) - Operation not permitted");
    /// ```
    #[error("pkill: ({pid}) - Operation not permitted")]
    PermissionDenied {
        /// 目标进程 ID
        pid: i32,
    },

    /// 进程不存在
    ///
    /// 当尝试向不存在的进程发送信号时返回此错误。
    /// 这通常发生在进程在匹配后、发送信号前退出的情况。
    /// 与 procps-ng 保持一致，错误消息格式为：
    /// `pkill: (<pid>) - No such process`
    ///
    /// # 退出码
    ///
    /// 返回退出码 3（致命错误）
    ///
    /// # 注意
    ///
    /// 此错误通常不会输出到 stderr。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::PkillError;
    ///
    /// let err = PkillError::NoSuchProcess { pid: 5678 };
    /// assert_eq!(err.to_string(), "pkill: (5678) - No such process");
    /// ```
    #[error("pkill: ({pid}) - No such process")]
    NoSuchProcess {
        /// 目标进程 ID
        pid: i32,
    },

    /// I/O 错误
    ///
    /// 当发生 I/O 操作错误时返回此错误。
    /// 这包括文件读写错误、网络错误等。
    ///
    /// # 退出码
    ///
    /// 返回退出码 3（致命错误）
    #[error("{0}")]
    Io(#[from] std::io::Error),

    /// pgrep 错误
    ///
    /// 当 pgrep 库返回错误时返回此错误。
    /// pkill 复用 pgrep 的进程匹配逻辑，因此可能会遇到 pgrep 的错误。
    ///
    /// # 退出码
    ///
    /// 返回退出码 3（致命错误）
    #[error("{0}")]
    Pgrep(#[from] pgrep::error::PgrepError),

    /// PID 文件无效
    ///
    /// 当 PID 文件不存在、为空、内容无效或未锁定时返回此错误。
    /// 与 procps-ng 保持一致，错误消息格式为：
    /// `pkill: pidfile not valid`
    ///
    /// # 退出码
    ///
    /// 返回退出码 2（语法错误）
    #[error("pkill: pidfile not valid")]
    PidfileNotValid,

    /// 没有匹配条件
    ///
    /// 当用户没有提供模式参数且没有任何过滤条件时返回此错误。
    /// 与 procps-ng 保持一致，错误消息格式为：
    /// `pkill: no matching criteria specified`
    ///
    /// # 退出码
    ///
    /// 返回退出码 2（语法错误）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::PkillError;
    ///
    /// let err = PkillError::NoMatchingCriteria;
    /// assert_eq!(err.to_string(), "pkill: no matching criteria specified");
    /// ```
    #[error("pkill: no matching criteria specified")]
    NoMatchingCriteria,

    /// 互斥选项冲突
    ///
    /// 当用户同时使用了互斥的选项时返回此错误。
    /// 与 procps-ng 保持一致，只打印帮助信息，不打印额外的错误消息。
    ///
    /// # 退出码
    ///
    /// 返回退出码 2（语法错误）
    ///
    /// # 注意
    ///
    /// 此错误类型的 Display 实现返回空字符串，因为帮助信息已经在
    /// 检测到冲突时打印过了。
    #[error("")]
    MutuallyExclusiveOptions,
}

impl PkillError {
    /// 返回对应的退出码
    ///
    /// 退出码与 procps-ng pkill 保持一致：
    /// - `2`: 语法错误（无效参数、无效正则表达式、无效信号、无效用户名）
    /// - `3`: 致命错误（权限拒绝、进程不存在、I/O 错误、pgrep 错误）
    ///
    /// # 注意
    ///
    /// 退出码 0（成功）和 1（未找到匹配）不由错误类型返回，
    /// 而是由 Runner 根据执行结果决定。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::error::{PkillError, exit_code};
    ///
    /// // 语法错误返回退出码 2
    /// let err = PkillError::InvalidRegex("test".to_string());
    /// assert_eq!(err.exit_code(), exit_code::SYNTAX_ERROR);
    ///
    /// // 致命错误返回退出码 3
    /// let err = PkillError::PermissionDenied { pid: 1234 };
    /// assert_eq!(err.exit_code(), exit_code::FATAL_ERROR);
    /// ```
    pub fn exit_code(&self) -> i32 {
        match self {
            // 语法错误（退出码 2）
            PkillError::InvalidRegex(_)
            | PkillError::InvalidSignal(_)
            | PkillError::InvalidUser(_)
            | PkillError::InvalidGroup(_)
            | PkillError::UnrecognizedOption(_)
            | PkillError::InvalidOption(_)
            | PkillError::OptionRequiresArgument(_)
            | PkillError::InvalidArgument(_)
            | PkillError::NoMatchingCriteria
            | PkillError::MutuallyExclusiveOptions => exit_code::SYNTAX_ERROR,
            // PID 文件无效返回退出码 1（与系统 pkill 一致）
            PkillError::PidfileNotValid => exit_code::NO_MATCH,
            // pgrep 错误使用其内部退出码（保持兼容性）
            PkillError::Pgrep(e) => e.exit_code(),
            // 致命错误（退出码 3）
            PkillError::PermissionDenied { .. }
            | PkillError::NoSuchProcess { .. }
            | PkillError::Io(_) => exit_code::FATAL_ERROR,
        }
    }
}

/// 退出码常量
///
/// 定义 pkill 命令的退出码，与 procps-ng pkill 保持一致。
///
/// # 退出码说明
///
/// | 退出码 | 常量名 | 含义 |
/// |--------|--------|------|
/// | 0 | `SUCCESS` | 成功发送信号到至少一个进程 |
/// | 1 | `NO_MATCH` | 未找到匹配进程 |
/// | 2 | `SYNTAX_ERROR` | 语法错误或无效参数 |
/// | 3 | `FATAL_ERROR` | 致命错误 |
///
/// # 示例
///
/// ```rust
/// use pkill::error::exit_code;
///
/// assert_eq!(exit_code::SUCCESS, 0);
/// assert_eq!(exit_code::NO_MATCH, 1);
/// assert_eq!(exit_code::SYNTAX_ERROR, 2);
/// assert_eq!(exit_code::FATAL_ERROR, 3);
/// ```
pub mod exit_code {
    /// 成功发送信号到至少一个进程
    ///
    /// 当 pkill 成功向至少一个匹配的进程发送信号时返回此退出码。
    pub const SUCCESS: i32 = 0;

    /// 未找到匹配进程
    ///
    /// 当 pkill 未找到任何匹配指定条件的进程时返回此退出码。
    /// 这不是错误，只是表示没有进程匹配。
    pub const NO_MATCH: i32 = 1;

    /// 语法错误或无效参数
    ///
    /// 当用户提供无效的命令行参数时返回此退出码。
    /// 包括：
    /// - 无效的正则表达式
    /// - 无效的信号规范
    /// - 无效的用户名
    /// - 其他无效参数
    pub const SYNTAX_ERROR: i32 = 2;

    /// 致命错误
    ///
    /// 当发生无法恢复的错误时返回此退出码。
    /// 包括：
    /// - I/O 错误
    /// - 权限拒绝（作为最终退出码时）
    /// - 其他系统错误
    pub const FATAL_ERROR: i32 = 3;
}

/// Result 类型别名
///
/// 使用 `PkillError` 作为错误类型的 Result 别名，
/// 简化函数签名。
///
/// # 示例
///
/// ```rust
/// use pkill::error::{Result, PkillError};
///
/// fn do_something() -> Result<i32> {
///     Ok(42)
/// }
///
/// fn do_something_else() -> Result<i32> {
///     Err(PkillError::InvalidSignal("HUP".to_string()))
/// }
/// ```
pub type Result<T> = std::result::Result<T, PkillError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    // ==================== exit_code() 测试 ====================
    // 测试所有错误类型的退出码
    // - 语法错误返回 2
    // - 致命错误返回 3

    // --- 语法错误（退出码 2）---

    #[test]
    fn test_exit_code_invalid_regex_returns_2() {
        let err = PkillError::InvalidRegex("invalid pattern".to_string());
        assert_eq!(
            err.exit_code(),
            exit_code::SYNTAX_ERROR,
            "无效正则表达式应返回退出码 2"
        );
    }

    #[test]
    fn test_exit_code_invalid_signal_returns_2() {
        let err = PkillError::InvalidSignal("INVALID".to_string());
        assert_eq!(
            err.exit_code(),
            exit_code::SYNTAX_ERROR,
            "无效信号应返回退出码 2"
        );
    }

    #[test]
    fn test_exit_code_invalid_user_returns_2() {
        let err = PkillError::InvalidUser("nonexistent".to_string());
        assert_eq!(
            err.exit_code(),
            exit_code::SYNTAX_ERROR,
            "无效用户名应返回退出码 2"
        );
    }

    #[test]
    fn test_exit_code_invalid_group_returns_2() {
        let err = PkillError::InvalidGroup("nonexistent".to_string());
        assert_eq!(
            err.exit_code(),
            exit_code::SYNTAX_ERROR,
            "无效组名应返回退出码 2"
        );
    }

    #[test]
    fn test_exit_code_invalid_argument_returns_2() {
        let err = PkillError::InvalidArgument("bad argument".to_string());
        assert_eq!(
            err.exit_code(),
            exit_code::SYNTAX_ERROR,
            "无效参数应返回退出码 2"
        );
    }

    // --- 致命错误（退出码 3）---

    #[test]
    fn test_exit_code_permission_denied_returns_3() {
        let err = PkillError::PermissionDenied { pid: 1234 };
        assert_eq!(
            err.exit_code(),
            exit_code::FATAL_ERROR,
            "权限拒绝应返回退出码 3"
        );
    }

    #[test]
    fn test_exit_code_no_such_process_returns_3() {
        let err = PkillError::NoSuchProcess { pid: 1234 };
        assert_eq!(
            err.exit_code(),
            exit_code::FATAL_ERROR,
            "进程不存在应返回退出码 3"
        );
    }

    #[test]
    fn test_exit_code_io_error_returns_3() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PkillError::Io(io_err);
        assert_eq!(
            err.exit_code(),
            exit_code::FATAL_ERROR,
            "I/O 错误应返回退出码 3"
        );
    }

    // --- 退出码分类验证 ---

    #[test]
    fn test_syntax_errors_return_exit_code_2() {
        // 所有语法错误应返回退出码 2
        let syntax_errors: Vec<PkillError> = vec![
            PkillError::InvalidRegex("test".to_string()),
            PkillError::InvalidSignal("test".to_string()),
            PkillError::InvalidUser("test".to_string()),
            PkillError::InvalidGroup("test".to_string()),
            PkillError::InvalidArgument("test".to_string()),
        ];

        for err in syntax_errors {
            assert_eq!(
                err.exit_code(),
                exit_code::SYNTAX_ERROR,
                "语法错误 {:?} 应返回退出码 2",
                err
            );
        }
    }

    #[test]
    fn test_fatal_errors_return_exit_code_3() {
        // 所有致命错误应返回退出码 3
        let fatal_errors: Vec<PkillError> = vec![
            PkillError::PermissionDenied { pid: 1 },
            PkillError::NoSuchProcess { pid: 1 },
            PkillError::Io(io::Error::other("test")),
        ];

        for err in fatal_errors {
            assert_eq!(
                err.exit_code(),
                exit_code::FATAL_ERROR,
                "致命错误 {:?} 应返回退出码 3",
                err
            );
        }
    }

    // ==================== Display trait 测试 (错误消息格式) ====================
    // 测试错误消息格式与原生 pkill 一致

    #[test]
    fn test_display_invalid_regex() {
        let err = PkillError::InvalidRegex("[invalid".to_string());
        assert_eq!(
            err.to_string(),
            "pkill: invalid regular expression: [invalid",
            "错误消息格式应与原生 pkill 一致"
        );
    }

    #[test]
    fn test_display_invalid_signal() {
        let err = PkillError::InvalidSignal("INVALID".to_string());
        assert_eq!(
            err.to_string(),
            "Unknown signal \"INVALID\".",
            "错误消息格式应与原生 pkill 一致"
        );
    }

    #[test]
    fn test_display_invalid_user() {
        let err = PkillError::InvalidUser("nobody123".to_string());
        assert_eq!(
            err.to_string(),
            "pkill: invalid user name: nobody123",
            "错误消息格式应与原生 pkill 一致"
        );
    }

    #[test]
    fn test_display_invalid_group() {
        let err = PkillError::InvalidGroup("nogroup123".to_string());
        assert_eq!(
            err.to_string(),
            "pkill: invalid group name: nogroup123",
            "错误消息格式应与原生 pkill 一致"
        );
    }

    #[test]
    fn test_display_invalid_argument() {
        let err = PkillError::InvalidArgument("missing pattern".to_string());
        assert_eq!(
            err.to_string(),
            "pkill: missing pattern",
            "错误消息格式应与原生 pkill 一致"
        );
    }

    #[test]
    fn test_display_permission_denied() {
        let err = PkillError::PermissionDenied { pid: 1234 };
        assert_eq!(
            err.to_string(),
            "pkill: (1234) - Operation not permitted",
            "错误消息格式应与原生 pkill 一致"
        );
    }

    #[test]
    fn test_display_no_such_process() {
        let err = PkillError::NoSuchProcess { pid: 5678 };
        assert_eq!(
            err.to_string(),
            "pkill: (5678) - No such process",
            "错误消息格式应与原生 pkill 一致"
        );
    }

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err = PkillError::Io(io_err);
        let display = err.to_string();
        assert!(
            display.contains("access denied"),
            "I/O 错误消息应包含原始错误信息"
        );
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let err: PkillError = io_err.into();
        assert!(
            matches!(err, PkillError::Io(_)),
            "应能从 io::Error 转换为 PkillError::Io"
        );
    }

    // ==================== 退出码常量测试 ====================

    #[test]
    fn test_exit_code_constants() {
        assert_eq!(exit_code::SUCCESS, 0, "SUCCESS 应为 0");
        assert_eq!(exit_code::NO_MATCH, 1, "NO_MATCH 应为 1");
        assert_eq!(exit_code::SYNTAX_ERROR, 2, "SYNTAX_ERROR 应为 2");
        assert_eq!(exit_code::FATAL_ERROR, 3, "FATAL_ERROR 应为 3");
    }

    #[test]
    fn test_exit_code_values_are_distinct() {
        // 确保所有退出码值都不同
        let codes = [
            exit_code::SUCCESS,
            exit_code::NO_MATCH,
            exit_code::SYNTAX_ERROR,
            exit_code::FATAL_ERROR,
        ];
        for i in 0..codes.len() {
            for j in (i + 1)..codes.len() {
                assert_ne!(codes[i], codes[j], "退出码值应该互不相同");
            }
        }
    }

    // ==================== Result 类型测试 ====================

    #[test]
    fn test_result_ok() {
        fn returns_ok() -> Result<i32> {
            Ok(42)
        }
        assert!(returns_ok().is_ok());
        assert_eq!(returns_ok().unwrap(), 42);
    }

    #[test]
    fn test_result_err() {
        fn returns_err() -> Result<i32> {
            Err(PkillError::InvalidRegex("test".to_string()))
        }
        assert!(returns_err().is_err());
    }

    #[test]
    fn test_result_with_question_mark_operator() {
        fn inner() -> Result<i32> {
            Err(PkillError::InvalidSignal("test".to_string()))
        }

        fn outer() -> Result<i32> {
            let _ = inner()?;
            Ok(0)
        }

        assert!(outer().is_err());
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_debug_format() {
        let err = PkillError::InvalidRegex("test".to_string());
        let debug_str = format!("{:?}", err);
        assert!(
            debug_str.contains("InvalidRegex"),
            "Debug 格式应包含变体名称"
        );
        assert!(debug_str.contains("test"), "Debug 格式应包含错误内容");
    }

    #[test]
    fn test_debug_format_permission_denied() {
        let err = PkillError::PermissionDenied { pid: 1234 };
        let debug_str = format!("{:?}", err);
        assert!(
            debug_str.contains("PermissionDenied"),
            "Debug 格式应包含变体名称"
        );
        assert!(debug_str.contains("1234"), "Debug 格式应包含 PID");
    }
}
