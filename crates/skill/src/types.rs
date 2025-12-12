//! 核心类型定义
//!
//! 定义 skill 命令使用的核心数据类型。

/// 选择条件
///
/// 用于指定要匹配的进程条件。多个条件之间是 OR 关系。
#[derive(Clone, Debug, Default)]
pub struct SelectCriteria {
    /// 按用户选择
    pub users: Vec<String>,
    /// 按终端选择
    pub ttys: Vec<String>,
    /// 按命令选择
    pub commands: Vec<String>,
    /// 按 PID 选择
    pub pids: Vec<i32>,
}

impl SelectCriteria {
    /// 创建空的选择条件
    pub fn new() -> Self {
        Self::default()
    }

    /// 检查是否有任何选择条件
    pub fn is_empty(&self) -> bool {
        self.users.is_empty()
            && self.ttys.is_empty()
            && self.commands.is_empty()
            && self.pids.is_empty()
    }
}

/// 信号定义
///
/// 表示要发送的信号，包含信号编号和名称。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signal {
    /// 信号编号
    pub number: i32,
    /// 信号名称
    pub name: &'static str,
}

/// 标准信号定义表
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

impl Signal {
    /// 默认信号 (SIGTERM)
    ///
    /// # 示例
    ///
    /// ```
    /// use skill::types::Signal;
    ///
    /// let sig = Signal::default_signal();
    /// assert_eq!(sig.number, 15);
    /// assert_eq!(sig.name, "TERM");
    /// ```
    pub fn default_signal() -> Self {
        Self {
            number: 15,
            name: "TERM",
        }
    }

    /// 从名称解析信号
    ///
    /// 支持带/不带 SIG 前缀，不区分大小写。
    ///
    /// # 参数
    ///
    /// * `name` - 信号名称（如 "TERM", "SIGTERM", "term"）
    ///
    /// # 返回值
    ///
    /// * `Some(Signal)` - 有效的信号名称
    /// * `None` - 未知的信号名称
    ///
    /// # 示例
    ///
    /// ```
    /// use skill::types::Signal;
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
    /// # 参数
    ///
    /// * `number` - 信号编号（1-31）
    ///
    /// # 返回值
    ///
    /// * `Some(Signal)` - 有效的信号编号
    /// * `None` - 无效的信号编号
    ///
    /// # 示例
    ///
    /// ```
    /// use skill::types::Signal;
    ///
    /// let sig = Signal::from_number(15).unwrap();
    /// assert_eq!(sig.name, "TERM");
    ///
    /// let sig = Signal::from_number(9).unwrap();
    /// assert_eq!(sig.name, "KILL");
    ///
    /// // 无效编号
    /// assert!(Signal::from_number(0).is_none());
    /// assert!(Signal::from_number(32).is_none());
    /// ```
    pub fn from_number(number: i32) -> Option<Self> {
        if !(1..=31).contains(&number) {
            return None;
        }

        for &(num, short_name, _) in SIGNALS {
            if num == number {
                return Some(Self {
                    number,
                    name: short_name,
                });
            }
        }

        None
    }

    /// 解析信号规范（名称或编号）
    ///
    /// # 参数
    ///
    /// * `spec` - 信号规范（如 "TERM", "15", "-9"）
    ///
    /// # 返回值
    ///
    /// * `Some(Signal)` - 有效的信号规范
    /// * `None` - 无效的信号规范
    ///
    /// # 示例
    ///
    /// ```
    /// use skill::types::Signal;
    ///
    /// // 名称
    /// let sig = Signal::parse("TERM").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// // 编号
    /// let sig = Signal::parse("15").unwrap();
    /// assert_eq!(sig.number, 15);
    ///
    /// // 负数（兼容性）
    /// let sig = Signal::parse("-9").unwrap();
    /// assert_eq!(sig.number, 9);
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
    fn default() -> Self {
        Self::default_signal()
    }
}

impl std::fmt::Display for Signal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// 匹配的进程
///
/// 表示一个匹配选择条件的进程。
#[derive(Clone, Debug)]
pub struct MatchedProcess {
    /// 进程 ID
    pub pid: i32,
    /// 用户名
    pub user: String,
    /// 终端
    pub tty: Option<String>,
    /// 命令
    pub command: String,
}

impl MatchedProcess {
    /// 创建新的匹配进程
    pub fn new(pid: i32, user: String, tty: Option<String>, command: String) -> Self {
        Self {
            pid,
            user,
            tty,
            command,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // SelectCriteria 测试
    mod select_criteria_tests {
        use super::*;

        #[test]
        fn test_new_is_empty() {
            let criteria = SelectCriteria::new();
            assert!(criteria.is_empty());
        }

        #[test]
        fn test_default_is_empty() {
            let criteria = SelectCriteria::default();
            assert!(criteria.is_empty());
        }

        #[test]
        fn test_not_empty_with_users() {
            let mut criteria = SelectCriteria::new();
            criteria.users.push("root".to_string());
            assert!(!criteria.is_empty());
        }

        #[test]
        fn test_not_empty_with_ttys() {
            let mut criteria = SelectCriteria::new();
            criteria.ttys.push("pts/0".to_string());
            assert!(!criteria.is_empty());
        }

        #[test]
        fn test_not_empty_with_commands() {
            let mut criteria = SelectCriteria::new();
            criteria.commands.push("bash".to_string());
            assert!(!criteria.is_empty());
        }

        #[test]
        fn test_not_empty_with_pids() {
            let mut criteria = SelectCriteria::new();
            criteria.pids.push(1234);
            assert!(!criteria.is_empty());
        }
    }

    // Signal 测试
    mod signal_tests {
        use super::*;

        #[test]
        fn test_default_signal() {
            let sig = Signal::default_signal();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");
        }

        #[test]
        fn test_default_trait() {
            let sig = Signal::default();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");
        }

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

        #[test]
        fn test_from_name_full() {
            let sig = Signal::from_name("SIGTERM").unwrap();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");

            let sig = Signal::from_name("SIGKILL").unwrap();
            assert_eq!(sig.number, 9);
            assert_eq!(sig.name, "KILL");
        }

        #[test]
        fn test_from_name_case_insensitive() {
            let sig = Signal::from_name("term").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::from_name("Term").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::from_name("sigterm").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::from_name("SigTerm").unwrap();
            assert_eq!(sig.number, 15);
        }

        #[test]
        fn test_from_name_aliases() {
            // IOT -> ABRT
            let sig = Signal::from_name("IOT").unwrap();
            assert_eq!(sig.number, 6);
            assert_eq!(sig.name, "ABRT");

            // CLD -> CHLD
            let sig = Signal::from_name("CLD").unwrap();
            assert_eq!(sig.number, 17);
            assert_eq!(sig.name, "CHLD");

            // POLL -> IO
            let sig = Signal::from_name("POLL").unwrap();
            assert_eq!(sig.number, 29);
            assert_eq!(sig.name, "IO");

            // UNUSED -> SYS
            let sig = Signal::from_name("UNUSED").unwrap();
            assert_eq!(sig.number, 31);
            assert_eq!(sig.name, "SYS");
        }

        #[test]
        fn test_from_name_invalid() {
            assert!(Signal::from_name("INVALID").is_none());
            assert!(Signal::from_name("SIGFOO").is_none());
            assert!(Signal::from_name("").is_none());
        }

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

        #[test]
        fn test_from_number_invalid() {
            assert!(Signal::from_number(0).is_none());
            assert!(Signal::from_number(-1).is_none());
            assert!(Signal::from_number(32).is_none());
            assert!(Signal::from_number(100).is_none());
        }

        #[test]
        fn test_from_number_all_signals() {
            for num in 1..=31 {
                let sig = Signal::from_number(num);
                assert!(sig.is_some(), "信号 {} 应该有效", num);
                assert_eq!(sig.unwrap().number, num);
            }
        }

        #[test]
        fn test_parse_number() {
            let sig = Signal::parse("15").unwrap();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");

            let sig = Signal::parse("9").unwrap();
            assert_eq!(sig.number, 9);
            assert_eq!(sig.name, "KILL");
        }

        #[test]
        fn test_parse_negative_number() {
            let sig = Signal::parse("-9").unwrap();
            assert_eq!(sig.number, 9);
            assert_eq!(sig.name, "KILL");

            let sig = Signal::parse("-15").unwrap();
            assert_eq!(sig.number, 15);
            assert_eq!(sig.name, "TERM");
        }

        #[test]
        fn test_parse_name() {
            let sig = Signal::parse("TERM").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::parse("SIGTERM").unwrap();
            assert_eq!(sig.number, 15);

            let sig = Signal::parse("term").unwrap();
            assert_eq!(sig.number, 15);
        }

        #[test]
        fn test_parse_invalid() {
            assert!(Signal::parse("0").is_none());
            assert!(Signal::parse("32").is_none());
            assert!(Signal::parse("INVALID").is_none());
        }

        #[test]
        fn test_display() {
            let sig = Signal::default_signal();
            assert_eq!(format!("{}", sig), "TERM");

            let sig = Signal::from_number(9).unwrap();
            assert_eq!(format!("{}", sig), "KILL");
        }
    }

    // MatchedProcess 测试
    mod matched_process_tests {
        use super::*;

        #[test]
        fn test_new() {
            let proc = MatchedProcess::new(
                1234,
                "root".to_string(),
                Some("pts/0".to_string()),
                "bash".to_string(),
            );
            assert_eq!(proc.pid, 1234);
            assert_eq!(proc.user, "root");
            assert_eq!(proc.tty, Some("pts/0".to_string()));
            assert_eq!(proc.command, "bash");
        }

        #[test]
        fn test_new_without_tty() {
            let proc = MatchedProcess::new(1234, "root".to_string(), None, "bash".to_string());
            assert_eq!(proc.pid, 1234);
            assert!(proc.tty.is_none());
        }
    }
}
