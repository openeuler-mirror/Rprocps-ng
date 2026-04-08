//! pkill 类型定义
//!
//! 本模块定义了 pkill 命令使用的核心类型：
//!
//! - [`Signal`] - Unix 信号定义，支持名称和编号解析
//! - [`MatchMode`] - 匹配模式（进程名/完整命令行）
//! - [`SelectMode`] - 选择模式（全部/最新/最旧）
//! - [`ProcessFilter`] - 进程过滤条件
//! - [`MatchResult`] - 匹配结果
//!
//! # 信号支持
//!
//! pkill 支持以下信号规范格式：
//!
//! - 信号编号：1-31（如 `9`, `15`）
//! - 短名称：不带 SIG 前缀（如 `TERM`, `KILL`）
//! - 完整名称：带 SIG 前缀（如 `SIGTERM`, `SIGKILL`）
//! - 别名：部分信号的历史别名（如 `IOT` -> `ABRT`）
//!
//! 所有名称解析均不区分大小写。
//!
//! # 与 pgrep 的关系
//!
//! pkill 复用 pgrep 的以下类型：
//!
//! - `MatchMode` - 匹配模式
//! - `SelectMode` - 选择模式
//! - `ProcessFilter` - 过滤条件
//! - `MatchResult` - 匹配结果
//!
//! 这确保了两个工具在进程匹配逻辑上的一致性。

// 复用 pgrep 的类型
pub use pgrep::types::{MatchMode, MatchResult, ProcessFilter, SelectMode};

/// 标准信号定义表
///
/// 包含信号编号、短名称和别名列表。
/// 信号编号范围为 1-31，覆盖所有标准 POSIX 信号。
///
/// 每个条目格式为：`(编号, 短名称, [别名列表])`
///
/// 别名包括：
/// - 带 SIG 前缀的完整名称（如 SIGTERM）
/// - 历史别名（如 IOT -> ABRT, CLD -> CHLD）
static SIGNALS: &[(i32, &str, &[&str])] = &[
    (1, "HUP", &["SIGHUP"]),
    (2, "INT", &["SIGINT"]),
    (3, "QUIT", &["SIGQUIT"]),
    (4, "ILL", &["SIGILL"]),
    (5, "TRAP", &["SIGTRAP"]),
    (6, "ABRT", &["SIGABRT", "IOT", "SIGIOT"]),
    (7, "BUS", &["SIGBUS"]),
    (8, "FPE", &["SIGFPE"]),
    (9, "KILL", &["SIGKILL"]),
    (10, "USR1", &["SIGUSR1"]),
    (11, "SEGV", &["SIGSEGV"]),
    (12, "USR2", &["SIGUSR2"]),
    (13, "PIPE", &["SIGPIPE"]),
    (14, "ALRM", &["SIGALRM"]),
    (15, "TERM", &["SIGTERM"]),
    (16, "STKFLT", &["SIGSTKFLT"]),
    (17, "CHLD", &["SIGCHLD", "CLD", "SIGCLD"]),
    (18, "CONT", &["SIGCONT"]),
    (19, "STOP", &["SIGSTOP"]),
    (20, "TSTP", &["SIGTSTP"]),
    (21, "TTIN", &["SIGTTIN"]),
    (22, "TTOU", &["SIGTTOU"]),
    (23, "URG", &["SIGURG"]),
    (24, "XCPU", &["SIGXCPU"]),
    (25, "XFSZ", &["SIGXFSZ"]),
    (26, "VTALRM", &["SIGVTALRM"]),
    (27, "PROF", &["SIGPROF"]),
    (28, "WINCH", &["SIGWINCH"]),
    (29, "IO", &["SIGIO", "POLL", "SIGPOLL"]),
    (30, "PWR", &["SIGPWR"]),
    (31, "SYS", &["SIGSYS", "UNUSED", "SIGUNUSED"]),
];

/// Unix 信号定义
///
/// 表示一个 Unix 信号，包含信号编号和名称。
/// 支持从名称或编号解析信号，以及多种格式的信号规范。
///
/// # 支持的信号格式
///
/// - **编号**: 1-31 的整数（如 `9`, `15`）
/// - **短名称**: 不带 SIG 前缀（如 `TERM`, `KILL`, `HUP`）
/// - **完整名称**: 带 SIG 前缀（如 `SIGTERM`, `SIGKILL`）
/// - **别名**: 历史别名（如 `IOT` -> `ABRT`, `CLD` -> `CHLD`）
///
/// 所有名称解析均**不区分大小写**。
///
/// # 默认信号
///
/// 默认信号为 SIGTERM（编号 15），这是 pkill 在未指定信号时使用的信号。
///
/// # 示例
///
/// ```rust
/// use pkill::types::Signal;
///
/// // 从名称解析
/// let sig = Signal::from_name("TERM").unwrap();
/// assert_eq!(sig.number, 15);
///
/// // 从编号解析
/// let sig = Signal::from_number(9).unwrap();
/// assert_eq!(sig.name, "KILL");
///
/// // 解析信号规范（名称或编号）
/// let sig = Signal::parse("SIGKILL").unwrap();
/// assert_eq!(sig.number, 9);
///
/// // 默认信号
/// let sig = Signal::default();
/// assert_eq!(sig.number, 15);
/// assert_eq!(sig.name, "TERM");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signal {
    /// 信号编号（1-31）
    pub number: i32,
    /// 信号短名称（不带 SIG 前缀）
    pub name: &'static str,
}

impl Signal {
    /// 默认信号 (SIGTERM)
    ///
    /// 返回默认信号 SIGTERM（编号 15），这是 pkill 在未指定信号时使用的信号。
    /// SIGTERM 是请求进程正常终止的标准信号。
    ///
    /// # 返回值
    ///
    /// 返回 SIGTERM 信号（编号 15，名称 "TERM"）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::types::Signal;
    ///
    /// let sig = Signal::default_signal();
    /// assert_eq!(sig.number, 15);
    /// assert_eq!(sig.name, "TERM");
    /// ```
    #[inline]
    pub const fn default_signal() -> Self {
        Self {
            number: 15,
            name: "TERM",
        }
    }

    /// 从名称解析信号
    ///
    /// 支持以下格式的信号名称：
    ///
    /// - **短名称**: 不带 SIG 前缀（如 `TERM`, `KILL`, `HUP`）
    /// - **完整名称**: 带 SIG 前缀（如 `SIGTERM`, `SIGKILL`）
    /// - **别名**: 历史别名（如 `IOT` -> `ABRT`, `CLD` -> `CHLD`）
    ///
    /// 名称解析**不区分大小写**，会自动去除首尾空白。
    ///
    /// # 参数
    ///
    /// * `name` - 信号名称字符串
    ///
    /// # 返回值
    ///
    /// * `Some(Signal)` - 成功解析的信号
    /// * `None` - 无效或未知的信号名称
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::types::Signal;
    ///
    /// // 短名称
    /// let sig = Signal::from_name("TERM").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// // 完整名称
    /// let sig = Signal::from_name("SIGTERM").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// // 不区分大小写
    /// let sig = Signal::from_name("term").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// let sig = Signal::from_name("SigTerm").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// // 别名
    /// let sig = Signal::from_name("IOT").unwrap();
    /// assert_eq!(sig.number, 6);
    /// assert_eq!(sig.name, "ABRT");
    ///
    /// // 无效名称
    /// assert!(Signal::from_name("INVALID").is_none());
    /// ```
    pub fn from_name(name: &str) -> Option<Self> {
        let name_upper = name.trim().to_uppercase();

        for &(number, short_name, aliases) in SIGNALS {
            // 检查短名称
            if name_upper == short_name {
                return Some(Self {
                    number,
                    name: short_name,
                });
            }

            // 检查别名（包括带 SIG 前缀的名称）
            for &alias in aliases {
                if name_upper == alias {
                    return Some(Self {
                        number,
                        name: short_name,
                    });
                }
            }
        }

        None
    }

    /// 从编号解析信号
    ///
    /// 根据信号编号返回对应的信号定义。
    /// 信号 0 是特殊信号，用于检查进程是否存在而不实际发送信号。
    /// 信号 1-31 是标准 POSIX 信号。
    /// 信号 32-64 是实时信号（SIGRTMIN 到 SIGRTMAX）。
    /// 原生 pkill 接受任意非负信号编号。
    ///
    /// # 参数
    ///
    /// * `number` - 信号编号，有效范围为非负整数
    ///
    /// # 返回值
    ///
    /// * `Some(Signal)` - 有效编号对应的信号
    /// * `None` - 编号为负数
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::types::Signal;
    ///
    /// // 信号 0（检查进程是否存在）
    /// let sig = Signal::from_number(0).unwrap();
    /// assert_eq!(sig.name, "0");
    ///
    /// // 有效编号
    /// let sig = Signal::from_number(15).unwrap();
    /// assert_eq!(sig.name, "TERM");
    ///
    /// let sig = Signal::from_number(9).unwrap();
    /// assert_eq!(sig.name, "KILL");
    ///
    /// let sig = Signal::from_number(1).unwrap();
    /// assert_eq!(sig.name, "HUP");
    ///
    /// // 实时信号
    /// let sig = Signal::from_number(34).unwrap();
    /// assert_eq!(sig.number, 34);
    ///
    /// // 大信号编号（原生 pkill 接受）
    /// let sig = Signal::from_number(999).unwrap();
    /// assert_eq!(sig.number, 999);
    ///
    /// // 边界值
    /// assert!(Signal::from_number(0).is_some());   // 信号 0
    /// assert!(Signal::from_number(1).is_some());   // 最小标准信号
    /// assert!(Signal::from_number(31).is_some());  // 最大标准信号
    /// assert!(Signal::from_number(64).is_some());  // 最大实时信号
    /// assert!(Signal::from_number(999).is_some()); // 大信号编号
    ///
    /// // 无效编号
    /// assert!(Signal::from_number(-1).is_none());
    /// ```
    pub fn from_number(number: i32) -> Option<Self> {
        // 信号 0 是特殊信号，用于检查进程是否存在
        if number == 0 {
            return Some(Self {
                number: 0,
                name: "0",
            });
        }

        // 负数无效
        if number < 0 {
            return None;
        }

        // 标准信号 1-31
        for &(num, short_name, _) in SIGNALS {
            if num == number {
                return Some(Self {
                    number,
                    name: short_name,
                });
            }
        }

        // 实时信号 32-64，使用数字作为名称
        // 使用静态字符串来避免生命周期问题
        static RT_NAMES: [&str; 33] = [
            "32", "33", "34", "35", "36", "37", "38", "39", "40", "41", "42", "43", "44", "45",
            "46", "47", "48", "49", "50", "51", "52", "53", "54", "55", "56", "57", "58", "59",
            "60", "61", "62", "63", "64",
        ];

        if (32..=64).contains(&number) {
            return Some(Self {
                number,
                name: RT_NAMES[(number - 32) as usize],
            });
        }

        // 对于超出 64 的信号编号，原生 pkill 也接受
        // 使用 leak 来创建静态字符串（这些是罕见情况，内存泄漏可接受）
        Some(Self {
            number,
            name: Box::leak(number.to_string().into_boxed_str()),
        })
    }

    /// 解析信号规范（名称或编号）
    ///
    /// 自动识别并解析信号规范，支持以下格式：
    ///
    /// - **数字**: 信号编号（如 `"9"`, `"15"`, `"0"`）
    /// - **负数**: 兼容传统格式（如 `"-9"` 等同于 `"9"`）
    /// - **名称**: 信号名称（如 `"TERM"`, `"SIGKILL"`）
    ///
    /// 会自动去除首尾空白。
    ///
    /// # 参数
    ///
    /// * `spec` - 信号规范字符串
    ///
    /// # 返回值
    ///
    /// * `Some(Signal)` - 成功解析的信号
    /// * `None` - 无效的信号规范
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::types::Signal;
    ///
    /// // 编号
    /// let sig = Signal::parse("15").unwrap();
    /// assert_eq!(sig.number, 15);
    /// assert_eq!(sig.name, "TERM");
    ///
    /// // 信号 0（检查进程是否存在）
    /// let sig = Signal::parse("0").unwrap();
    /// assert_eq!(sig.number, 0);
    ///
    /// // 负数（兼容传统格式）
    /// let sig = Signal::parse("-9").unwrap();
    /// assert_eq!(sig.number, 9);
    /// assert_eq!(sig.name, "KILL");
    ///
    /// // 名称
    /// let sig = Signal::parse("TERM").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// let sig = Signal::parse("SIGTERM").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// // 带空白
    /// let sig = Signal::parse("  TERM  ").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// // 无效规范
    /// assert!(Signal::parse("100").is_none());
    /// assert!(Signal::parse("INVALID").is_none());
    /// ```
    pub fn parse(spec: &str) -> Option<Self> {
        let spec = spec.trim();

        // 尝试解析为数字
        if let Ok(num) = spec.parse::<i32>() {
            return Self::from_number(num.abs());
        }

        // 尝试解析为名称
        Self::from_name(spec)
    }
}

impl Default for Signal {
    /// 返回默认信号 SIGTERM
    ///
    /// 等同于调用 [`Signal::default_signal()`]。
    fn default() -> Self {
        Self::default_signal()
    }
}

impl std::fmt::Display for Signal {
    /// 格式化信号为其短名称
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pkill::types::Signal;
    ///
    /// let sig = Signal::default();
    /// assert_eq!(format!("{}", sig), "TERM");
    ///
    /// let sig = Signal::from_number(9).unwrap();
    /// assert_eq!(format!("{}", sig), "KILL");
    /// ```
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Signal 结构体测试
    mod signal_tests {
        use super::*;

        /// 测试默认信号值
        #[test]
        fn test_default_signal() {
            let sig = Signal::default_signal();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");
        }

        /// 测试 Default trait 实现
        #[test]
        fn test_default_trait() {
            let sig = Signal::default();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");
        }

        /// 测试从短名称解析信号
        #[test]
        fn test_from_name_short() {
            let sig = Signal::from_name("TERM").unwrap();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");

            let sig = Signal::from_name("KILL").unwrap();
            assert_eq!(sig.number, 9);
            assert_eq!(sig.name, "KILL");

            let sig = Signal::from_name("HUP").unwrap();
            assert_eq!(sig.number, 1);
            assert_eq!(sig.name, "HUP");
        }

        /// 测试从完整名称（带 SIG 前缀）解析信号
        #[test]
        fn test_from_name_full() {
            let sig = Signal::from_name("SIGTERM").unwrap();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");

            let sig = Signal::from_name("SIGKILL").unwrap();
            assert_eq!(sig.number, 9);
            assert_eq!(sig.name, "KILL");

            let sig = Signal::from_name("SIGHUP").unwrap();
            assert_eq!(sig.number, 1);
            assert_eq!(sig.name, "HUP");
        }

        /// 测试大小写不敏感的名称解析
        #[test]
        fn test_from_name_case_insensitive() {
            // 小写
            let sig = Signal::from_name("term").unwrap();
            assert_eq!(sig.number, 15);

            // 混合大小写
            let sig = Signal::from_name("Term").unwrap();
            assert_eq!(sig.number, 15);

            // 小写带前缀
            let sig = Signal::from_name("sigterm").unwrap();
            assert_eq!(sig.number, 15);

            // 混合大小写带前缀
            let sig = Signal::from_name("SigTerm").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::from_name("SIGTERM").unwrap();
            assert_eq!(sig.number, 15);
        }

        /// 测试信号别名解析
        #[test]
        fn test_from_name_aliases() {
            // IOT -> ABRT
            let sig = Signal::from_name("IOT").unwrap();
            assert_eq!(sig.number, 6);
            assert_eq!(sig.name, "ABRT");

            let sig = Signal::from_name("SIGIOT").unwrap();
            assert_eq!(sig.number, 6);
            assert_eq!(sig.name, "ABRT");

            // CLD -> CHLD
            let sig = Signal::from_name("CLD").unwrap();
            assert_eq!(sig.number, 17);
            assert_eq!(sig.name, "CHLD");

            let sig = Signal::from_name("SIGCLD").unwrap();
            assert_eq!(sig.number, 17);
            assert_eq!(sig.name, "CHLD");

            // POLL -> IO
            let sig = Signal::from_name("POLL").unwrap();
            assert_eq!(sig.number, 29);
            assert_eq!(sig.name, "IO");

            let sig = Signal::from_name("SIGPOLL").unwrap();
            assert_eq!(sig.number, 29);
            assert_eq!(sig.name, "IO");

            // UNUSED -> SYS
            let sig = Signal::from_name("UNUSED").unwrap();
            assert_eq!(sig.number, 31);
            assert_eq!(sig.name, "SYS");

            let sig = Signal::from_name("SIGUNUSED").unwrap();
            assert_eq!(sig.number, 31);
            assert_eq!(sig.name, "SYS");
        }

        /// 测试无效名称解析
        #[test]
        fn test_from_name_invalid() {
            assert!(Signal::from_name("INVALID").is_none());
            assert!(Signal::from_name("SIGFOO").is_none());
            assert!(Signal::from_name("").is_none());
            assert!(Signal::from_name("   ").is_none());
            assert!(Signal::from_name("FOO").is_none());
        }

        /// 测试从有效编号解析信号
        #[test]
        fn test_from_number_valid() {
            let sig = Signal::from_number(15).unwrap();
            assert_eq!(sig.name, "TERM");

            let sig = Signal::from_number(9).unwrap();
            assert_eq!(sig.name, "KILL");

            let sig = Signal::from_number(1).unwrap();
            assert_eq!(sig.name, "HUP");

            let sig = Signal::from_number(31).unwrap();
            assert_eq!(sig.name, "SYS");
        }

        /// 测试无效编号解析
        #[test]
        fn test_from_number_invalid() {
            assert!(Signal::from_number(-1).is_none());
            assert!(Signal::from_number(-15).is_none());
            // 原生 pkill 接受任意非负信号编号
            assert!(Signal::from_number(65).is_some());
            assert!(Signal::from_number(100).is_some());
            assert!(Signal::from_number(999).is_some());
        }

        /// 测试信号 0（检查进程是否存在）
        #[test]
        fn test_from_number_zero() {
            let sig = Signal::from_number(0).unwrap();
            assert_eq!(sig.number, 0);
            assert_eq!(sig.name, "0");
        }

        /// 测试所有信号编号（1-31）的解析
        #[test]
        fn test_from_number_all_signals() {
            for num in 1..=31 {
                let sig = Signal::from_number(num);
                assert!(sig.is_some(), "信号编号 {} 应该有效", num);
                let sig = sig.unwrap();
                assert_eq!(sig.number, num, "信号编号应该匹配");
                assert!(!sig.name.is_empty(), "信号名称不应为空");
            }
        }

        /// 测试从数字字符串解析信号
        #[test]
        fn test_parse_number() {
            let sig = Signal::parse("15").unwrap();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");

            let sig = Signal::parse("9").unwrap();
            assert_eq!(sig.number, 9);
            assert_eq!(sig.name, "KILL");

            let sig = Signal::parse("1").unwrap();
            assert_eq!(sig.number, 1);
            assert_eq!(sig.name, "HUP");
        }

        /// 测试从负数字符串解析信号（兼容传统格式）
        #[test]
        fn test_parse_negative_number() {
            let sig = Signal::parse("-9").unwrap();
            assert_eq!(sig.number, 9);
            assert_eq!(sig.name, "KILL");

            let sig = Signal::parse("-15").unwrap();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");

            let sig = Signal::parse("-1").unwrap();
            assert_eq!(sig.number, 1);
            assert_eq!(sig.name, "HUP");
        }

        /// 测试从名称字符串解析信号
        #[test]
        fn test_parse_name() {
            let sig = Signal::parse("TERM").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::parse("SIGTERM").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::parse("term").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::parse("sigterm").unwrap();
            assert_eq!(sig.number, 15);
        }

        /// 测试无效规范解析
        #[test]
        fn test_parse_invalid() {
            // 负数会被转换为正数（兼容传统格式如 -9）
            assert!(Signal::parse("-1").is_some()); // -1 -> 1 (HUP)
            assert!(Signal::parse("INVALID").is_none());
            assert!(Signal::parse("").is_none());
        }

        /// 测试大信号编号（原生 pkill 接受任意非负信号编号）
        #[test]
        fn test_parse_large_signal_number() {
            let sig = Signal::parse("999").unwrap();
            assert_eq!(sig.number, 999);
        }

        /// 测试信号 0 解析
        #[test]
        fn test_parse_zero() {
            let sig = Signal::parse("0").unwrap();
            assert_eq!(sig.number, 0);
            assert_eq!(sig.name, "0");
        }

        /// 测试 Display trait 实现
        #[test]
        fn test_display() {
            let sig = Signal::default_signal();
            assert_eq!(format!("{}", sig), "TERM");

            let sig = Signal::from_number(9).unwrap();
            assert_eq!(format!("{}", sig), "KILL");

            let sig = Signal::from_number(1).unwrap();
            assert_eq!(format!("{}", sig), "HUP");
        }

        /// 测试带空白的解析
        #[test]
        fn test_parse_with_whitespace() {
            let sig = Signal::parse("  TERM  ").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::parse("  15  ").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::parse("\tKILL\n").unwrap();
            assert_eq!(sig.number, 9);
        }

        /// 测试信号编号往返一致性
        #[test]
        fn test_signal_roundtrip() {
            for num in 1..=31 {
                let sig = Signal::from_number(num).unwrap();
                assert_eq!(sig.number, num);

                // 从名称再解析应该得到相同的信号
                let sig2 = Signal::from_name(sig.name).unwrap();
                assert_eq!(sig2.number, sig.number);
                assert_eq!(sig2.name, sig.name);
            }
        }

        /// 测试 Clone 和 Copy trait
        #[test]
        fn test_clone_copy() {
            let sig1 = Signal::default();
            let sig2 = sig1; // Copy
            let sig3 = sig1.clone(); // Clone

            assert_eq!(sig1, sig2);
            assert_eq!(sig1, sig3);
        }

        /// 测试 PartialEq 和 Eq trait
        #[test]
        fn test_equality() {
            let sig1 = Signal::from_number(15).unwrap();
            let sig2 = Signal::from_name("TERM").unwrap();
            let sig3 = Signal::from_name("SIGTERM").unwrap();
            let sig4 = Signal::from_number(9).unwrap();

            assert_eq!(sig1, sig2);
            assert_eq!(sig2, sig3);
            assert_ne!(sig1, sig4);
        }
    }

    /// 复用 pgrep 类型测试
    mod pgrep_types_tests {
        use super::*;

        /// 测试 MatchMode 默认值
        #[test]
        fn test_match_mode_default() {
            let mode = MatchMode::default();
            assert_eq!(mode, MatchMode::ProcessName);
        }

        /// 测试 SelectMode 默认值
        #[test]
        fn test_select_mode_default() {
            let mode = SelectMode::default();
            assert_eq!(mode, SelectMode::All);
        }

        /// 测试 ProcessFilter 默认值
        #[test]
        fn test_process_filter_default() {
            let filter = ProcessFilter::default();
            assert!(filter.euids.is_empty());
            assert!(filter.uids.is_empty());
            assert!(filter.gids.is_empty());
            assert!(filter.pgroups.is_empty());
            assert!(filter.ttys.is_empty());
            assert!(filter.ppids.is_empty());
            assert!(filter.sids.is_empty());
            assert!(filter.runstates.is_empty());
            assert!(!filter.ignore_ancestors);
        }
    }
}
