//! 错误类型定义
//!
//! 定义 pgrep 命令的错误类型和退出码。
//!
//! # 退出码规范
//!
//! 与 procps-ng pgrep 保持一致：
//! - `0`: 找到匹配进程
//! - `1`: 未找到匹配进程
//! - `2`: 语法错误（无效参数、无效正则表达式等）
//! - `3`: 致命错误（I/O 错误、PID 文件问题等）

use std::fmt;

/// 获取程序名称
///
/// 返回 argv[0]，与 procps-ng 保持一致
fn program_name() -> String {
    std::env::args()
        .next()
        .unwrap_or_else(|| "pgrep".to_string())
}

/// 获取程序名称（不含路径）
///
/// 返回 argv[0] 的基本名称
fn program_name_short() -> String {
    std::env::args()
        .next()
        .and_then(|s| {
            std::path::Path::new(&s)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "pgrep".to_string())
}

/// pgrep 错误类型
///
/// 错误消息格式与 procps-ng pgrep 保持一致。
#[derive(Debug)]
pub enum PgrepError {
    /// 无效的正则表达式
    /// 与 procps-ng 保持一致，使用 "regex error" 格式
    InvalidRegex(String),

    /// 无效的用户名
    InvalidUser(String),

    /// 无效的组名
    InvalidGroup(String),

    /// 无效的参数
    InvalidArgument(String),

    /// 无效的运行状态
    InvalidRunstate(String),

    /// 无效的命名空间类型
    /// 与 procps-ng 保持一致，不输出错误信息，只返回退出码 2
    InvalidNamespace(String),

    /// 无效的信号
    /// 与 procps-ng 保持一致，输出 "Unknown signal" 消息
    InvalidSignal(String),

    /// 无效的短选项（如 -z）
    /// 与 procps-ng 保持一致，格式为 "pgrep: invalid option -- 'x'"
    InvalidOption(String),

    /// 无法识别的长选项（如 --invalid-option）
    /// 与 procps-ng 保持一致，格式为 "pgrep: unrecognized option 'xxx'"
    UnrecognizedOption(String),

    /// 选项需要参数
    /// 与 procps-ng 保持一致，格式为 "pgrep: option requires an argument -- 'x'"
    OptionRequiresArgument(String),

    /// 没有匹配条件
    /// 与 procps-ng 保持一致
    NoMatchingCriteria,

    /// -L 选项没有 -F 选项
    LogpidfileWithoutPidfile,

    /// PID 文件无效（不存在、为空、未锁定等）
    /// 与 procps-ng 保持一致，统一使用 "pidfile not valid" 消息
    PidfileNotValid,

    /// PID 文件未锁定（内部使用，转换为 PidfileNotValid）
    PidfileNotLocked,

    /// 无效的 PID 文件（内部使用，转换为 PidfileNotValid）
    InvalidPidfile(String),

    /// I/O 错误
    Io(std::io::Error),
}

impl fmt::Display for PgrepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prog = program_name_short();
        let prog_full = program_name();
        match self {
            Self::InvalidRegex(s) => write!(f, "{}: regex error: {}", prog, s),
            Self::InvalidUser(s) => write!(f, "{}: invalid user name: {}", prog, s),
            Self::InvalidGroup(s) => write!(f, "{}: invalid group name: {}", prog, s),
            Self::InvalidArgument(s) => write!(f, "{}: {}", prog, s),
            Self::InvalidRunstate(s) => write!(f, "{}: invalid runstate: {}", prog, s),
            Self::InvalidNamespace(_) => Ok(()), // 不输出错误信息
            Self::InvalidSignal(s) => write!(f, "Unknown signal \"{}\".", s),
            // 选项相关错误使用完整路径（与 procps-ng 保持一致）
            Self::InvalidOption(s) => write!(f, "{}: invalid option -- '{}'", prog_full, s),
            Self::UnrecognizedOption(s) => {
                write!(f, "{}: unrecognized option '{}'", prog_full, s)
            }
            Self::OptionRequiresArgument(s) => {
                write!(f, "{}: option requires an argument -- '{}'", prog_full, s)
            }
            Self::NoMatchingCriteria => write!(f, "{}: no matching criteria specified", prog),
            Self::LogpidfileWithoutPidfile => {
                write!(f, "{}: -L without -F makes no sense", prog)
            }
            Self::PidfileNotValid => write!(f, "{}: pidfile not valid", prog),
            Self::PidfileNotLocked => write!(f, "{}: pidfile not locked", prog),
            Self::InvalidPidfile(s) => write!(f, "{}: invalid pidfile: {}", prog, s),
            Self::Io(e) => write!(f, "I/O error: {}", e),
        }
    }
}

impl std::error::Error for PgrepError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for PgrepError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl PgrepError {
    /// 返回对应的退出码
    ///
    /// 退出码与 procps-ng pgrep 保持一致：
    /// - `1`: PID 文件无效（不存在、为空、未锁定等）
    /// - `2`: 语法错误（无效参数、无效正则表达式、-L without -F 等）
    /// - `3`: 致命错误（I/O 错误等）
    pub fn exit_code(&self) -> i32 {
        match self {
            // PID 文件无效返回 1（与 procps-ng 保持一致）
            Self::PidfileNotValid | Self::PidfileNotLocked | Self::InvalidPidfile(_) => 1,
            // 语法错误
            Self::InvalidRegex(_)
            | Self::InvalidUser(_)
            | Self::InvalidGroup(_)
            | Self::InvalidArgument(_)
            | Self::InvalidRunstate(_)
            | Self::InvalidNamespace(_)
            | Self::InvalidSignal(_)
            | Self::InvalidOption(_)
            | Self::UnrecognizedOption(_)
            | Self::OptionRequiresArgument(_)
            | Self::NoMatchingCriteria
            | Self::LogpidfileWithoutPidfile => 2,
            // 致命错误
            Self::Io(_) => 3,
        }
    }
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, PgrepError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    // ==================== exit_code() 测试 ====================
    // - PID 文件无效返回 1
    // - 语法错误返回 2
    // - 致命错误返回 3

    // --- PID 文件无效（退出码 1）---

    #[test]
    fn test_exit_code_pidfile_not_valid_returns_1() {
        let err = PgrepError::PidfileNotValid;
        assert_eq!(err.exit_code(), 1, "PID 文件无效应返回退出码 1");
    }

    #[test]
    fn test_exit_code_pidfile_not_locked_returns_1() {
        let err = PgrepError::PidfileNotLocked;
        assert_eq!(err.exit_code(), 1, "PID 文件未锁定应返回退出码 1");
    }

    #[test]
    fn test_exit_code_invalid_pidfile_returns_1() {
        let err = PgrepError::InvalidPidfile("bad content".to_string());
        assert_eq!(err.exit_code(), 1, "无效 PID 文件应返回退出码 1");
    }

    // --- 语法错误（退出码 2）---

    #[test]
    fn test_exit_code_invalid_regex_returns_2() {
        let err = PgrepError::InvalidRegex("invalid pattern".to_string());
        assert_eq!(err.exit_code(), 2, "语法错误应返回退出码 2");
    }

    #[test]
    fn test_exit_code_invalid_user_returns_2() {
        let err = PgrepError::InvalidUser("nonexistent".to_string());
        assert_eq!(err.exit_code(), 2, "语法错误应返回退出码 2");
    }

    #[test]
    fn test_exit_code_invalid_group_returns_2() {
        let err = PgrepError::InvalidGroup("nonexistent".to_string());
        assert_eq!(err.exit_code(), 2, "语法错误应返回退出码 2");
    }

    #[test]
    fn test_exit_code_invalid_argument_returns_2() {
        let err = PgrepError::InvalidArgument("bad argument".to_string());
        assert_eq!(err.exit_code(), 2, "语法错误应返回退出码 2");
    }

    #[test]
    fn test_exit_code_invalid_runstate_returns_2() {
        let err = PgrepError::InvalidRunstate("Q".to_string());
        assert_eq!(err.exit_code(), 2, "语法错误应返回退出码 2");
    }

    #[test]
    fn test_exit_code_logpidfile_without_pidfile_returns_2() {
        let err = PgrepError::LogpidfileWithoutPidfile;
        assert_eq!(err.exit_code(), 2, "-L without -F 应返回退出码 2");
    }

    // --- 致命错误（退出码 3）---

    #[test]
    fn test_exit_code_io_error_returns_3() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err = PgrepError::Io(io_err);
        assert_eq!(err.exit_code(), 3, "致命错误应返回退出码 3");
    }

    // --- 退出码分类验证 ---

    #[test]
    fn test_pidfile_errors_return_exit_code_1() {
        // 所有 PID 文件错误应返回退出码 1
        let pidfile_errors: Vec<PgrepError> = vec![
            PgrepError::PidfileNotValid,
            PgrepError::PidfileNotLocked,
            PgrepError::InvalidPidfile("test".to_string()),
        ];

        for err in pidfile_errors {
            assert_eq!(err.exit_code(), 1, "PID 文件错误 {:?} 应返回退出码 1", err);
        }
    }

    #[test]
    fn test_syntax_errors_return_exit_code_2() {
        // 所有语法错误应返回退出码 2
        let syntax_errors: Vec<PgrepError> = vec![
            PgrepError::InvalidRegex("test".to_string()),
            PgrepError::InvalidUser("test".to_string()),
            PgrepError::InvalidGroup("test".to_string()),
            PgrepError::InvalidArgument("test".to_string()),
            PgrepError::InvalidRunstate("test".to_string()),
            PgrepError::InvalidNamespace("test".to_string()),
            PgrepError::InvalidOption("z".to_string()),
            PgrepError::UnrecognizedOption("--invalid".to_string()),
            PgrepError::OptionRequiresArgument("d".to_string()),
            PgrepError::NoMatchingCriteria,
            PgrepError::LogpidfileWithoutPidfile,
        ];

        for err in syntax_errors {
            assert_eq!(err.exit_code(), 2, "语法错误 {:?} 应返回退出码 2", err);
        }
    }

    #[test]
    fn test_fatal_errors_return_exit_code_3() {
        // 所有致命错误应返回退出码 3
        let fatal_errors: Vec<PgrepError> = vec![PgrepError::Io(io::Error::other("test"))];

        for err in fatal_errors {
            assert_eq!(err.exit_code(), 3, "致命错误 {:?} 应返回退出码 3", err);
        }
    }

    // ==================== Display trait 测试 ====================

    #[test]
    fn test_display_invalid_regex() {
        let err = PgrepError::InvalidRegex("Unmatched [, [^, [:, [., or [=".to_string());
        let display = err.to_string();
        assert!(display.contains("regex error: Unmatched [, [^, [:, [., or [="));
    }

    #[test]
    fn test_display_invalid_user() {
        let err = PgrepError::InvalidUser("nobody123".to_string());
        let display = err.to_string();
        assert!(display.contains("invalid user name: nobody123"));
    }

    #[test]
    fn test_display_invalid_group() {
        let err = PgrepError::InvalidGroup("nogroup123".to_string());
        let display = err.to_string();
        assert!(display.contains("invalid group name: nogroup123"));
    }

    #[test]
    fn test_display_invalid_argument() {
        let err = PgrepError::InvalidArgument("missing pattern".to_string());
        let display = err.to_string();
        assert!(display.contains("missing pattern"));
    }

    #[test]
    fn test_display_invalid_runstate() {
        let err = PgrepError::InvalidRunstate("Q".to_string());
        let display = err.to_string();
        assert!(display.contains("invalid runstate: Q"));
    }

    #[test]
    fn test_display_invalid_namespace() {
        // InvalidNamespace 不输出错误信息，与 procps-ng 保持一致
        let err = PgrepError::InvalidNamespace("invalid".to_string());
        assert_eq!(err.to_string(), "");
    }

    #[test]
    fn test_exit_code_invalid_namespace_returns_2() {
        let err = PgrepError::InvalidNamespace("invalid".to_string());
        assert_eq!(err.exit_code(), 2, "无效命名空间应返回退出码 2");
    }

    #[test]
    fn test_display_io_error() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err = PgrepError::Io(io_err);
        let display = err.to_string();
        assert!(display.contains("I/O error"));
        assert!(display.contains("access denied"));
    }

    #[test]
    fn test_display_pidfile_not_valid() {
        let err = PgrepError::PidfileNotValid;
        let display = err.to_string();
        assert!(display.contains("pidfile not valid"));
    }

    #[test]
    fn test_display_pidfile_not_locked() {
        let err = PgrepError::PidfileNotLocked;
        let display = err.to_string();
        assert!(display.contains("pidfile not locked"));
    }

    #[test]
    fn test_display_invalid_pidfile() {
        let err = PgrepError::InvalidPidfile("not a number".to_string());
        let display = err.to_string();
        assert!(display.contains("invalid pidfile: not a number"));
    }

    #[test]
    fn test_display_logpidfile_without_pidfile() {
        let err = PgrepError::LogpidfileWithoutPidfile;
        let display = err.to_string();
        assert!(display.contains("-L without -F makes no sense"));
    }

    // ==================== From trait 测试 ====================

    #[test]
    fn test_from_io_error() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "not found");
        let err: PgrepError = io_err.into();
        assert!(matches!(err, PgrepError::Io(_)));
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_debug_format() {
        let err = PgrepError::InvalidRegex("test".to_string());
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("InvalidRegex"));
        assert!(debug_str.contains("test"));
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
            Err(PgrepError::InvalidRegex("test".to_string()))
        }
        assert!(returns_err().is_err());
    }
}
