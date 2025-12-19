//! 类型定义模块
//!
//! 本模块定义了 kill 命令使用的核心数据类型，充分利用 Rust 的类型系统
//! 提供编译时的类型安全保证。
//!
//! # 核心类型
//!
//! - [`Operation`][]: 操作类型（发送信号、列出信号等）
//! - [`Signal`][]: 信号类型（标准信号和实时信号）
//! - [`StandardSignal`]: 标准 POSIX 信号枚举
//! - [`Target`][]: 目标进程（单个进程、进程组、所有进程）
//! - [`Config`][]: kill 命令配置
//! - [`SendError`][]: 信号发送错误
//! - [`SendResult`][]: 信号发送结果

// 允许未使用的代码，因为这些类型将在后续实现中使用
#![allow(dead_code)]

use std::fmt;

/// 操作类型
///
/// 该枚举定义了 kill 命令支持的所有操作类型。
///
/// # 变体
///
/// - [`SendSignal`](Operation::SendSignal): 发送信号到进程
/// - [`ListSignals`](Operation::ListSignals): 列出所有信号（单行格式，`-l` 选项）
/// - [`ListSignalsTable`](Operation::ListSignalsTable): 以表格格式列出信号（`-L` 选项）
/// - [`QuerySignal`](Operation::QuerySignal): 查询信号（名称<->编号转换）
/// - [`ShowPid`](Operation::ShowPid): 仅显示 PID，不发送信号（`-p` 选项）
///
/// # 示例
///
/// ```
/// use kill::types::Operation;
///
/// // 发送信号操作
/// let op = Operation::SendSignal;
///
/// // 列出信号操作
/// let op = Operation::ListSignals;
///
/// // 查询信号操作
/// let op = Operation::QuerySignal("TERM".to_string());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    /// 发送信号到进程
    ///
    /// 这是 kill 命令的默认操作，向指定的进程发送信号。
    SendSignal,

    /// 列出所有信号（单行格式）
    ///
    /// 对应 `-l` 选项（无参数时），以空格分隔的格式列出所有信号名称。
    ListSignals,

    /// 以表格格式列出信号
    ///
    /// 对应 `-L` 或 `--table` 选项，以表格格式显示信号编号和名称。
    ListSignalsTable,

    /// 查询信号（名称<->编号转换）
    ///
    /// 对应 `-l SIGNAL` 格式，查询特定信号的名称或编号。
    /// 如果参数是数字，返回对应的信号名称；
    /// 如果参数是名称，返回对应的信号编号。
    QuerySignal(String),

    /// 仅显示 PID，不发送信号
    ///
    /// 对应 `-p` 或 `--pid` 选项，仅显示目标进程的 PID，
    /// 而不实际发送信号。
    ShowPid,
}

impl Operation {
    /// 检查是否为发送信号操作
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Operation;
    ///
    /// assert!(Operation::SendSignal.is_send_signal());
    /// assert!(!Operation::ListSignals.is_send_signal());
    /// ```
    #[inline]
    pub const fn is_send_signal(&self) -> bool {
        matches!(self, Self::SendSignal)
    }

    /// 检查是否为列出信号操作
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Operation;
    ///
    /// assert!(Operation::ListSignals.is_list_signals());
    /// assert!(Operation::ListSignalsTable.is_list_signals());
    /// assert!(!Operation::SendSignal.is_list_signals());
    /// ```
    #[inline]
    pub const fn is_list_signals(&self) -> bool {
        matches!(self, Self::ListSignals | Self::ListSignalsTable)
    }

    /// 检查是否为查询信号操作
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Operation;
    ///
    /// assert!(Operation::QuerySignal("TERM".to_string()).is_query_signal());
    /// assert!(!Operation::SendSignal.is_query_signal());
    /// ```
    #[inline]
    pub const fn is_query_signal(&self) -> bool {
        matches!(self, Self::QuerySignal(_))
    }

    /// 检查是否为显示 PID 操作
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Operation;
    ///
    /// assert!(Operation::ShowPid.is_show_pid());
    /// assert!(!Operation::SendSignal.is_show_pid());
    /// ```
    #[inline]
    pub const fn is_show_pid(&self) -> bool {
        matches!(self, Self::ShowPid)
    }
}

impl Default for Operation {
    /// 返回默认操作（发送信号）
    fn default() -> Self {
        Self::SendSignal
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SendSignal => write!(f, "send signal"),
            Self::ListSignals => write!(f, "list signals"),
            Self::ListSignalsTable => write!(f, "list signals (table)"),
            Self::QuerySignal(s) => write!(f, "query signal: {}", s),
            Self::ShowPid => write!(f, "show PID"),
        }
    }
}

/// 标准 POSIX 信号枚举
///
/// 该枚举定义了所有 31 个标准 POSIX 信号，使用 `#[repr(i32)]` 属性
/// 确保与 C ABI 兼容，实现零成本抽象。
///
/// # 设计优势
///
/// - **类型安全**: 编译时检查信号有效性，避免使用魔法数字
/// - **零成本抽象**: `#[repr(i32)]` 确保编译后直接使用整数，无运行时开销
/// - **可读性**: 使用语义化的名称代替数字
/// - **兼容性**: 与 C 语言的信号定义完全兼容
///
/// # 示例
///
/// ```
/// use kill::types::StandardSignal;
///
/// let sig = StandardSignal::SIGTERM;
/// assert_eq!(sig as i32, 15);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
#[allow(clippy::upper_case_acronyms)] // 信号名称必须保持大写以符合 POSIX 标准
pub enum StandardSignal {
    /// 挂起信号 (Hangup)
    ///
    /// 当终端断开连接时发送，通常用于通知守护进程重新加载配置
    SIGHUP = 1,

    /// 中断信号 (Interrupt)
    ///
    /// 通常由 Ctrl+C 触发，用于中断前台进程
    SIGINT = 2,

    /// 退出信号 (Quit)
    ///
    /// 通常由 Ctrl+\ 触发，会生成 core dump
    SIGQUIT = 3,

    /// 非法指令 (Illegal Instruction)
    ///
    /// 执行非法指令时由硬件触发
    SIGILL = 4,

    /// 跟踪/断点陷阱 (Trace/Breakpoint Trap)
    ///
    /// 用于调试器实现断点功能
    SIGTRAP = 5,

    /// 中止信号 (Abort)
    ///
    /// 由 abort() 函数触发，会生成 core dump
    SIGABRT = 6,

    /// 总线错误 (Bus Error)
    ///
    /// 访问未对齐的内存地址时触发
    SIGBUS = 7,

    /// 浮点异常 (Floating Point Exception)
    ///
    /// 浮点运算错误（如除以零）时触发
    SIGFPE = 8,

    /// 强制终止 (Kill)
    ///
    /// 无法被捕获或忽略的终止信号
    SIGKILL = 9,

    /// 用户自定义信号 1 (User-defined Signal 1)
    ///
    /// 可由应用程序自定义使用
    SIGUSR1 = 10,

    /// 段错误 (Segmentation Fault)
    ///
    /// 访问非法内存地址时触发
    SIGSEGV = 11,

    /// 用户自定义信号 2 (User-defined Signal 2)
    ///
    /// 可由应用程序自定义使用
    SIGUSR2 = 12,

    /// 管道破裂 (Broken Pipe)
    ///
    /// 向已关闭的管道写入时触发
    SIGPIPE = 13,

    /// 定时器信号 (Alarm Clock)
    ///
    /// 由 alarm() 函数设置的定时器到期时触发
    SIGALRM = 14,

    /// 终止信号 (Termination)
    ///
    /// 请求进程正常终止的默认信号
    SIGTERM = 15,

    /// 栈错误 (Stack Fault)
    ///
    /// 协处理器栈错误（已废弃，现在等同于 SIGUNUSED）
    SIGSTKFLT = 16,

    /// 子进程状态改变 (Child Status Changed)
    ///
    /// 子进程终止或停止时发送给父进程
    SIGCHLD = 17,

    /// 继续执行 (Continue)
    ///
    /// 恢复被停止的进程
    SIGCONT = 18,

    /// 停止执行 (Stop)
    ///
    /// 无法被捕获或忽略的停止信号
    SIGSTOP = 19,

    /// 终端停止 (Terminal Stop)
    ///
    /// 通常由 Ctrl+Z 触发，可被捕获
    SIGTSTP = 20,

    /// 后台进程读终端 (Background Read from TTY)
    ///
    /// 后台进程尝试从终端读取时触发
    SIGTTIN = 21,

    /// 后台进程写终端 (Background Write to TTY)
    ///
    /// 后台进程尝试向终端写入时触发
    SIGTTOU = 22,

    /// 紧急数据 (Urgent Data on Socket)
    ///
    /// socket 上有紧急数据到达时触发
    SIGURG = 23,

    /// CPU 时间限制超时 (CPU Time Limit Exceeded)
    ///
    /// 进程超过 CPU 时间限制时触发
    SIGXCPU = 24,

    /// 文件大小限制超时 (File Size Limit Exceeded)
    ///
    /// 文件大小超过限制时触发
    SIGXFSZ = 25,

    /// 虚拟定时器到期 (Virtual Timer Expired)
    ///
    /// setitimer() 设置的虚拟定时器到期时触发
    SIGVTALRM = 26,

    /// 性能分析定时器到期 (Profiling Timer Expired)
    ///
    /// setitimer() 设置的性能分析定时器到期时触发
    SIGPROF = 27,

    /// 窗口大小改变 (Window Size Change)
    ///
    /// 终端窗口大小改变时触发
    SIGWINCH = 28,

    /// I/O 可用 (I/O Now Possible)
    ///
    /// 文件描述符可以进行 I/O 操作时触发（也称为 SIGPOLL）
    SIGIO = 29,

    /// 电源故障 (Power Failure)
    ///
    /// 电源故障时触发（某些系统上不可用）
    SIGPWR = 30,

    /// 系统调用错误 (Bad System Call)
    ///
    /// 执行无效的系统调用时触发
    SIGSYS = 31,
}

impl StandardSignal {
    /// 返回信号的数值
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::StandardSignal;
    ///
    /// assert_eq!(StandardSignal::SIGTERM.number(), 15);
    /// assert_eq!(StandardSignal::SIGKILL.number(), 9);
    /// ```
    #[inline]
    pub const fn number(self) -> i32 {
        self as i32
    }

    /// 返回信号的名称（包含 SIG 前缀）
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::StandardSignal;
    ///
    /// assert_eq!(StandardSignal::SIGTERM.name(), "SIGTERM");
    /// assert_eq!(StandardSignal::SIGKILL.name(), "SIGKILL");
    /// ```
    pub const fn name(self) -> &'static str {
        match self {
            Self::SIGHUP => "SIGHUP",
            Self::SIGINT => "SIGINT",
            Self::SIGQUIT => "SIGQUIT",
            Self::SIGILL => "SIGILL",
            Self::SIGTRAP => "SIGTRAP",
            Self::SIGABRT => "SIGABRT",
            Self::SIGBUS => "SIGBUS",
            Self::SIGFPE => "SIGFPE",
            Self::SIGKILL => "SIGKILL",
            Self::SIGUSR1 => "SIGUSR1",
            Self::SIGSEGV => "SIGSEGV",
            Self::SIGUSR2 => "SIGUSR2",
            Self::SIGPIPE => "SIGPIPE",
            Self::SIGALRM => "SIGALRM",
            Self::SIGTERM => "SIGTERM",
            Self::SIGSTKFLT => "SIGSTKFLT",
            Self::SIGCHLD => "SIGCHLD",
            Self::SIGCONT => "SIGCONT",
            Self::SIGSTOP => "SIGSTOP",
            Self::SIGTSTP => "SIGTSTP",
            Self::SIGTTIN => "SIGTTIN",
            Self::SIGTTOU => "SIGTTOU",
            Self::SIGURG => "SIGURG",
            Self::SIGXCPU => "SIGXCPU",
            Self::SIGXFSZ => "SIGXFSZ",
            Self::SIGVTALRM => "SIGVTALRM",
            Self::SIGPROF => "SIGPROF",
            Self::SIGWINCH => "SIGWINCH",
            Self::SIGIO => "SIGIO",
            Self::SIGPWR => "SIGPWR",
            Self::SIGSYS => "SIGSYS",
        }
    }

    /// 返回信号的简短名称（不含 SIG 前缀）
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::StandardSignal;
    ///
    /// assert_eq!(StandardSignal::SIGTERM.short_name(), "TERM");
    /// assert_eq!(StandardSignal::SIGKILL.short_name(), "KILL");
    /// ```
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::SIGHUP => "HUP",
            Self::SIGINT => "INT",
            Self::SIGQUIT => "QUIT",
            Self::SIGILL => "ILL",
            Self::SIGTRAP => "TRAP",
            Self::SIGABRT => "ABRT",
            Self::SIGBUS => "BUS",
            Self::SIGFPE => "FPE",
            Self::SIGKILL => "KILL",
            Self::SIGUSR1 => "USR1",
            Self::SIGSEGV => "SEGV",
            Self::SIGUSR2 => "USR2",
            Self::SIGPIPE => "PIPE",
            Self::SIGALRM => "ALRM",
            Self::SIGTERM => "TERM",
            Self::SIGSTKFLT => "STKFLT",
            Self::SIGCHLD => "CHLD",
            Self::SIGCONT => "CONT",
            Self::SIGSTOP => "STOP",
            Self::SIGTSTP => "TSTP",
            Self::SIGTTIN => "TTIN",
            Self::SIGTTOU => "TTOU",
            Self::SIGURG => "URG",
            Self::SIGXCPU => "XCPU",
            Self::SIGXFSZ => "XFSZ",
            Self::SIGVTALRM => "VTALRM",
            Self::SIGPROF => "PROF",
            Self::SIGWINCH => "WINCH",
            Self::SIGIO => "IO",
            Self::SIGPWR => "PWR",
            Self::SIGSYS => "SYS",
        }
    }

    /// 返回信号的描述
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::StandardSignal;
    ///
    /// assert_eq!(StandardSignal::SIGTERM.description(), "Termination");
    /// ```
    pub const fn description(self) -> &'static str {
        match self {
            Self::SIGHUP => "Hangup",
            Self::SIGINT => "Interrupt",
            Self::SIGQUIT => "Quit",
            Self::SIGILL => "Illegal Instruction",
            Self::SIGTRAP => "Trace/Breakpoint Trap",
            Self::SIGABRT => "Abort",
            Self::SIGBUS => "Bus Error",
            Self::SIGFPE => "Floating Point Exception",
            Self::SIGKILL => "Kill",
            Self::SIGUSR1 => "User-defined Signal 1",
            Self::SIGSEGV => "Segmentation Fault",
            Self::SIGUSR2 => "User-defined Signal 2",
            Self::SIGPIPE => "Broken Pipe",
            Self::SIGALRM => "Alarm Clock",
            Self::SIGTERM => "Termination",
            Self::SIGSTKFLT => "Stack Fault",
            Self::SIGCHLD => "Child Status Changed",
            Self::SIGCONT => "Continue",
            Self::SIGSTOP => "Stop",
            Self::SIGTSTP => "Terminal Stop",
            Self::SIGTTIN => "Background Read from TTY",
            Self::SIGTTOU => "Background Write to TTY",
            Self::SIGURG => "Urgent Data on Socket",
            Self::SIGXCPU => "CPU Time Limit Exceeded",
            Self::SIGXFSZ => "File Size Limit Exceeded",
            Self::SIGVTALRM => "Virtual Timer Expired",
            Self::SIGPROF => "Profiling Timer Expired",
            Self::SIGWINCH => "Window Size Change",
            Self::SIGIO => "I/O Now Possible",
            Self::SIGPWR => "Power Failure",
            Self::SIGSYS => "Bad System Call",
        }
    }

    /// 从信号编号创建 StandardSignal
    ///
    /// # 参数
    ///
    /// * `num` - 信号编号（1-31）
    ///
    /// # 返回值
    ///
    /// * `Some(StandardSignal)` - 有效的信号编号
    /// * `None` - 无效的信号编号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::StandardSignal;
    ///
    /// assert_eq!(StandardSignal::from_number(15), Some(StandardSignal::SIGTERM));
    /// assert_eq!(StandardSignal::from_number(9), Some(StandardSignal::SIGKILL));
    /// assert_eq!(StandardSignal::from_number(0), None);
    /// assert_eq!(StandardSignal::from_number(32), None);
    /// ```
    pub const fn from_number(num: i32) -> Option<Self> {
        match num {
            1 => Some(Self::SIGHUP),
            2 => Some(Self::SIGINT),
            3 => Some(Self::SIGQUIT),
            4 => Some(Self::SIGILL),
            5 => Some(Self::SIGTRAP),
            6 => Some(Self::SIGABRT),
            7 => Some(Self::SIGBUS),
            8 => Some(Self::SIGFPE),
            9 => Some(Self::SIGKILL),
            10 => Some(Self::SIGUSR1),
            11 => Some(Self::SIGSEGV),
            12 => Some(Self::SIGUSR2),
            13 => Some(Self::SIGPIPE),
            14 => Some(Self::SIGALRM),
            15 => Some(Self::SIGTERM),
            16 => Some(Self::SIGSTKFLT),
            17 => Some(Self::SIGCHLD),
            18 => Some(Self::SIGCONT),
            19 => Some(Self::SIGSTOP),
            20 => Some(Self::SIGTSTP),
            21 => Some(Self::SIGTTIN),
            22 => Some(Self::SIGTTOU),
            23 => Some(Self::SIGURG),
            24 => Some(Self::SIGXCPU),
            25 => Some(Self::SIGXFSZ),
            26 => Some(Self::SIGVTALRM),
            27 => Some(Self::SIGPROF),
            28 => Some(Self::SIGWINCH),
            29 => Some(Self::SIGIO),
            30 => Some(Self::SIGPWR),
            31 => Some(Self::SIGSYS),
            _ => None,
        }
    }

    /// 从信号名称创建 StandardSignal
    ///
    /// 支持完整名称（如 "SIGTERM"）和短名称（如 "TERM"）。
    /// 不区分大小写。
    ///
    /// # 参数
    ///
    /// * `name` - 信号名称（完整或短名称）
    ///
    /// # 返回值
    ///
    /// * `Some(StandardSignal)` - 有效的信号名称
    /// * `None` - 未知的信号名称
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::StandardSignal;
    ///
    /// // 完整名称
    /// assert_eq!(StandardSignal::from_name("SIGTERM"), Some(StandardSignal::SIGTERM));
    /// assert_eq!(StandardSignal::from_name("SIGKILL"), Some(StandardSignal::SIGKILL));
    ///
    /// // 短名称
    /// assert_eq!(StandardSignal::from_name("TERM"), Some(StandardSignal::SIGTERM));
    /// assert_eq!(StandardSignal::from_name("KILL"), Some(StandardSignal::SIGKILL));
    ///
    /// // 不区分大小写
    /// assert_eq!(StandardSignal::from_name("sigterm"), Some(StandardSignal::SIGTERM));
    /// assert_eq!(StandardSignal::from_name("term"), Some(StandardSignal::SIGTERM));
    ///
    /// // 无效名称
    /// assert_eq!(StandardSignal::from_name("INVALID"), None);
    /// ```
    pub fn from_name(name: &str) -> Option<Self> {
        // 转换为大写以支持不区分大小写
        let name_upper = name.to_uppercase();
        let name_str = name_upper.as_str();

        // 首先尝试完整名称匹配
        match name_str {
            "SIGHUP" => Some(Self::SIGHUP),
            "SIGINT" => Some(Self::SIGINT),
            "SIGQUIT" => Some(Self::SIGQUIT),
            "SIGILL" => Some(Self::SIGILL),
            "SIGTRAP" => Some(Self::SIGTRAP),
            "SIGABRT" => Some(Self::SIGABRT),
            "SIGBUS" => Some(Self::SIGBUS),
            "SIGFPE" => Some(Self::SIGFPE),
            "SIGKILL" => Some(Self::SIGKILL),
            "SIGUSR1" => Some(Self::SIGUSR1),
            "SIGSEGV" => Some(Self::SIGSEGV),
            "SIGUSR2" => Some(Self::SIGUSR2),
            "SIGPIPE" => Some(Self::SIGPIPE),
            "SIGALRM" => Some(Self::SIGALRM),
            "SIGTERM" => Some(Self::SIGTERM),
            "SIGSTKFLT" => Some(Self::SIGSTKFLT),
            "SIGCHLD" => Some(Self::SIGCHLD),
            "SIGCONT" => Some(Self::SIGCONT),
            "SIGSTOP" => Some(Self::SIGSTOP),
            "SIGTSTP" => Some(Self::SIGTSTP),
            "SIGTTIN" => Some(Self::SIGTTIN),
            "SIGTTOU" => Some(Self::SIGTTOU),
            "SIGURG" => Some(Self::SIGURG),
            "SIGXCPU" => Some(Self::SIGXCPU),
            "SIGXFSZ" => Some(Self::SIGXFSZ),
            "SIGVTALRM" => Some(Self::SIGVTALRM),
            "SIGPROF" => Some(Self::SIGPROF),
            "SIGWINCH" => Some(Self::SIGWINCH),
            "SIGIO" | "SIGPOLL" => Some(Self::SIGIO), // SIGPOLL 是 SIGIO 的别名
            "SIGPWR" => Some(Self::SIGPWR),
            "SIGSYS" | "SIGUNUSED" => Some(Self::SIGSYS), // SIGUNUSED 是 SIGSYS 的别名
            // 尝试短名称匹配
            "HUP" => Some(Self::SIGHUP),
            "INT" => Some(Self::SIGINT),
            "QUIT" => Some(Self::SIGQUIT),
            "ILL" => Some(Self::SIGILL),
            "TRAP" => Some(Self::SIGTRAP),
            "ABRT" | "IOT" => Some(Self::SIGABRT), // IOT 是 ABRT 的旧别名
            "BUS" => Some(Self::SIGBUS),
            "FPE" => Some(Self::SIGFPE),
            "KILL" => Some(Self::SIGKILL),
            "USR1" => Some(Self::SIGUSR1),
            "SEGV" => Some(Self::SIGSEGV),
            "USR2" => Some(Self::SIGUSR2),
            "PIPE" => Some(Self::SIGPIPE),
            "ALRM" => Some(Self::SIGALRM),
            "TERM" => Some(Self::SIGTERM),
            "STKFLT" => Some(Self::SIGSTKFLT),
            "CHLD" | "CLD" => Some(Self::SIGCHLD), // CLD 是 CHLD 的旧别名
            "CONT" => Some(Self::SIGCONT),
            "STOP" => Some(Self::SIGSTOP),
            "TSTP" => Some(Self::SIGTSTP),
            "TTIN" => Some(Self::SIGTTIN),
            "TTOU" => Some(Self::SIGTTOU),
            "URG" => Some(Self::SIGURG),
            "XCPU" => Some(Self::SIGXCPU),
            "XFSZ" => Some(Self::SIGXFSZ),
            "VTALRM" => Some(Self::SIGVTALRM),
            "PROF" => Some(Self::SIGPROF),
            "WINCH" => Some(Self::SIGWINCH),
            "IO" | "POLL" => Some(Self::SIGIO), // POLL 是 IO 的别名
            "PWR" => Some(Self::SIGPWR),
            "SYS" | "UNUSED" => Some(Self::SIGSYS), // UNUSED 是 SYS 的别名
            _ => None,
        }
    }
}

impl fmt::Display for StandardSignal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// 信号类型
///
/// 该枚举统一表示标准 POSIX 信号、实时信号和特殊的 null 信号，提供类型安全的信号抽象。
///
/// # 变体
///
/// - [`Null`](Signal::Null): 信号 0（null signal），用于检查进程是否存在而不发送信号
/// - [`Standard`](Signal::Standard): 标准 POSIX 信号（1-31）
/// - [`Realtime`](Signal::Realtime): 实时信号（SIGRTMIN-SIGRTMAX，偏移量 0-31）
///
/// # 设计优势
///
/// - **类型安全**: 区分标准信号、实时信号和 null 信号，避免混淆
/// - **统一接口**: 提供统一的方法访问信号属性
/// - **零成本抽象**: 编译后等同于整数，无运行时开销
///
/// # 实时信号说明
///
/// Linux 系统通常提供 32 个实时信号（SIGRTMIN 到 SIGRTMAX）。
/// 实时信号的实际编号通常从 34 开始（SIGRTMIN = 34），但这个值可能因系统而异。
/// 本实现使用偏移量（0-31）来表示实时信号，实际编号 = SIGRTMIN + 偏移量。
///
/// # 示例
///
/// ```
/// use kill::types::{Signal, StandardSignal};
///
/// // Null 信号（用于检查进程是否存在）
/// let null = Signal::Null;
/// assert_eq!(null.number(), 0);
///
/// // 标准信号
/// let term = Signal::Standard(StandardSignal::SIGTERM);
/// assert_eq!(term.number(), 15);
/// assert_eq!(term.name(), "SIGTERM");
///
/// // 实时信号
/// let rt = Signal::Realtime(5);  // SIGRTMIN+5
/// assert_eq!(rt.number(), 39);   // 假设 SIGRTMIN = 34
/// assert_eq!(rt.name(), "SIGRTMIN+5");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Signal {
    /// Null 信号（信号 0），用于检查进程是否存在而不实际发送信号
    Null,

    /// 标准 POSIX 信号
    Standard(StandardSignal),

    /// 实时信号（偏移量 0-31，表示 SIGRTMIN+offset）
    Realtime(u8),
}

impl Signal {
    /// Linux 系统的 SIGRTMIN 值（通常为 34）
    pub const SIGRTMIN: i32 = 34;

    /// 实时信号的最大偏移量（31，表示 SIGRTMAX = SIGRTMIN + 31）
    pub const SIGRTMAX_OFFSET: u8 = 31;

    /// 返回信号的数值
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let sig = Signal::Standard(StandardSignal::SIGTERM);
    /// assert_eq!(sig.number(), 15);
    ///
    /// let rt = Signal::Realtime(5);
    /// assert_eq!(rt.number(), 39);  // SIGRTMIN(34) + 5
    /// ```
    #[inline]
    pub const fn number(self) -> i32 {
        match self {
            Self::Null => 0,
            Self::Standard(sig) => sig.number(),
            Self::Realtime(offset) => Self::SIGRTMIN + offset as i32,
        }
    }

    /// 返回信号的名称
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let sig = Signal::Standard(StandardSignal::SIGTERM);
    /// assert_eq!(sig.name(), "SIGTERM");
    ///
    /// let rt = Signal::Realtime(0);
    /// assert_eq!(rt.name(), "SIGRTMIN");
    ///
    /// let rt5 = Signal::Realtime(5);
    /// assert_eq!(rt5.name(), "SIGRTMIN+5");
    /// ```
    pub fn name(self) -> String {
        match self {
            Self::Null => "0".to_string(),
            Self::Standard(sig) => sig.name().to_string(),
            Self::Realtime(0) => "SIGRTMIN".to_string(),
            Self::Realtime(offset) => format!("SIGRTMIN+{offset}"),
        }
    }

    /// 返回信号的简短名称（不含 SIG 前缀）
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let sig = Signal::Standard(StandardSignal::SIGTERM);
    /// assert_eq!(sig.short_name(), "TERM");
    ///
    /// let rt = Signal::Realtime(0);
    /// assert_eq!(rt.short_name(), "RTMIN");
    ///
    /// let rt5 = Signal::Realtime(5);
    /// assert_eq!(rt5.short_name(), "RTMIN+5");
    /// ```
    pub fn short_name(self) -> String {
        match self {
            Self::Null => "0".to_string(),
            Self::Standard(sig) => sig.short_name().to_string(),
            Self::Realtime(0) => "RTMIN".to_string(),
            Self::Realtime(offset) => format!("RTMIN+{offset}"),
        }
    }

    /// 返回信号的描述
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let sig = Signal::Standard(StandardSignal::SIGTERM);
    /// assert_eq!(sig.description(), "Termination");
    ///
    /// let rt = Signal::Realtime(5);
    /// assert_eq!(rt.description(), "Real-time signal 5");
    /// ```
    pub fn description(self) -> String {
        match self {
            Self::Null => "Null signal (check process existence)".to_string(),
            Self::Standard(sig) => sig.description().to_string(),
            Self::Realtime(offset) => format!("Real-time signal {offset}"),
        }
    }

    /// 检查是否为标准信号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let sig = Signal::Standard(StandardSignal::SIGTERM);
    /// assert!(sig.is_standard());
    ///
    /// let rt = Signal::Realtime(5);
    /// assert!(!rt.is_standard());
    /// ```
    #[inline]
    pub const fn is_standard(self) -> bool {
        matches!(self, Self::Standard(_))
    }

    /// 检查是否为实时信号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let sig = Signal::Standard(StandardSignal::SIGTERM);
    /// assert!(!sig.is_realtime());
    ///
    /// let rt = Signal::Realtime(5);
    /// assert!(rt.is_realtime());
    /// ```
    #[inline]
    pub const fn is_realtime(self) -> bool {
        matches!(self, Self::Realtime(_))
    }
}

impl fmt::Display for Signal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl From<StandardSignal> for Signal {
    fn from(sig: StandardSignal) -> Self {
        Self::Standard(sig)
    }
}

impl Default for Signal {
    /// 返回默认信号 SIGTERM
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let sig = Signal::default();
    /// assert_eq!(sig, Signal::Standard(StandardSignal::SIGTERM));
    /// assert_eq!(sig.number(), 15);
    /// ```
    fn default() -> Self {
        Self::Standard(StandardSignal::SIGTERM)
    }
}

/// 目标进程类型
///
/// 该枚举表示信号发送的目标，提供类型安全的目标抽象。
///
/// # 变体
///
/// - [`Process`](Target::Process): 单个进程（PID > 0）
/// - [`CurrentProcessGroup`](Target::CurrentProcessGroup): 当前进程组（PID = 0）
/// - [`ProcessGroup`](Target::ProcessGroup): 进程组（PID < 0，表示 -PID 的进程组）
/// - [`AllProcesses`](Target::AllProcesses): 所有进程（PID = -1）
///
/// # 设计优势
///
/// - **类型安全**: 避免使用魔法数字（-1 表示所有进程）
/// - **语义化**: 清晰表达目标类型的意图
/// - **易于理解**: 代码可读性高，减少错误
///
/// # POSIX 语义
///
/// 根据 POSIX 标准，kill 系统调用的 PID 参数有特殊含义：
/// - `pid > 0`: 发送信号到指定进程
/// - `pid == 0`: 发送信号到当前进程组的所有进程
/// - `pid == -1`: 发送信号到所有有权限发送的进程
/// - `pid < -1`: 发送信号到进程组 |pid| 的所有进程
///
/// # 示例
///
/// ```
/// use kill::types::Target;
///
/// // 单个进程
/// let target = Target::Process(1234);
/// assert_eq!(target.as_pid(), 1234);
///
/// // 当前进程组
/// let target = Target::CurrentProcessGroup;
/// assert_eq!(target.as_pid(), 0);
///
/// // 进程组
/// let target = Target::ProcessGroup(5678);
/// assert_eq!(target.as_pid(), -5678);
///
/// // 所有进程
/// let target = Target::AllProcesses;
/// assert_eq!(target.as_pid(), -1);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    /// 单个进程（PID > 0）
    Process(i32),

    /// 当前进程组（PID = 0）
    CurrentProcessGroup,

    /// 进程组（进程组 ID，对应 PID = -pgid）
    ProcessGroup(i32),

    /// 所有进程（PID = -1）
    AllProcesses,
}

impl Target {
    /// 从 PID 解析目标
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID，遵循 POSIX 语义
    ///
    /// # 返回
    ///
    /// - `Ok(Target)`: 成功解析的目标
    /// - `Err(String)`: 无效的 PID
    ///
    /// # POSIX 语义
    ///
    /// - `pid > 0`: 发送信号到指定进程
    /// - `pid == 0`: 发送信号到当前进程组的所有进程
    /// - `pid == -1`: 发送信号到所有有权限发送的进程
    /// - `pid < -1`: 发送信号到进程组 |pid| 的所有进程
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Target;
    ///
    /// // 正数 PID - 单个进程
    /// let target = Target::parse(1234).unwrap();
    /// assert_eq!(target, Target::Process(1234));
    ///
    /// // 0 - 当前进程组
    /// let target = Target::parse(0).unwrap();
    /// assert_eq!(target, Target::CurrentProcessGroup);
    ///
    /// // -1 - 所有进程
    /// let target = Target::parse(-1).unwrap();
    /// assert_eq!(target, Target::AllProcesses);
    ///
    /// // 负数 PID - 进程组
    /// let target = Target::parse(-5678).unwrap();
    /// assert_eq!(target, Target::ProcessGroup(5678));
    /// ```
    pub fn parse(pid: i32) -> Result<Self, String> {
        match pid {
            0 => Ok(Self::CurrentProcessGroup),
            -1 => Ok(Self::AllProcesses),
            pid if pid > 0 => Ok(Self::Process(pid)),
            pid => Ok(Self::ProcessGroup(-pid)),
        }
    }

    /// 返回用于系统调用的 PID 值
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Target;
    ///
    /// assert_eq!(Target::Process(1234).as_pid(), 1234);
    /// assert_eq!(Target::CurrentProcessGroup.as_pid(), 0);
    /// assert_eq!(Target::ProcessGroup(5678).as_pid(), -5678);
    /// assert_eq!(Target::AllProcesses.as_pid(), -1);
    /// ```
    #[inline]
    pub const fn as_pid(self) -> i32 {
        match self {
            Self::Process(pid) => pid,
            Self::CurrentProcessGroup => 0,
            Self::ProcessGroup(pgid) => -pgid,
            Self::AllProcesses => -1,
        }
    }

    /// 检查是否为单个进程
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Target;
    ///
    /// assert!(Target::Process(1234).is_process());
    /// assert!(!Target::CurrentProcessGroup.is_process());
    /// assert!(!Target::ProcessGroup(5678).is_process());
    /// assert!(!Target::AllProcesses.is_process());
    /// ```
    #[inline]
    pub const fn is_process(self) -> bool {
        matches!(self, Self::Process(_))
    }

    /// 检查是否为进程组
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Target;
    ///
    /// assert!(!Target::Process(1234).is_process_group());
    /// assert!(!Target::CurrentProcessGroup.is_process_group());
    /// assert!(Target::ProcessGroup(5678).is_process_group());
    /// assert!(!Target::AllProcesses.is_process_group());
    /// ```
    #[inline]
    pub const fn is_process_group(self) -> bool {
        matches!(self, Self::ProcessGroup(_))
    }

    /// 检查是否为所有进程
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Target;
    ///
    /// assert!(!Target::Process(1234).is_all_processes());
    /// assert!(!Target::CurrentProcessGroup.is_all_processes());
    /// assert!(!Target::ProcessGroup(5678).is_all_processes());
    /// assert!(Target::AllProcesses.is_all_processes());
    /// ```
    #[inline]
    pub const fn is_all_processes(self) -> bool {
        matches!(self, Self::AllProcesses)
    }

    /// 检查是否为当前进程组
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::Target;
    ///
    /// assert!(!Target::Process(1234).is_current_process_group());
    /// assert!(Target::CurrentProcessGroup.is_current_process_group());
    /// assert!(!Target::ProcessGroup(5678).is_current_process_group());
    /// assert!(!Target::AllProcesses.is_current_process_group());
    /// ```
    #[inline]
    pub const fn is_current_process_group(self) -> bool {
        matches!(self, Self::CurrentProcessGroup)
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Process(pid) => write!(f, "process {pid}"),
            Self::CurrentProcessGroup => write!(f, "current process group"),
            Self::ProcessGroup(pgid) => write!(f, "process group {pgid}"),
            Self::AllProcesses => write!(f, "all processes"),
        }
    }
}

/// 信号列表输出格式
///
/// 该枚举表示 `-l` 和 `-L` 选项的不同输出格式。
///
/// # 变体
///
/// - [`Table`](ListFormat::Table): 表格格式（`-L` 选项）
/// - [`OneLine`](ListFormat::OneLine): 单行格式（`-l` 选项，无参数）
/// - [`Query`](ListFormat::Query): 查询格式（`-l` 选项，带信号参数）
///
/// # 示例
///
/// ```
/// use kill::types::ListFormat;
///
/// // 表格格式 (-L)
/// let format = ListFormat::Table;
///
/// // 单行格式 (-l)
/// let format = ListFormat::OneLine;
///
/// // 查询格式 (-l SIGNAL)
/// let format = ListFormat::Query;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListFormat {
    /// 表格格式（4列布局）
    ///
    /// 输出示例：
    /// ```text
    ///  1) SIGHUP       2) SIGINT       3) SIGQUIT      4) SIGILL
    ///  5) SIGTRAP      6) SIGABRT      7) SIGBUS       8) SIGFPE
    /// ```
    Table,

    /// 单行格式（空格分隔的信号名称）
    ///
    /// 输出示例：
    /// ```text
    /// HUP INT QUIT ILL TRAP ABRT BUS FPE KILL USR1 ...
    /// ```
    OneLine,

    /// 查询格式（查询特定信号的名称）
    ///
    /// 输出示例：
    /// ```text
    /// TERM
    /// ```
    Query,
}

impl ListFormat {
    /// 检查是否为表格格式
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::ListFormat;
    ///
    /// assert!(ListFormat::Table.is_table());
    /// assert!(!ListFormat::OneLine.is_table());
    /// ```
    #[inline]
    pub const fn is_table(self) -> bool {
        matches!(self, Self::Table)
    }

    /// 检查是否为单行格式
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::ListFormat;
    ///
    /// assert!(ListFormat::OneLine.is_one_line());
    /// assert!(!ListFormat::Table.is_one_line());
    /// ```
    #[inline]
    pub const fn is_one_line(self) -> bool {
        matches!(self, Self::OneLine)
    }

    /// 检查是否为查询格式
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::ListFormat;
    ///
    /// assert!(ListFormat::Query.is_query());
    /// assert!(!ListFormat::Table.is_query());
    /// ```
    #[inline]
    pub const fn is_query(self) -> bool {
        matches!(self, Self::Query)
    }
}

impl fmt::Display for ListFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Table => write!(f, "table"),
            Self::OneLine => write!(f, "one-line"),
            Self::Query => write!(f, "query"),
        }
    }
}

/// kill 命令配置
///
/// 该结构体包含了 kill 命令运行所需的所有配置信息。
///
/// # 字段
///
/// - `signal`: 要发送的信号（默认为 SIGTERM）
/// - `targets`: 目标进程列表
/// - `list_signals`: 是否列出信号（`-l` 或 `-L` 选项）
/// - `list_format`: 信号列表的输出格式
/// - `query_signal`: 要查询的信号（用于 `-l SIGNAL` 格式）
/// - `verbose`: 是否启用详细输出
///
/// # 设计优势
///
/// - **类型安全**: 使用 `Option` 表示可选字段，避免使用魔法值
/// - **清晰的语义**: 字段名称清晰表达其用途
/// - **易于扩展**: 可以方便地添加新的配置选项
/// - **不可变性**: 配置一旦创建就不可修改，保证线程安全
///
/// # 示例
///
/// ```
/// use kill::types::{Config, Signal, StandardSignal, Target};
///
/// // 创建发送 SIGTERM 到进程 1234 的配置
/// let config = Config {
///     signal: Signal::Standard(StandardSignal::SIGTERM),
///     targets: vec![Target::Process(1234)],
///     list_signals: false,
///     list_format: None,
///     query_signal: None,
///     verbose: false,
///     print_pids: false,
///     require_handler: false,
///     queue_value: None,
///     all: false,
///     timeout: None,
/// };
/// ```
#[derive(Debug, Clone)]
pub struct Config {
    /// 要发送的信号（默认为 SIGTERM）
    pub signal: Signal,

    /// 目标进程列表
    ///
    /// 可以包含单个进程、进程组或特殊目标（如所有进程）
    pub targets: Vec<Target>,

    /// 是否列出信号
    ///
    /// 当设置为 `true` 时，程序将列出所有可用信号而不是发送信号
    pub list_signals: bool,

    /// 信号列表的输出格式
    ///
    /// 仅在 `list_signals` 为 `true` 时有效
    pub list_format: Option<ListFormat>,

    /// 要查询的信号
    ///
    /// 用于 `-l SIGNAL` 格式，查询特定信号的名称
    pub query_signal: Option<Signal>,

    /// 是否启用详细输出
    ///
    /// 当设置为 `true` 时，程序将输出更多信息（如成功发送的信号）
    pub verbose: bool,

    /// 是否仅打印 PID 而不发送信号
    ///
    /// 当设置为 `true` 时，程序将仅打印目标进程的 PID，而不实际发送信号
    pub print_pids: bool,

    /// 是否要求信号处理器存在
    ///
    /// 当设置为 `true` 时，只有当目标进程有信号处理器时才发送信号
    pub require_handler: bool,

    /// 使用 sigqueue 发送信号时传递的值
    ///
    /// 当设置为 `Some(value)` 时，使用 sigqueue(2) 而不是 kill(2) 发送信号，
    /// 并将 value 作为数据传递给目标进程
    pub queue_value: Option<i32>,

    /// 是否不限制按名称查找进程时的 UID
    ///
    /// 当设置为 `true` 时，按名称查找进程时不限制只查找当前用户的进程
    pub all: bool,

    /// 超时配置
    ///
    /// 当设置为 `Some((duration, signal))` 时，先发送初始信号，
    /// 等待指定的毫秒数后，如果进程仍然存在，则发送后续信号
    pub timeout: Option<(u64, Signal)>,
}

impl Config {
    /// 创建默认配置
    ///
    /// 默认配置使用 SIGTERM 信号，没有目标进程。
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Config, Signal, StandardSignal};
    ///
    /// let config = Config::new();
    /// assert_eq!(config.signal, Signal::Standard(StandardSignal::SIGTERM));
    /// assert!(config.targets.is_empty());
    /// assert!(!config.list_signals);
    /// assert!(!config.verbose);
    /// ```
    pub fn new() -> Self {
        Self {
            signal: Signal::Standard(StandardSignal::SIGTERM),
            targets: Vec::new(),
            list_signals: false,
            list_format: None,
            query_signal: None,
            verbose: false,
            print_pids: false,
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
        }
    }

    /// 检查是否为列表模式
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Config, ListFormat};
    ///
    /// let mut config = Config::new();
    /// assert!(!config.is_list_mode());
    ///
    /// config.list_signals = true;
    /// config.list_format = Some(ListFormat::Table);
    /// assert!(config.is_list_mode());
    /// ```
    #[inline]
    pub const fn is_list_mode(&self) -> bool {
        self.list_signals
    }

    /// 检查是否为查询模式
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Config, Signal, StandardSignal};
    ///
    /// let mut config = Config::new();
    /// assert!(!config.is_query_mode());
    ///
    /// config.query_signal = Some(Signal::Standard(StandardSignal::SIGTERM));
    /// assert!(config.is_query_mode());
    /// ```
    #[inline]
    pub const fn is_query_mode(&self) -> bool {
        self.query_signal.is_some()
    }

    /// 检查是否有目标进程
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Config, Target};
    ///
    /// let mut config = Config::new();
    /// assert!(!config.has_targets());
    ///
    /// config.targets.push(Target::Process(1234));
    /// assert!(config.has_targets());
    /// ```
    #[inline]
    pub fn has_targets(&self) -> bool {
        !self.targets.is_empty()
    }

    /// 验证配置的有效性
    ///
    /// # 返回
    ///
    /// - `Ok(())`: 配置有效
    /// - `Err(String)`: 配置无效，包含错误消息
    ///
    /// # 验证规则
    ///
    /// - 列表模式不需要目标进程
    /// - 查询模式不需要目标进程
    /// - 发送模式必须至少有一个目标进程
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{Config, Target};
    ///
    /// // 无目标的配置无效
    /// let config = Config::new();
    /// assert!(config.validate().is_err());
    ///
    /// // 有目标的配置有效
    /// let mut config = Config::new();
    /// config.targets.push(Target::Process(1234));
    /// assert!(config.validate().is_ok());
    ///
    /// // 列表模式不需要目标
    /// let mut config = Config::new();
    /// config.list_signals = true;
    /// assert!(config.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<(), String> {
        // 列表模式或查询模式不需要目标
        if self.is_list_mode() || self.is_query_mode() {
            return Ok(());
        }

        // 发送模式必须至少有一个目标
        if !self.has_targets() {
            return Err("not enough arguments".to_string());
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

/// 信号发送错误
///
/// 该枚举表示发送信号时可能发生的各种错误。
///
/// # 变体
///
/// - [`ProcessNotFound`](SendError::ProcessNotFound): 进程不存在
/// - [`PermissionDenied`](SendError::PermissionDenied): 权限不足
/// - [`InvalidSignal`](SendError::InvalidSignal): 无效的信号
/// - [`InvalidPid`](SendError::InvalidPid): 无效的 PID
/// - [`SystemError`](SendError::SystemError): 系统错误
///
/// # 设计优势
///
/// - **类型安全**: 明确区分不同类型的错误
/// - **丰富信息**: 每个错误都包含详细的上下文信息
/// - **易于处理**: 可以针对不同错误类型采取不同的处理策略
/// - **可扩展**: 可以方便地添加新的错误类型
///
/// # 示例
///
/// ```
/// use kill::types::SendError;
///
/// let error = SendError::ProcessNotFound { pid: 1234 };
/// assert_eq!(error.to_string(), "No such process");
///
/// let error = SendError::PermissionDenied { pid: 1 };
/// assert_eq!(error.to_string(), "Operation not permitted");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    /// 进程不存在
    ///
    /// 当尝试向不存在的进程发送信号时返回此错误。
    /// 对应 POSIX errno: ESRCH (No such process)
    ProcessNotFound {
        /// 不存在的进程 ID
        pid: i32,
    },

    /// 权限不足
    ///
    /// 当没有权限向目标进程发送信号时返回此错误。
    /// 对应 POSIX errno: EPERM (Operation not permitted)
    PermissionDenied {
        /// 目标进程 ID
        pid: i32,
    },

    /// 无效的信号
    ///
    /// 当信号编号无效时返回此错误。
    /// 对应 POSIX errno: EINVAL (Invalid argument)
    InvalidSignal {
        /// 无效的信号编号
        signal: i32,
    },

    /// 无效的 PID
    ///
    /// 当 PID 参数无效时返回此错误。
    /// 对应 POSIX errno: EINVAL (Invalid argument)
    InvalidPid {
        /// 无效的 PID
        pid: i32,
    },

    /// 系统错误
    ///
    /// 当发生其他系统错误时返回此错误。
    SystemError {
        /// 错误代码（errno）
        errno: i32,
        /// 错误消息
        message: String,
    },
}

impl SendError {
    /// 从 errno 创建错误
    ///
    /// 根据 POSIX errno 值创建相应的错误类型。
    ///
    /// # 参数
    ///
    /// - `errno`: POSIX errno 值
    /// - `pid`: 目标进程 ID
    /// - `signal`: 信号编号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::SendError;
    ///
    /// // ESRCH (3) - 进程不存在
    /// let error = SendError::from_errno(3, 1234, 15);
    /// assert!(matches!(error, SendError::ProcessNotFound { pid: 1234 }));
    ///
    /// // EPERM (1) - 权限不足
    /// let error = SendError::from_errno(1, 1, 15);
    /// assert!(matches!(error, SendError::PermissionDenied { pid: 1 }));
    /// ```
    pub fn from_errno(errno: i32, pid: i32, signal: i32) -> Self {
        match errno {
            3 => Self::ProcessNotFound { pid },   // ESRCH
            1 => Self::PermissionDenied { pid },  // EPERM
            22 => Self::InvalidSignal { signal }, // EINVAL (invalid signal)
            _ => Self::SystemError {
                errno,
                message: format!("system error: errno {errno}"),
            },
        }
    }

    /// 返回错误代码
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::SendError;
    ///
    /// let error = SendError::ProcessNotFound { pid: 1234 };
    /// assert_eq!(error.errno(), 3); // ESRCH
    ///
    /// let error = SendError::PermissionDenied { pid: 1 };
    /// assert_eq!(error.errno(), 1); // EPERM
    /// ```
    pub const fn errno(&self) -> i32 {
        match self {
            Self::ProcessNotFound { .. } => 3,  // ESRCH
            Self::PermissionDenied { .. } => 1, // EPERM
            Self::InvalidSignal { .. } => 22,   // EINVAL
            Self::InvalidPid { .. } => 22,      // EINVAL
            Self::SystemError { errno, .. } => *errno,
        }
    }

    /// 检查是否为进程不存在错误
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::SendError;
    ///
    /// let error = SendError::ProcessNotFound { pid: 1234 };
    /// assert!(error.is_process_not_found());
    ///
    /// let error = SendError::PermissionDenied { pid: 1 };
    /// assert!(!error.is_process_not_found());
    /// ```
    #[inline]
    pub const fn is_process_not_found(&self) -> bool {
        matches!(self, Self::ProcessNotFound { .. })
    }

    /// 检查是否为权限不足错误
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::SendError;
    ///
    /// let error = SendError::PermissionDenied { pid: 1 };
    /// assert!(error.is_permission_denied());
    ///
    /// let error = SendError::ProcessNotFound { pid: 1234 };
    /// assert!(!error.is_permission_denied());
    /// ```
    #[inline]
    pub const fn is_permission_denied(&self) -> bool {
        matches!(self, Self::PermissionDenied { .. })
    }
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProcessNotFound { .. } => {
                write!(f, "No such process")
            }
            Self::PermissionDenied { .. } => {
                write!(f, "Operation not permitted")
            }
            Self::InvalidSignal { signal } => {
                write!(f, "unknown signal: {signal}")
            }
            Self::InvalidPid { pid } => {
                write!(f, "invalid PID: {pid}")
            }
            Self::SystemError { errno, message } => {
                write!(f, "{message} (errno: {errno})")
            }
        }
    }
}

impl std::error::Error for SendError {}

/// 信号发送结果
///
/// 该结构体表示向单个目标发送信号的结果。
///
/// # 字段
///
/// - `target`: 目标进程
/// - `signal`: 发送的信号
/// - `result`: 发送结果（成功或失败）
///
/// # 设计优势
///
/// - **完整信息**: 包含目标、信号和结果的完整信息
/// - **类型安全**: 使用 `Result` 类型表示成功或失败
/// - **易于处理**: 可以方便地检查和处理结果
/// - **可扩展**: 可以添加更多字段（如时间戳等）
///
/// # 示例
///
/// ```
/// use kill::types::{SendResult, Target, Signal, StandardSignal};
///
/// // 成功的结果
/// let result = SendResult {
///     target: Target::Process(1234),
///     signal: Signal::Standard(StandardSignal::SIGTERM),
///     result: Ok(()),
/// };
/// assert!(result.is_success());
/// assert!(!result.is_failure());
///
/// // 失败的结果
/// use kill::types::SendError;
/// let result = SendResult {
///     target: Target::Process(1234),
///     signal: Signal::Standard(StandardSignal::SIGTERM),
///     result: Err(SendError::ProcessNotFound { pid: 1234 }),
/// };
/// assert!(!result.is_success());
/// assert!(result.is_failure());
/// ```
#[derive(Debug, Clone)]
pub struct SendResult {
    /// 目标进程
    pub target: Target,

    /// 发送的信号
    pub signal: Signal,

    /// 发送结果
    ///
    /// - `Ok(())`: 成功发送信号
    /// - `Err(SendError)`: 发送失败，包含错误信息
    pub result: Result<(), SendError>,
}

impl SendResult {
    /// 创建成功的结果
    ///
    /// # 参数
    ///
    /// - `target`: 目标进程
    /// - `signal`: 发送的信号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{SendResult, Target, Signal, StandardSignal};
    ///
    /// let result = SendResult::success(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    /// );
    /// assert!(result.is_success());
    /// ```
    pub fn success(target: Target, signal: Signal) -> Self {
        Self {
            target,
            signal,
            result: Ok(()),
        }
    }

    /// 创建失败的结果
    ///
    /// # 参数
    ///
    /// - `target`: 目标进程
    /// - `signal`: 发送的信号
    /// - `error`: 错误信息
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{SendResult, Target, Signal, StandardSignal, SendError};
    ///
    /// let result = SendResult::failure(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    ///     SendError::ProcessNotFound { pid: 1234 },
    /// );
    /// assert!(result.is_failure());
    /// ```
    pub fn failure(target: Target, signal: Signal, error: SendError) -> Self {
        Self {
            target,
            signal,
            result: Err(error),
        }
    }

    /// 检查是否成功
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{SendResult, Target, Signal, StandardSignal};
    ///
    /// let result = SendResult::success(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    /// );
    /// assert!(result.is_success());
    /// ```
    #[inline]
    pub const fn is_success(&self) -> bool {
        self.result.is_ok()
    }

    /// 检查是否失败
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{SendResult, Target, Signal, StandardSignal, SendError};
    ///
    /// let result = SendResult::failure(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    ///     SendError::ProcessNotFound { pid: 1234 },
    /// );
    /// assert!(result.is_failure());
    /// ```
    #[inline]
    pub const fn is_failure(&self) -> bool {
        self.result.is_err()
    }

    /// 获取错误（如果失败）
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{SendResult, Target, Signal, StandardSignal, SendError};
    ///
    /// let result = SendResult::failure(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    ///     SendError::ProcessNotFound { pid: 1234 },
    /// );
    ///
    /// let error = result.error().unwrap();
    /// assert!(error.is_process_not_found());
    /// ```
    #[inline]
    pub fn error(&self) -> Option<&SendError> {
        self.result.as_ref().err()
    }

    /// 获取目标 PID
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{SendResult, Target, Signal, StandardSignal};
    ///
    /// let result = SendResult::success(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    /// );
    /// assert_eq!(result.target_pid(), 1234);
    /// ```
    #[inline]
    pub const fn target_pid(&self) -> i32 {
        self.target.as_pid()
    }

    /// 获取信号编号
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::types::{SendResult, Target, Signal, StandardSignal};
    ///
    /// let result = SendResult::success(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    /// );
    /// assert_eq!(result.signal_number(), 15);
    /// ```
    #[inline]
    pub const fn signal_number(&self) -> i32 {
        self.signal.number()
    }
}

impl fmt::Display for SendResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.result {
            Ok(()) => write!(
                f,
                "successfully sent {} to {}",
                self.signal.name(),
                self.target
            ),
            Err(error) => write!(
                f,
                "failed to send {} to {}: {}",
                self.signal.name(),
                self.target,
                error
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Operation 枚举测试
    #[test]
    fn test_operation_default() {
        let op = Operation::default();
        assert_eq!(op, Operation::SendSignal);
    }

    #[test]
    fn test_operation_is_send_signal() {
        assert!(Operation::SendSignal.is_send_signal());
        assert!(!Operation::ListSignals.is_send_signal());
        assert!(!Operation::ListSignalsTable.is_send_signal());
        assert!(!Operation::QuerySignal("TERM".to_string()).is_send_signal());
        assert!(!Operation::ShowPid.is_send_signal());
    }

    #[test]
    fn test_operation_is_list_signals() {
        assert!(!Operation::SendSignal.is_list_signals());
        assert!(Operation::ListSignals.is_list_signals());
        assert!(Operation::ListSignalsTable.is_list_signals());
        assert!(!Operation::QuerySignal("TERM".to_string()).is_list_signals());
        assert!(!Operation::ShowPid.is_list_signals());
    }

    #[test]
    fn test_operation_is_query_signal() {
        assert!(!Operation::SendSignal.is_query_signal());
        assert!(!Operation::ListSignals.is_query_signal());
        assert!(!Operation::ListSignalsTable.is_query_signal());
        assert!(Operation::QuerySignal("TERM".to_string()).is_query_signal());
        assert!(!Operation::ShowPid.is_query_signal());
    }

    #[test]
    fn test_operation_is_show_pid() {
        assert!(!Operation::SendSignal.is_show_pid());
        assert!(!Operation::ListSignals.is_show_pid());
        assert!(!Operation::ListSignalsTable.is_show_pid());
        assert!(!Operation::QuerySignal("TERM".to_string()).is_show_pid());
        assert!(Operation::ShowPid.is_show_pid());
    }

    #[test]
    fn test_operation_display() {
        assert_eq!(format!("{}", Operation::SendSignal), "send signal");
        assert_eq!(format!("{}", Operation::ListSignals), "list signals");
        assert_eq!(
            format!("{}", Operation::ListSignalsTable),
            "list signals (table)"
        );
        assert_eq!(
            format!("{}", Operation::QuerySignal("TERM".to_string())),
            "query signal: TERM"
        );
        assert_eq!(format!("{}", Operation::ShowPid), "show PID");
    }

    #[test]
    fn test_operation_equality() {
        assert_eq!(Operation::SendSignal, Operation::SendSignal);
        assert_eq!(Operation::ListSignals, Operation::ListSignals);
        assert_eq!(
            Operation::QuerySignal("TERM".to_string()),
            Operation::QuerySignal("TERM".to_string())
        );
        assert_ne!(Operation::SendSignal, Operation::ListSignals);
        assert_ne!(
            Operation::QuerySignal("TERM".to_string()),
            Operation::QuerySignal("KILL".to_string())
        );
    }

    #[test]
    fn test_operation_clone() {
        let op1 = Operation::QuerySignal("TERM".to_string());
        let op2 = op1.clone();
        assert_eq!(op1, op2);
    }

    // Signal::default 测试
    #[test]
    fn test_signal_default() {
        let sig = Signal::default();
        assert_eq!(sig, Signal::Standard(StandardSignal::SIGTERM));
        assert_eq!(sig.number(), 15);
    }

    #[test]
    fn test_signal_numbers() {
        assert_eq!(StandardSignal::SIGHUP as i32, 1);
        assert_eq!(StandardSignal::SIGINT as i32, 2);
        assert_eq!(StandardSignal::SIGQUIT as i32, 3);
        assert_eq!(StandardSignal::SIGILL as i32, 4);
        assert_eq!(StandardSignal::SIGTRAP as i32, 5);
        assert_eq!(StandardSignal::SIGABRT as i32, 6);
        assert_eq!(StandardSignal::SIGBUS as i32, 7);
        assert_eq!(StandardSignal::SIGFPE as i32, 8);
        assert_eq!(StandardSignal::SIGKILL as i32, 9);
        assert_eq!(StandardSignal::SIGUSR1 as i32, 10);
        assert_eq!(StandardSignal::SIGSEGV as i32, 11);
        assert_eq!(StandardSignal::SIGUSR2 as i32, 12);
        assert_eq!(StandardSignal::SIGPIPE as i32, 13);
        assert_eq!(StandardSignal::SIGALRM as i32, 14);
        assert_eq!(StandardSignal::SIGTERM as i32, 15);
        assert_eq!(StandardSignal::SIGSTKFLT as i32, 16);
        assert_eq!(StandardSignal::SIGCHLD as i32, 17);
        assert_eq!(StandardSignal::SIGCONT as i32, 18);
        assert_eq!(StandardSignal::SIGSTOP as i32, 19);
        assert_eq!(StandardSignal::SIGTSTP as i32, 20);
        assert_eq!(StandardSignal::SIGTTIN as i32, 21);
        assert_eq!(StandardSignal::SIGTTOU as i32, 22);
        assert_eq!(StandardSignal::SIGURG as i32, 23);
        assert_eq!(StandardSignal::SIGXCPU as i32, 24);
        assert_eq!(StandardSignal::SIGXFSZ as i32, 25);
        assert_eq!(StandardSignal::SIGVTALRM as i32, 26);
        assert_eq!(StandardSignal::SIGPROF as i32, 27);
        assert_eq!(StandardSignal::SIGWINCH as i32, 28);
        assert_eq!(StandardSignal::SIGIO as i32, 29);
        assert_eq!(StandardSignal::SIGPWR as i32, 30);
        assert_eq!(StandardSignal::SIGSYS as i32, 31);
    }

    #[test]
    fn test_signal_number_method() {
        assert_eq!(StandardSignal::SIGTERM.number(), 15);
        assert_eq!(StandardSignal::SIGKILL.number(), 9);
        assert_eq!(StandardSignal::SIGHUP.number(), 1);
    }

    #[test]
    fn test_signal_names() {
        assert_eq!(StandardSignal::SIGTERM.name(), "SIGTERM");
        assert_eq!(StandardSignal::SIGKILL.name(), "SIGKILL");
        assert_eq!(StandardSignal::SIGHUP.name(), "SIGHUP");
    }

    #[test]
    fn test_signal_short_names() {
        assert_eq!(StandardSignal::SIGTERM.short_name(), "TERM");
        assert_eq!(StandardSignal::SIGKILL.short_name(), "KILL");
        assert_eq!(StandardSignal::SIGHUP.short_name(), "HUP");
    }

    #[test]
    fn test_signal_descriptions() {
        assert_eq!(StandardSignal::SIGTERM.description(), "Termination");
        assert_eq!(StandardSignal::SIGKILL.description(), "Kill");
        assert_eq!(StandardSignal::SIGHUP.description(), "Hangup");
    }

    #[test]
    fn test_signal_display() {
        assert_eq!(format!("{}", StandardSignal::SIGTERM), "SIGTERM");
        assert_eq!(format!("{}", StandardSignal::SIGKILL), "SIGKILL");
    }

    #[test]
    fn test_signal_debug() {
        assert_eq!(format!("{:?}", StandardSignal::SIGTERM), "SIGTERM");
    }

    #[test]
    fn test_signal_equality() {
        assert_eq!(StandardSignal::SIGTERM, StandardSignal::SIGTERM);
        assert_ne!(StandardSignal::SIGTERM, StandardSignal::SIGKILL);
    }

    #[test]
    fn test_signal_copy() {
        let sig1 = StandardSignal::SIGTERM;
        let sig2 = sig1;
        assert_eq!(sig1, sig2);
    }
    // Signal 枚举测试
    #[test]
    fn test_signal_standard_number() {
        let sig = Signal::Standard(StandardSignal::SIGTERM);
        assert_eq!(sig.number(), 15);

        let sig = Signal::Standard(StandardSignal::SIGKILL);
        assert_eq!(sig.number(), 9);
    }

    #[test]
    fn test_signal_realtime_number() {
        let sig = Signal::Realtime(0);
        assert_eq!(sig.number(), 34); // SIGRTMIN

        let sig = Signal::Realtime(5);
        assert_eq!(sig.number(), 39); // SIGRTMIN + 5

        let sig = Signal::Realtime(31);
        assert_eq!(sig.number(), 65); // SIGRTMAX
    }

    #[test]
    fn test_signal_standard_name() {
        let sig = Signal::Standard(StandardSignal::SIGTERM);
        assert_eq!(sig.name(), "SIGTERM");

        let sig = Signal::Standard(StandardSignal::SIGKILL);
        assert_eq!(sig.name(), "SIGKILL");
    }

    #[test]
    fn test_signal_realtime_name() {
        let sig = Signal::Realtime(0);
        assert_eq!(sig.name(), "SIGRTMIN");

        let sig = Signal::Realtime(5);
        assert_eq!(sig.name(), "SIGRTMIN+5");

        let sig = Signal::Realtime(31);
        assert_eq!(sig.name(), "SIGRTMIN+31");
    }

    #[test]
    fn test_signal_short_name() {
        let sig = Signal::Standard(StandardSignal::SIGTERM);
        assert_eq!(sig.short_name(), "TERM");

        let sig = Signal::Realtime(0);
        assert_eq!(sig.short_name(), "RTMIN");

        let sig = Signal::Realtime(5);
        assert_eq!(sig.short_name(), "RTMIN+5");
    }

    #[test]
    fn test_signal_description() {
        let sig = Signal::Standard(StandardSignal::SIGTERM);
        assert_eq!(sig.description(), "Termination");

        let sig = Signal::Realtime(5);
        assert_eq!(sig.description(), "Real-time signal 5");
    }

    #[test]
    fn test_signal_is_standard() {
        let sig = Signal::Standard(StandardSignal::SIGTERM);
        assert!(sig.is_standard());
        assert!(!sig.is_realtime());
    }

    #[test]
    fn test_signal_is_realtime() {
        let sig = Signal::Realtime(5);
        assert!(sig.is_realtime());
        assert!(!sig.is_standard());
    }

    #[test]
    fn test_signal_enum_display() {
        let sig = Signal::Standard(StandardSignal::SIGTERM);
        assert_eq!(format!("{sig}"), "SIGTERM");

        let sig = Signal::Realtime(0);
        assert_eq!(format!("{sig}"), "SIGRTMIN");

        let sig = Signal::Realtime(5);
        assert_eq!(format!("{sig}"), "SIGRTMIN+5");
    }

    #[test]
    fn test_signal_enum_debug() {
        let sig = Signal::Standard(StandardSignal::SIGTERM);
        assert!(format!("{sig:?}").contains("Standard"));

        let sig = Signal::Realtime(5);
        assert!(format!("{sig:?}").contains("Realtime"));
    }

    #[test]
    fn test_signal_enum_equality() {
        let sig1 = Signal::Standard(StandardSignal::SIGTERM);
        let sig2 = Signal::Standard(StandardSignal::SIGTERM);
        assert_eq!(sig1, sig2);

        let sig3 = Signal::Standard(StandardSignal::SIGKILL);
        assert_ne!(sig1, sig3);

        let sig4 = Signal::Realtime(5);
        let sig5 = Signal::Realtime(5);
        assert_eq!(sig4, sig5);

        let sig6 = Signal::Realtime(10);
        assert_ne!(sig4, sig6);
    }

    #[test]
    fn test_signal_from_standard() {
        let sig: Signal = StandardSignal::SIGTERM.into();
        assert_eq!(sig, Signal::Standard(StandardSignal::SIGTERM));
        assert_eq!(sig.number(), 15);
    }

    #[test]
    fn test_signal_copy_trait() {
        let sig1 = Signal::Standard(StandardSignal::SIGTERM);
        let sig2 = sig1;
        assert_eq!(sig1, sig2);

        let sig3 = Signal::Realtime(5);
        let sig4 = sig3;
        assert_eq!(sig3, sig4);
    }

    #[test]
    fn test_signal_constants() {
        assert_eq!(Signal::SIGRTMIN, 34);
        assert_eq!(Signal::SIGRTMAX_OFFSET, 31);
    }

    // Target 枚举测试
    #[test]
    fn test_target_parse_process() {
        let target = Target::parse(1234).unwrap();
        assert_eq!(target, Target::Process(1234));
        assert_eq!(target.as_pid(), 1234);
    }

    #[test]
    fn test_target_parse_all_processes() {
        let target = Target::parse(-1).unwrap();
        assert_eq!(target, Target::AllProcesses);
        assert_eq!(target.as_pid(), -1);
    }

    #[test]
    fn test_target_parse_process_group() {
        let target = Target::parse(-5678).unwrap();
        assert_eq!(target, Target::ProcessGroup(5678));
        assert_eq!(target.as_pid(), -5678);
    }

    #[test]
    fn test_target_parse_zero_current_process_group() {
        // PID=0 表示当前进程组，是有效的
        let result = Target::parse(0);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Target::CurrentProcessGroup);
    }

    #[test]
    fn test_target_as_pid() {
        assert_eq!(Target::Process(1234).as_pid(), 1234);
        assert_eq!(Target::CurrentProcessGroup.as_pid(), 0);
        assert_eq!(Target::ProcessGroup(5678).as_pid(), -5678);
        assert_eq!(Target::AllProcesses.as_pid(), -1);
    }

    #[test]
    fn test_target_is_process() {
        assert!(Target::Process(1234).is_process());
        assert!(!Target::ProcessGroup(5678).is_process());
        assert!(!Target::AllProcesses.is_process());
    }

    #[test]
    fn test_target_is_process_group() {
        assert!(!Target::Process(1234).is_process_group());
        assert!(Target::ProcessGroup(5678).is_process_group());
        assert!(!Target::AllProcesses.is_process_group());
    }

    #[test]
    fn test_target_is_all_processes() {
        assert!(!Target::Process(1234).is_all_processes());
        assert!(!Target::ProcessGroup(5678).is_all_processes());
        assert!(Target::AllProcesses.is_all_processes());
    }

    #[test]
    fn test_target_display() {
        assert_eq!(format!("{}", Target::Process(1234)), "process 1234");
        assert_eq!(
            format!("{}", Target::ProcessGroup(5678)),
            "process group 5678"
        );
        assert_eq!(format!("{}", Target::AllProcesses), "all processes");
    }

    // SendResult 结构体测试
    #[test]
    fn test_send_result_success() {
        let result = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        assert!(result.is_success());
        assert!(!result.is_failure());
        assert!(result.error().is_none());
        assert_eq!(result.target_pid(), 1234);
        assert_eq!(result.signal_number(), 15);
    }

    #[test]
    fn test_send_result_failure() {
        let result = SendResult::failure(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
            SendError::ProcessNotFound { pid: 1234 },
        );

        assert!(!result.is_success());
        assert!(result.is_failure());
        assert!(result.error().is_some());
        assert_eq!(result.target_pid(), 1234);
        assert_eq!(result.signal_number(), 15);
    }

    #[test]
    fn test_send_result_error() {
        let result = SendResult::failure(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
            SendError::ProcessNotFound { pid: 1234 },
        );

        let error = result.error().unwrap();
        assert!(error.is_process_not_found());
    }

    #[test]
    fn test_send_result_display_success() {
        let result = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        let display = format!("{result}");
        assert!(display.contains("successfully"));
        assert!(display.contains("SIGTERM"));
        assert!(display.contains("1234"));
    }

    #[test]
    fn test_send_result_display_failure() {
        let result = SendResult::failure(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
            SendError::ProcessNotFound { pid: 1234 },
        );

        let display = format!("{result}");
        assert!(display.contains("failed"));
        assert!(display.contains("SIGTERM"));
        assert!(display.contains("1234"));
        assert!(display.contains("No such process"));
    }

    #[test]
    fn test_send_result_debug() {
        let result = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        let debug_str = format!("{result:?}");
        assert!(debug_str.contains("SendResult"));
        assert!(debug_str.contains("target"));
        assert!(debug_str.contains("signal"));
    }

    #[test]
    fn test_send_result_clone() {
        let result1 = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        let result2 = result1.clone();
        assert_eq!(result1.target_pid(), result2.target_pid());
        assert_eq!(result1.signal_number(), result2.signal_number());
        assert_eq!(result1.is_success(), result2.is_success());
    }

    #[test]
    fn test_send_result_with_process_group() {
        let result = SendResult::success(
            Target::ProcessGroup(5678),
            Signal::Standard(StandardSignal::SIGKILL),
        );

        assert_eq!(result.target_pid(), -5678);
        assert_eq!(result.signal_number(), 9);
    }

    #[test]
    fn test_send_result_with_all_processes() {
        let result = SendResult::success(
            Target::AllProcesses,
            Signal::Standard(StandardSignal::SIGHUP),
        );

        assert_eq!(result.target_pid(), -1);
        assert_eq!(result.signal_number(), 1);
    }

    #[test]
    fn test_send_result_with_realtime_signal() {
        let result = SendResult::success(Target::Process(1234), Signal::Realtime(5));

        assert_eq!(result.signal_number(), 39); // SIGRTMIN(34) + 5
    }

    #[test]
    fn test_send_result_permission_denied() {
        let result = SendResult::failure(
            Target::Process(1),
            Signal::Standard(StandardSignal::SIGTERM),
            SendError::PermissionDenied { pid: 1 },
        );

        assert!(result.is_failure());
        let error = result.error().unwrap();
        assert!(error.is_permission_denied());
    }

    #[test]
    fn test_send_result_multiple_errors() {
        let errors = vec![
            SendError::ProcessNotFound { pid: 1234 },
            SendError::PermissionDenied { pid: 1 },
            SendError::InvalidSignal { signal: 999 },
        ];

        for error in errors {
            let result = SendResult::failure(
                Target::Process(1234),
                Signal::Standard(StandardSignal::SIGTERM),
                error.clone(),
            );
            assert!(result.is_failure());
            assert!(result.error().is_some());
        }
    }
    fn test_target_debug() {
        assert!(format!("{:?}", Target::Process(1234)).contains("Process"));
        assert!(format!("{:?}", Target::ProcessGroup(5678)).contains("ProcessGroup"));
        assert!(format!("{:?}", Target::AllProcesses).contains("AllProcesses"));
    }

    #[test]
    fn test_target_equality() {
        assert_eq!(Target::Process(1234), Target::Process(1234));
        assert_ne!(Target::Process(1234), Target::Process(5678));

        assert_eq!(Target::ProcessGroup(1234), Target::ProcessGroup(1234));
        assert_ne!(Target::ProcessGroup(1234), Target::ProcessGroup(5678));

        assert_eq!(Target::AllProcesses, Target::AllProcesses);
        assert_ne!(Target::Process(1234), Target::AllProcesses);
    }

    #[test]
    fn test_target_copy() {
        let target1 = Target::Process(1234);
        let target2 = target1;
        assert_eq!(target1, target2);
    }

    // SendError 枚举测试
    #[test]
    fn test_send_error_process_not_found() {
        let error = SendError::ProcessNotFound { pid: 1234 };
        assert_eq!(error.to_string(), "No such process");
        assert_eq!(error.errno(), 3);
        assert!(error.is_process_not_found());
        assert!(!error.is_permission_denied());
    }

    #[test]
    fn test_send_error_permission_denied() {
        let error = SendError::PermissionDenied { pid: 1 };
        assert_eq!(error.to_string(), "Operation not permitted");
        assert_eq!(error.errno(), 1);
        assert!(error.is_permission_denied());
        assert!(!error.is_process_not_found());
    }

    #[test]
    fn test_send_error_invalid_signal() {
        let error = SendError::InvalidSignal { signal: 999 };
        assert_eq!(error.to_string(), "unknown signal: 999");
        assert_eq!(error.errno(), 22);
        assert!(!error.is_process_not_found());
        assert!(!error.is_permission_denied());
    }

    #[test]
    fn test_send_error_invalid_pid() {
        let error = SendError::InvalidPid { pid: 0 };
        assert_eq!(error.to_string(), "invalid PID: 0");
        assert_eq!(error.errno(), 22);
    }

    #[test]
    fn test_send_error_system_error() {
        let error = SendError::SystemError {
            errno: 5,
            message: "I/O error".to_string(),
        };
        assert_eq!(error.to_string(), "I/O error (errno: 5)");
        assert_eq!(error.errno(), 5);
    }

    #[test]
    fn test_send_error_from_errno_esrch() {
        let error = SendError::from_errno(3, 1234, 15);
        assert!(matches!(error, SendError::ProcessNotFound { pid: 1234 }));
        assert_eq!(error.errno(), 3);
    }

    #[test]
    fn test_send_error_from_errno_eperm() {
        let error = SendError::from_errno(1, 1, 15);
        assert!(matches!(error, SendError::PermissionDenied { pid: 1 }));
        assert_eq!(error.errno(), 1);
    }

    #[test]
    fn test_send_error_from_errno_einval() {
        let error = SendError::from_errno(22, 1234, 999);
        assert!(matches!(error, SendError::InvalidSignal { signal: 999 }));
        assert_eq!(error.errno(), 22);
    }

    #[test]
    fn test_send_error_from_errno_other() {
        let error = SendError::from_errno(5, 1234, 15);
        assert!(matches!(error, SendError::SystemError { errno: 5, .. }));
        assert_eq!(error.errno(), 5);
    }

    #[test]
    fn test_send_error_debug() {
        let error = SendError::ProcessNotFound { pid: 1234 };
        let debug_str = format!("{error:?}");
        assert!(debug_str.contains("ProcessNotFound"));
        assert!(debug_str.contains("1234"));
    }

    #[test]
    fn test_send_error_clone() {
        let error1 = SendError::ProcessNotFound { pid: 1234 };
        let error2 = error1.clone();
        assert_eq!(error1, error2);
    }

    #[test]
    fn test_send_error_equality() {
        let error1 = SendError::ProcessNotFound { pid: 1234 };
        let error2 = SendError::ProcessNotFound { pid: 1234 };
        let error3 = SendError::ProcessNotFound { pid: 5678 };

        assert_eq!(error1, error2);
        assert_ne!(error1, error3);
    }

    #[test]
    fn test_send_error_is_std_error() {
        let error = SendError::ProcessNotFound { pid: 1234 };
        // 测试是否实现了 std::error::Error trait
        let _: &dyn std::error::Error = &error;
    }
    fn test_target_parse_edge_cases() {
        // 最大正数 PID
        assert_eq!(Target::parse(i32::MAX).unwrap(), Target::Process(i32::MAX));

        // 最小负数（除了 -1）
        assert_eq!(Target::parse(-2).unwrap(), Target::ProcessGroup(2));

        // 大的负数
        assert_eq!(
            Target::parse(-999999).unwrap(),
            Target::ProcessGroup(999999)
        );
    }

    // ListFormat 枚举测试
    #[test]
    fn test_list_format_is_table() {
        assert!(ListFormat::Table.is_table());
        assert!(!ListFormat::OneLine.is_table());
        assert!(!ListFormat::Query.is_table());
    }

    #[test]
    fn test_list_format_is_one_line() {
        assert!(!ListFormat::Table.is_one_line());
        assert!(ListFormat::OneLine.is_one_line());
        assert!(!ListFormat::Query.is_one_line());
    }

    #[test]
    fn test_list_format_is_query() {
        assert!(!ListFormat::Table.is_query());
        assert!(!ListFormat::OneLine.is_query());
        assert!(ListFormat::Query.is_query());
    }

    #[test]
    fn test_list_format_display() {
        assert_eq!(format!("{}", ListFormat::Table), "table");
        assert_eq!(format!("{}", ListFormat::OneLine), "one-line");
        assert_eq!(format!("{}", ListFormat::Query), "query");
    }

    #[test]
    fn test_list_format_debug() {
        assert!(format!("{:?}", ListFormat::Table).contains("Table"));
        assert!(format!("{:?}", ListFormat::OneLine).contains("OneLine"));
        assert!(format!("{:?}", ListFormat::Query).contains("Query"));
    }

    #[test]
    fn test_list_format_equality() {
        assert_eq!(ListFormat::Table, ListFormat::Table);
        assert_eq!(ListFormat::OneLine, ListFormat::OneLine);
        assert_eq!(ListFormat::Query, ListFormat::Query);

        assert_ne!(ListFormat::Table, ListFormat::OneLine);
        assert_ne!(ListFormat::OneLine, ListFormat::Query);
        assert_ne!(ListFormat::Table, ListFormat::Query);
    }

    #[test]
    fn test_list_format_copy() {
        let format1 = ListFormat::Table;
        let format2 = format1;
        assert_eq!(format1, format2);
    }

    // Config 结构体测试
    #[test]
    fn test_config_new() {
        let config = Config::new();
        assert_eq!(config.signal, Signal::Standard(StandardSignal::SIGTERM));
        assert!(config.targets.is_empty());
        assert!(!config.list_signals);
        assert!(config.list_format.is_none());
        assert!(config.query_signal.is_none());
        assert!(!config.verbose);
    }

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.signal, Signal::Standard(StandardSignal::SIGTERM));
        assert!(config.targets.is_empty());
    }

    #[test]
    fn test_config_is_list_mode() {
        let mut config = Config::new();
        assert!(!config.is_list_mode());

        config.list_signals = true;
        assert!(config.is_list_mode());
    }

    #[test]
    fn test_config_is_query_mode() {
        let mut config = Config::new();
        assert!(!config.is_query_mode());

        config.query_signal = Some(Signal::Standard(StandardSignal::SIGTERM));
        assert!(config.is_query_mode());
    }

    #[test]
    fn test_config_has_targets() {
        let mut config = Config::new();
        assert!(!config.has_targets());

        config.targets.push(Target::Process(1234));
        assert!(config.has_targets());

        config.targets.push(Target::Process(5678));
        assert!(config.has_targets());
    }

    #[test]
    fn test_config_validate_no_targets() {
        let config = Config::new();
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not enough arguments"));
    }

    #[test]
    fn test_config_validate_with_targets() {
        let mut config = Config::new();
        config.targets.push(Target::Process(1234));
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validate_list_mode() {
        let mut config = Config::new();
        config.list_signals = true;
        config.list_format = Some(ListFormat::Table);
        // 列表模式不需要目标
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validate_query_mode() {
        let mut config = Config::new();
        config.query_signal = Some(Signal::Standard(StandardSignal::SIGTERM));
        // 查询模式不需要目标
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_clone() {
        let mut config = Config::new();
        config.signal = Signal::Standard(StandardSignal::SIGKILL);
        config.targets.push(Target::Process(1234));
        config.verbose = true;

        let cloned = config.clone();
        assert_eq!(cloned.signal, config.signal);
        assert_eq!(cloned.targets, config.targets);
        assert_eq!(cloned.verbose, config.verbose);
    }

    #[test]
    fn test_config_debug() {
        let config = Config::new();
        let debug_str = format!("{config:?}");
        assert!(debug_str.contains("Config"));
        assert!(debug_str.contains("signal"));
        assert!(debug_str.contains("targets"));
    }

    #[test]
    fn test_config_multiple_targets() {
        let mut config = Config::new();
        config.targets.push(Target::Process(1234));
        config.targets.push(Target::ProcessGroup(5678));
        config.targets.push(Target::AllProcesses);

        assert_eq!(config.targets.len(), 3);
        assert!(config.has_targets());
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_with_realtime_signal() {
        let mut config = Config::new();
        config.signal = Signal::Realtime(5);
        config.targets.push(Target::Process(1234));

        assert_eq!(config.signal, Signal::Realtime(5));
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_list_and_query_mode() {
        let mut config = Config::new();
        config.list_signals = true;
        config.query_signal = Some(Signal::Standard(StandardSignal::SIGTERM));

        // 同时是列表模式和查询模式
        assert!(config.is_list_mode());
        assert!(config.is_query_mode());
        assert!(config.validate().is_ok());
    }
}

#[test]
fn test_standard_signal_from_number() {
    // 测试所有有效的信号编号
    assert_eq!(StandardSignal::from_number(1), Some(StandardSignal::SIGHUP));
    assert_eq!(StandardSignal::from_number(2), Some(StandardSignal::SIGINT));
    assert_eq!(
        StandardSignal::from_number(3),
        Some(StandardSignal::SIGQUIT)
    );
    assert_eq!(StandardSignal::from_number(4), Some(StandardSignal::SIGILL));
    assert_eq!(
        StandardSignal::from_number(5),
        Some(StandardSignal::SIGTRAP)
    );
    assert_eq!(
        StandardSignal::from_number(6),
        Some(StandardSignal::SIGABRT)
    );
    assert_eq!(StandardSignal::from_number(7), Some(StandardSignal::SIGBUS));
    assert_eq!(StandardSignal::from_number(8), Some(StandardSignal::SIGFPE));
    assert_eq!(
        StandardSignal::from_number(9),
        Some(StandardSignal::SIGKILL)
    );
    assert_eq!(
        StandardSignal::from_number(10),
        Some(StandardSignal::SIGUSR1)
    );
    assert_eq!(
        StandardSignal::from_number(11),
        Some(StandardSignal::SIGSEGV)
    );
    assert_eq!(
        StandardSignal::from_number(12),
        Some(StandardSignal::SIGUSR2)
    );
    assert_eq!(
        StandardSignal::from_number(13),
        Some(StandardSignal::SIGPIPE)
    );
    assert_eq!(
        StandardSignal::from_number(14),
        Some(StandardSignal::SIGALRM)
    );
    assert_eq!(
        StandardSignal::from_number(15),
        Some(StandardSignal::SIGTERM)
    );
    assert_eq!(
        StandardSignal::from_number(16),
        Some(StandardSignal::SIGSTKFLT)
    );
    assert_eq!(
        StandardSignal::from_number(17),
        Some(StandardSignal::SIGCHLD)
    );
    assert_eq!(
        StandardSignal::from_number(18),
        Some(StandardSignal::SIGCONT)
    );
    assert_eq!(
        StandardSignal::from_number(19),
        Some(StandardSignal::SIGSTOP)
    );
    assert_eq!(
        StandardSignal::from_number(20),
        Some(StandardSignal::SIGTSTP)
    );
    assert_eq!(
        StandardSignal::from_number(21),
        Some(StandardSignal::SIGTTIN)
    );
    assert_eq!(
        StandardSignal::from_number(22),
        Some(StandardSignal::SIGTTOU)
    );
    assert_eq!(
        StandardSignal::from_number(23),
        Some(StandardSignal::SIGURG)
    );
    assert_eq!(
        StandardSignal::from_number(24),
        Some(StandardSignal::SIGXCPU)
    );
    assert_eq!(
        StandardSignal::from_number(25),
        Some(StandardSignal::SIGXFSZ)
    );
    assert_eq!(
        StandardSignal::from_number(26),
        Some(StandardSignal::SIGVTALRM)
    );
    assert_eq!(
        StandardSignal::from_number(27),
        Some(StandardSignal::SIGPROF)
    );
    assert_eq!(
        StandardSignal::from_number(28),
        Some(StandardSignal::SIGWINCH)
    );
    assert_eq!(StandardSignal::from_number(29), Some(StandardSignal::SIGIO));
    assert_eq!(
        StandardSignal::from_number(30),
        Some(StandardSignal::SIGPWR)
    );
    assert_eq!(
        StandardSignal::from_number(31),
        Some(StandardSignal::SIGSYS)
    );
}

#[test]
fn test_standard_signal_from_number_invalid() {
    // 测试无效的信号编号
    assert_eq!(StandardSignal::from_number(0), None);
    assert_eq!(StandardSignal::from_number(32), None);
    assert_eq!(StandardSignal::from_number(33), None);
    assert_eq!(StandardSignal::from_number(-1), None);
    assert_eq!(StandardSignal::from_number(100), None);
}

#[test]
fn test_standard_signal_from_name_full() {
    // 测试完整名称（大写）
    assert_eq!(
        StandardSignal::from_name("SIGTERM"),
        Some(StandardSignal::SIGTERM)
    );
    assert_eq!(
        StandardSignal::from_name("SIGKILL"),
        Some(StandardSignal::SIGKILL)
    );
    assert_eq!(
        StandardSignal::from_name("SIGHUP"),
        Some(StandardSignal::SIGHUP)
    );
    assert_eq!(
        StandardSignal::from_name("SIGINT"),
        Some(StandardSignal::SIGINT)
    );
    assert_eq!(
        StandardSignal::from_name("SIGQUIT"),
        Some(StandardSignal::SIGQUIT)
    );
}

#[test]
fn test_standard_signal_from_name_short() {
    // 测试短名称（大写）
    assert_eq!(
        StandardSignal::from_name("TERM"),
        Some(StandardSignal::SIGTERM)
    );
    assert_eq!(
        StandardSignal::from_name("KILL"),
        Some(StandardSignal::SIGKILL)
    );
    assert_eq!(
        StandardSignal::from_name("HUP"),
        Some(StandardSignal::SIGHUP)
    );
    assert_eq!(
        StandardSignal::from_name("INT"),
        Some(StandardSignal::SIGINT)
    );
    assert_eq!(
        StandardSignal::from_name("QUIT"),
        Some(StandardSignal::SIGQUIT)
    );
}

#[test]
fn test_standard_signal_from_name_case_insensitive() {
    // 测试不区分大小写
    assert_eq!(
        StandardSignal::from_name("sigterm"),
        Some(StandardSignal::SIGTERM)
    );
    assert_eq!(
        StandardSignal::from_name("SigTerm"),
        Some(StandardSignal::SIGTERM)
    );
    assert_eq!(
        StandardSignal::from_name("SIGTERM"),
        Some(StandardSignal::SIGTERM)
    );
    assert_eq!(
        StandardSignal::from_name("term"),
        Some(StandardSignal::SIGTERM)
    );
    assert_eq!(
        StandardSignal::from_name("Term"),
        Some(StandardSignal::SIGTERM)
    );
    assert_eq!(
        StandardSignal::from_name("TERM"),
        Some(StandardSignal::SIGTERM)
    );
}

#[test]
fn test_standard_signal_from_name_aliases() {
    // 测试别名
    assert_eq!(
        StandardSignal::from_name("SIGPOLL"),
        Some(StandardSignal::SIGIO)
    );
    assert_eq!(
        StandardSignal::from_name("POLL"),
        Some(StandardSignal::SIGIO)
    );
    assert_eq!(
        StandardSignal::from_name("SIGUNUSED"),
        Some(StandardSignal::SIGSYS)
    );
    assert_eq!(
        StandardSignal::from_name("UNUSED"),
        Some(StandardSignal::SIGSYS)
    );
    assert_eq!(
        StandardSignal::from_name("IOT"),
        Some(StandardSignal::SIGABRT)
    );
    assert_eq!(
        StandardSignal::from_name("CLD"),
        Some(StandardSignal::SIGCHLD)
    );
}

#[test]
fn test_standard_signal_from_name_invalid() {
    // 测试无效名称
    assert_eq!(StandardSignal::from_name("INVALID"), None);
    assert_eq!(StandardSignal::from_name("SIG"), None);
    assert_eq!(StandardSignal::from_name(""), None);
    assert_eq!(StandardSignal::from_name("SIGFOO"), None);
}

#[test]
fn test_standard_signal_from_number_roundtrip() {
    // 测试往返转换：number -> signal -> number
    for i in 1..=31 {
        if let Some(sig) = StandardSignal::from_number(i) {
            assert_eq!(sig.number(), i);
        }
    }
}

#[test]
fn test_standard_signal_from_name_roundtrip() {
    // 测试往返转换：signal -> name -> signal
    let signals = [
        StandardSignal::SIGHUP,
        StandardSignal::SIGINT,
        StandardSignal::SIGTERM,
        StandardSignal::SIGKILL,
        StandardSignal::SIGUSR1,
    ];

    for sig in signals {
        assert_eq!(StandardSignal::from_name(sig.name()), Some(sig));
        assert_eq!(StandardSignal::from_name(sig.short_name()), Some(sig));
    }
}
