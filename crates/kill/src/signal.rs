//! 信号处理模块
//!
//! 本模块提供以下功能：
//! - 从多种格式解析信号规范（数字、名称、实时信号）
//! - 通过编号或名称查找信号
//! - 以不同格式列出可用信号
//! - 在信号表示之间转换
//!
//! # 示例
//!
//! ```no_run
//! use kill::signal::SignalParser;
//! use kill::types::Signal;
//!
//! let parser = SignalParser::new();
//!
//! // 通过数字解析信号
//! let sig = parser.parse("9").unwrap();
//! assert_eq!(sig, Signal::Standard(kill::types::StandardSignal::SIGKILL));
//!
//! // 通过名称解析信号
//! let sig = parser.parse("SIGTERM").unwrap();
//! assert_eq!(sig, Signal::Standard(kill::types::StandardSignal::SIGTERM));
//!
//! // 通过短名称解析信号
//! let sig = parser.parse("TERM").unwrap();
//! assert_eq!(sig, Signal::Standard(kill::types::StandardSignal::SIGTERM));
//! ```

use crate::types::{ListFormat, SendError, Signal, StandardSignal, Target};
use std::collections::HashMap;

/// 信号解析器，用于将字符串规范转换为 Signal 类型
///
/// 解析器支持多种输入格式：
/// - 数字格式: "9", "15", "34"
/// - 完整名称: "SIGTERM", "SIGKILL", "SIGRTMIN+4"
/// - 短名称: "TERM", "KILL"
/// - 负数: "-9" (为了兼容性)
///
/// # 示例
///
/// ```no_run
/// use kill::signal::SignalParser;
///
/// let parser = SignalParser::new();
///
/// // 以下都会解析为 SIGTERM
/// assert!(parser.parse("15").is_ok());
/// assert!(parser.parse("SIGTERM").is_ok());
/// assert!(parser.parse("TERM").is_ok());
/// ```
#[derive(Debug, Clone)]
pub struct SignalParser {
    /// 从信号名称（完整名称和短名称）到 StandardSignal 的映射
    #[allow(dead_code)]
    name_map: HashMap<String, StandardSignal>,
    /// 从信号编号到 StandardSignal 的映射
    #[allow(dead_code)]
    number_map: HashMap<i32, StandardSignal>,
}

impl SignalParser {
    /// 创建一个新的信号解析器，并预填充查找表
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::signal::SignalParser;
    ///
    /// let parser = SignalParser::new();
    /// ```
    pub fn new() -> Self {
        let name_map = HashMap::new();
        let number_map = HashMap::new();

        // 填充所有标准信号的映射
        // 这将在 Task 2.2 中实现

        Self {
            name_map,
            number_map,
        }
    }

    /// 将信号规范字符串解析为 Signal
    ///
    /// 支持多种格式：
    /// - 数字: "9", "15"
    /// - 完整名称: "SIGTERM", "SIGKILL"
    /// - 短名称: "TERM", "KILL"
    /// - 实时信号: "SIGRTMIN", "SIGRTMIN+4", "SIGRTMAX-2"
    /// - 负数: "-9" (转换为正数)
    ///
    /// # 参数
    ///
    /// * `spec` - 信号规范字符串
    ///
    /// # 返回值
    ///
    /// * `Ok(Signal)` - 成功解析的信号
    /// * `Err(SendError)` - 无效的信号规范
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::signal::SignalParser;
    ///
    /// let parser = SignalParser::new();
    ///
    /// // 通过数字解析
    /// let sig = parser.parse("9").unwrap();
    ///
    /// // 通过名称解析
    /// let sig = parser.parse("SIGTERM").unwrap();
    ///
    /// // 解析实时信号
    /// let sig = parser.parse("SIGRTMIN+4").unwrap();
    /// ```
    pub fn parse(&self, spec: &str) -> Result<Signal, SendError> {
        // 去除前后空格
        let spec = spec.trim();

        // 处理空字符串
        if spec.is_empty() {
            return Err(SendError::InvalidSignal { signal: 0 });
        }

        // 优先级 1: 尝试实时信号解析
        // 检查是否包含 "RT"（不区分大小写）
        let spec_upper = spec.to_uppercase();
        if spec_upper.contains("RT") {
            // 可能是实时信号格式
            if let Ok(signal) = self.parse_realtime(spec) {
                return Ok(signal);
            }
            // 如果包含 RT 但解析失败，继续尝试其他格式
            // 例如 "SIGTRAP" 包含 "RT" 但不是实时信号
        }

        // 优先级 2: 尝试数字解析
        // 检查是否为纯数字或负数（以 '-' 或数字开头）
        let first_char = spec.chars().next().unwrap();
        if first_char == '-' || first_char.is_ascii_digit() {
            // 可能是数字格式
            if let Ok(signal) = self.parse_number(spec) {
                return Ok(signal);
            }
            // 如果看起来像数字但解析失败，返回错误
            // 不继续尝试名称解析，因为用户明确指定了数字
            return Err(SendError::InvalidSignal { signal: 0 });
        }

        // 优先级 3: 尝试名称解析
        // 标准信号名称（SIGTERM, TERM 等）
        self.parse_name(spec)
    }

    /// 解析数字格式的信号规范
    ///
    /// 处理正数和负数。
    /// 负数会被转换为正数（为了兼容性）。
    ///
    /// # 参数
    ///
    /// * `spec` - 数字字符串（例如 "9", "-15"）
    ///
    /// # 返回值
    ///
    /// * `Ok(Signal)` - 有效的信号编号
    /// * `Err(SendError)` - 无效的数字或超出范围
    fn parse_number(&self, spec: &str) -> Result<Signal, SendError> {
        // 去除前导空格
        let spec = spec.trim();

        // 处理空字符串
        if spec.is_empty() {
            return Err(SendError::InvalidSignal { signal: 0 });
        }

        // 解析数字，支持负数
        let num: i32 = spec
            .parse()
            .map_err(|_| SendError::InvalidSignal { signal: 0 })?;

        // 将负数转换为正数（为了兼容性）
        let num = num.abs();

        // 信号 0 是特殊的 null signal，用于检查进程是否存在而不实际发送信号
        if num == 0 {
            return Ok(Signal::Null);
        }

        // 标准信号范围：1-31
        if (1..=31).contains(&num) {
            // 使用 StandardSignal::from_number 进行转换
            if let Some(std_sig) = StandardSignal::from_number(num) {
                return Ok(Signal::Standard(std_sig));
            }
        }

        // 实时信号范围：34-64 (SIGRTMIN 到 SIGRTMAX)
        // Linux 系统中 SIGRTMIN 通常是 34，SIGRTMAX 通常是 64
        // 我们使用偏移量 0-31 来表示实时信号
        const SIGRTMIN: i32 = 34;
        const SIGRTMAX: i32 = 64;

        if (SIGRTMIN..=SIGRTMAX).contains(&num) {
            let offset = (num - SIGRTMIN) as u8;
            return Ok(Signal::Realtime(offset));
        }

        // 信号编号超出有效范围
        Err(SendError::InvalidSignal { signal: num })
    }

    /// 解析命名格式的信号规范
    ///
    /// 支持完整名称（SIGTERM）和短名称（TERM）。
    /// 不区分大小写匹配。
    ///
    /// # 参数
    ///
    /// * `spec` - 信号名称（例如 "SIGTERM", "TERM"）
    ///
    /// # 返回值
    ///
    /// * `Ok(Signal)` - 有效的信号名称
    /// * `Err(SendError)` - 未知的信号名称
    fn parse_name(&self, spec: &str) -> Result<Signal, SendError> {
        // 去除前后空格
        let spec = spec.trim();

        // 处理空字符串
        if spec.is_empty() {
            return Err(SendError::InvalidSignal { signal: 0 });
        }

        // 使用 StandardSignal::from_name() 进行解析
        // 该方法已经支持：
        // - 完整名称（SIGTERM）
        // - 短名称（TERM）
        // - 不区分大小写
        // - 信号别名（SIGPOLL/SIGIO, IOT/ABRT, CLD/CHLD等）
        if let Some(std_sig) = StandardSignal::from_name(spec) {
            return Ok(Signal::Standard(std_sig));
        }

        // 未知的信号名称
        Err(SendError::InvalidSignal { signal: 0 })
    }

    /// 解析实时信号规范
    ///
    /// 支持的格式：
    /// - "SIGRTMIN" 或 "RTMIN" - 第一个实时信号（偏移量 0）
    /// - "SIGRTMAX" 或 "RTMAX" - 最后一个实时信号（偏移量 31）
    /// - "SIGRTMIN+N" 或 "RTMIN+N" - 从最小值偏移 N（0 ≤ N ≤ 31）
    /// - "SIGRTMAX-N" 或 "RTMAX-N" - 从最大值减去 N（0 ≤ N ≤ 31）
    ///
    /// 不区分大小写。
    ///
    /// # 参数
    ///
    /// * `spec` - 实时信号规范
    ///
    /// # 返回值
    ///
    /// * `Ok(Signal)` - 有效的实时信号
    /// * `Err(SendError)` - 无效的规范或超出范围
    fn parse_realtime(&self, spec: &str) -> Result<Signal, SendError> {
        // 去除前后空格并转换为大写
        let spec = spec.trim().to_uppercase();

        // 处理空字符串
        if spec.is_empty() {
            return Err(SendError::InvalidSignal { signal: 0 });
        }

        // 实时信号的最大偏移量（0-30，共31个实时信号）
        // SIGRTMIN=34 (offset 0), SIGRTMAX=64 (offset 30)
        const MAX_OFFSET: u8 = 30;

        // 检查是否包含 RTMIN
        if let Some(rest) = spec
            .strip_prefix("SIGRTMIN")
            .or_else(|| spec.strip_prefix("RTMIN"))
        {
            // 如果没有后缀，返回 SIGRTMIN (偏移量 0)
            if rest.is_empty() {
                return Ok(Signal::Realtime(0));
            }

            // 处理 SIGRTMIN+N 格式
            if let Some(offset_str) = rest.strip_prefix('+') {
                let offset: u8 = offset_str
                    .parse()
                    .map_err(|_| SendError::InvalidSignal { signal: 0 })?;

                // 验证偏移量范围
                if offset > MAX_OFFSET {
                    return Err(SendError::InvalidSignal {
                        signal: (34 + offset as i32),
                    });
                }

                return Ok(Signal::Realtime(offset));
            }

            // 无效的格式
            return Err(SendError::InvalidSignal { signal: 0 });
        }

        // 检查是否包含 RTMAX
        if let Some(rest) = spec
            .strip_prefix("SIGRTMAX")
            .or_else(|| spec.strip_prefix("RTMAX"))
        {
            // 如果没有后缀，返回 SIGRTMAX (偏移量 30)
            if rest.is_empty() {
                return Ok(Signal::Realtime(MAX_OFFSET));
            }

            // 处理 SIGRTMAX-N 格式
            if let Some(offset_str) = rest.strip_prefix('-') {
                let offset: u8 = offset_str
                    .parse()
                    .map_err(|_| SendError::InvalidSignal { signal: 0 })?;

                // 验证偏移量范围
                if offset > MAX_OFFSET {
                    return Err(SendError::InvalidSignal { signal: 0 });
                }

                // SIGRTMAX - N = 30 - N
                let result_offset = MAX_OFFSET - offset;
                return Ok(Signal::Realtime(result_offset));
            }

            // 无效的格式
            return Err(SendError::InvalidSignal { signal: 0 });
        }

        // 不是实时信号格式
        Err(SendError::InvalidSignal { signal: 0 })
    }

    /// 以指定格式列出所有可用信号
    ///
    /// # 参数
    ///
    /// * `format` - 输出格式（Table、OneLine 或 Query）
    ///
    /// # 返回值
    ///
    /// 包含信号列表的格式化字符串
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::signal::SignalParser;
    /// use kill::types::ListFormat;
    ///
    /// let parser = SignalParser::new();
    ///
    /// // 表格格式（默认）
    /// let table = parser.list_signals(ListFormat::Table);
    ///
    /// // 单行格式
    /// let oneline = parser.list_signals(ListFormat::OneLine);
    /// ```
    pub fn list_signals(&self, format: ListFormat) -> String {
        match format {
            ListFormat::Table => self.format_table(),
            ListFormat::OneLine => self.format_oneline(),
            ListFormat::Query => {
                // Query 模式需要通过其他方式传递信号规范
                // 这里返回空字符串，实际使用时应该调用 format_query()
                String::new()
            }
        }
    }

    /// 以表格格式格式化信号
    ///
    /// 输出格式（匹配原生 kill -L）：
    /// ```text
    ///  1 HUP      2 INT      3 QUIT     4 ILL      5 TRAP     6 ABRT
    ///  6 IOT      7 BUS      8 FPE      9 KILL    10 USR1    11 SEGV
    /// ...
    /// ```
    #[allow(dead_code)]
    fn format_table(&self) -> String {
        let mut output = String::new();
        let mut items: Vec<(i32, String)> = Vec::new();

        // 收集所有标准信号及其别名
        for num in 1..=31 {
            if let Some(sig) = StandardSignal::from_number(num) {
                items.push((num, sig.short_name().to_string()));

                // 在特定信号后添加别名（使用相同的编号）
                match num {
                    6 => items.push((6, "IOT".to_string())),    // SIGABRT 的别名
                    17 => items.push((17, "CLD".to_string())),  // SIGCHLD 的别名
                    29 => items.push((29, "POLL".to_string())), // SIGIO 的别名
                    _ => {}
                }
            }
        }

        // 添加实时信号
        items.push((34, "RTMIN".to_string()));
        items.push((64, "RTMAX".to_string()));

        // 每行6列的表格布局
        const COLS: usize = 6;
        const COL_WIDTH: usize = 11; // 每列宽度：2位数字 + 1空格 + 最多7字符名称 + 1空格

        for chunk in items.chunks(COLS) {
            for (num, name) in chunk {
                // 格式：" 1 HUP     " (右对齐数字，左对齐名称)
                output.push_str(&format!(
                    "{:2} {:<width$}",
                    num,
                    name,
                    width = COL_WIDTH - 3
                ));
            }
            // 填充剩余列为空格（如果这一行不满6列）
            let remaining_cols = COLS - chunk.len();
            for _ in 0..remaining_cols {
                output.push_str(&" ".repeat(COL_WIDTH));
            }
            output.push('\n');
        }

        output
    }

    /// 获取所有有效信号名称的列表（用于错误消息）
    ///
    /// 返回格式：表格格式，与 -L 选项输出一致
    pub fn get_valid_signals_list(&self) -> String {
        // 不要 trim_end()，保留每行末尾的空格
        let table = self.format_table();
        // 只移除最后的换行符
        table.trim_end_matches('\n').to_string()
    }

    /// 以单行格式格式化信号
    ///
    /// 输出格式（多行，匹配原生 kill 命令的分行）：
    /// ```text
    /// HUP INT QUIT ILL TRAP ABRT IOT BUS FPE KILL USR1 SEGV USR2 PIPE ALRM
    /// TERM STKFLT CHLD CLD CONT STOP TSTP TTIN TTOU URG XCPU XFSZ VTALRM PROF
    /// WINCH IO POLL PWR SYS RT<N> RTMIN+<N> RTMAX-<N>
    /// ```
    #[allow(dead_code)]
    fn format_oneline(&self) -> String {
        let mut names: Vec<String> = Vec::new();

        // 获取所有标准信号的短名称，并在特定位置插入别名
        for num in 1..=31 {
            if let Some(sig) = StandardSignal::from_number(num) {
                names.push(sig.short_name().to_string());

                // 在特定信号后添加别名
                match num {
                    6 => names.push("IOT".to_string()),   // SIGABRT 的别名
                    17 => names.push("CLD".to_string()),  // SIGCHLD 的别名
                    29 => names.push("POLL".to_string()), // SIGIO 的别名
                    _ => {}
                }
            }
        }

        // 添加实时信号描述
        names.push("RT<N>".to_string());
        names.push("RTMIN+<N>".to_string());
        names.push("RTMAX-<N>".to_string());

        // 格式化为多行，匹配原生 kill 的分行方式
        // 第1行：15个信号（索引 0-14）
        // 第2行：14个信号（索引 15-28）
        // 第3行：剩余信号（索引 29-）
        let mut lines = Vec::new();

        if names.len() > 15 {
            lines.push(names[0..15].join(" "));
            if names.len() > 29 {
                lines.push(names[15..29].join(" "));
                lines.push(names[29..].join(" "));
            } else {
                lines.push(names[15..].join(" "));
            }
        } else {
            lines.push(names.join(" "));
        }

        // 用换行符连接所有行，并在末尾添加换行符
        lines.join("\n") + "\n"
    }

    /// 查询特定信号并返回其信息
    ///
    /// # 参数
    ///
    /// * `spec` - 要查询的信号规范
    ///
    /// # 返回值
    ///
    /// 包含信号信息的格式化字符串
    #[allow(dead_code)]
    fn format_query(&self, spec: &str) -> Result<String, SendError> {
        // 解析信号规范
        let signal = self.parse(spec)?;

        // 返回信号的短名称（移除 SIG 前缀）
        match signal {
            Signal::Null => Ok("0".to_string()),
            Signal::Standard(std_sig) => Ok(std_sig.short_name().to_string()),
            Signal::Realtime(offset) => {
                // 实时信号返回数字表示
                Ok((34 + offset as i32).to_string())
            }
        }
    }

    /// 获取信号的名称
    ///
    /// 返回信号的完整名称（包含 SIG 前缀）。
    ///
    /// # 参数
    ///
    /// * `signal` - 要获取名称的信号
    ///
    /// # 返回值
    ///
    /// 信号的名称字符串
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::signal::SignalParser;
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// // 标准信号
    /// let name = SignalParser::signal_name(Signal::Standard(StandardSignal::SIGTERM));
    /// assert_eq!(name, "SIGTERM");
    ///
    /// // 实时信号
    /// let name = SignalParser::signal_name(Signal::Realtime(0));
    /// assert_eq!(name, "SIGRTMIN");
    ///
    /// let name = SignalParser::signal_name(Signal::Realtime(5));
    /// assert_eq!(name, "SIGRTMIN+5");
    ///
    /// // Null 信号
    /// let name = SignalParser::signal_name(Signal::Null);
    /// assert_eq!(name, "0");
    /// ```
    pub fn signal_name(signal: Signal) -> String {
        signal.name()
    }

    /// 获取信号的编号
    ///
    /// 返回信号的数值编号。
    ///
    /// # 参数
    ///
    /// * `signal` - 要获取编号的信号
    ///
    /// # 返回值
    ///
    /// 信号的编号（i32）
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::signal::SignalParser;
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// // 标准信号
    /// let num = SignalParser::signal_number(Signal::Standard(StandardSignal::SIGTERM));
    /// assert_eq!(num, 15);
    ///
    /// let num = SignalParser::signal_number(Signal::Standard(StandardSignal::SIGKILL));
    /// assert_eq!(num, 9);
    ///
    /// // 实时信号
    /// let num = SignalParser::signal_number(Signal::Realtime(0));
    /// assert_eq!(num, 34);  // SIGRTMIN
    ///
    /// let num = SignalParser::signal_number(Signal::Realtime(5));
    /// assert_eq!(num, 39);  // SIGRTMIN + 5
    ///
    /// // Null 信号
    /// let num = SignalParser::signal_number(Signal::Null);
    /// assert_eq!(num, 0);
    /// ```
    pub fn signal_number(signal: Signal) -> i32 {
        signal.number()
    }
}

impl Default for SignalParser {
    fn default() -> Self {
        Self::new()
    }
}

/// 信号发送器
///
/// 该结构体提供了向进程发送信号的功能，封装了底层的 `libc::kill()` 和
/// `libc::sigqueue()` 系统调用。
///
/// # 设计说明
///
/// `SignalSender` 是一个零大小类型（ZST），不包含任何字段。这样设计的原因是：
/// - 信号发送是无状态的操作，不需要存储任何数据
/// - 零大小类型在编译后不占用任何内存空间
/// - 可以被编译器完全优化掉，实现零成本抽象
///
/// # 线程安全
///
/// `SignalSender` 是线程安全的，可以在多线程环境中使用。底层的 `kill()` 系统调用
/// 本身就是线程安全的。
///
/// # 示例
///
/// ```ignore
/// use kill::signal::SignalSender;
/// use kill::types::{Signal, StandardSignal, Target};
///
/// let sender = SignalSender::new();
/// let result = sender.send(
///     Target::Process(1234),
///     Signal::Standard(StandardSignal::SIGTERM),
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalSender;

impl SignalSender {
    /// 创建一个新的信号发送器
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::signal::SignalSender;
    ///
    /// let sender = SignalSender::new();
    /// ```
    #[inline]
    pub const fn new() -> Self {
        Self
    }

    /// 发送信号到指定目标
    ///
    /// 这是发送信号的主要方法，向指定的目标（进程、进程组或所有进程）发送信号。
    ///
    /// # 参数
    ///
    /// - `target`: 目标进程
    ///   - `Target::Process(pid)`: 发送到指定进程
    ///   - `Target::ProcessGroup(pgid)`: 发送到进程组
    ///   - `Target::AllProcesses`: 发送到所有有权限的进程
    /// - `signal`: 要发送的信号
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 信号发送成功
    /// - `Err(SendError)`: 信号发送失败
    ///
    /// # 示例
    ///
    /// ```ignore
    /// use kill::signal::SignalSender;
    /// use kill::types::{Signal, StandardSignal, Target};
    ///
    /// let sender = SignalSender::new();
    /// let result = sender.send(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGTERM),
    /// );
    /// ```
    pub fn send(&self, target: Target, signal: Signal) -> Result<(), SendError> {
        let pid = target.as_pid();
        let signal_number = signal.number();

        // 调用 libc::kill() 系统调用
        let result = unsafe { libc::kill(pid, signal_number) };

        if result == 0 {
            Ok(())
        } else {
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EINVAL);
            Err(Self::map_errno(errno, pid, signal_number))
        }
    }

    /// 使用 sigqueue 发送信号并传递数据
    ///
    /// 此方法使用 `sigqueue(2)` 系统调用发送信号，并可以传递一个整数值给目标进程。
    ///
    /// # 参数
    ///
    /// - `target`: 目标进程（必须是单个进程，不支持进程组）
    /// - `signal`: 要发送的信号
    /// - `value`: 要传递给目标进程的整数值
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 信号发送成功
    /// - `Err(SendError)`: 信号发送失败
    ///
    /// # 注意
    ///
    /// - sigqueue 只支持单个进程（Target::Process），不支持进程组或所有进程
    /// - 如果 target 不是单个进程，将返回 InvalidPid 错误
    ///
    /// # 示例
    ///
    /// ```ignore
    /// use kill::signal::SignalSender;
    /// use kill::types::{Signal, StandardSignal, Target};
    ///
    /// let sender = SignalSender::new();
    /// let result = sender.send_queue(
    ///     Target::Process(1234),
    ///     Signal::Standard(StandardSignal::SIGUSR1),
    ///     42,
    /// );
    /// ```
    pub fn send_queue(&self, target: Target, signal: Signal, value: i32) -> Result<(), SendError> {
        let pid = target.as_pid();

        // sigqueue 只支持正数 PID
        if pid <= 0 {
            return Err(SendError::InvalidPid { pid });
        }

        let signal_number = signal.number();

        // 构造 sigval 联合体
        let sigval: libc::sigval = unsafe {
            let mut sv: libc::sigval = std::mem::zeroed();
            sv.sival_ptr = value as *mut libc::c_void;
            sv
        };

        // 调用 libc::sigqueue() 系统调用
        let result = unsafe { libc::sigqueue(pid, signal_number, sigval) };

        if result == 0 {
            Ok(())
        } else {
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EINVAL);
            Err(Self::map_errno(errno, pid, signal_number))
        }
    }

    /// 检查进程是否存在
    ///
    /// 使用信号 0 检测进程是否存在，而不实际发送信号。
    ///
    /// # 参数
    ///
    /// - `target`: 目标进程
    ///
    /// # 返回值
    ///
    /// - `Ok(true)`: 进程存在且有权限发送信号
    /// - `Ok(false)`: 进程存在但没有权限发送信号
    /// - `Err(SendError::ProcessNotFound)`: 进程不存在
    ///
    /// # 示例
    ///
    /// ```ignore
    /// use kill::signal::SignalSender;
    /// use kill::types::Target;
    ///
    /// let sender = SignalSender::new();
    /// match sender.check_exists(Target::Process(1234)) {
    ///     Ok(true) => println!("进程存在且有权限"),
    ///     Ok(false) => println!("进程存在但没有权限"),
    ///     Err(_) => println!("进程不存在"),
    /// }
    /// ```
    pub fn check_exists(&self, target: Target) -> Result<bool, SendError> {
        let pid = target.as_pid();

        // 使用信号 0 检测进程是否存在
        let result = unsafe { libc::kill(pid, 0) };

        if result == 0 {
            // 进程存在且有权限
            Ok(true)
        } else {
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EINVAL);

            match errno {
                libc::ESRCH => {
                    // 进程不存在
                    Err(SendError::ProcessNotFound { pid })
                }
                libc::EPERM => {
                    // 进程存在但没有权限
                    Ok(false)
                }
                _ => {
                    // 其他错误
                    Err(SendError::SystemError {
                        errno,
                        message: std::io::Error::from_raw_os_error(errno).to_string(),
                    })
                }
            }
        }
    }

    /// 将 errno 错误码映射为 SendError
    fn map_errno(errno: i32, pid: i32, signal: i32) -> SendError {
        match errno {
            libc::ESRCH => SendError::ProcessNotFound { pid },
            libc::EPERM => SendError::PermissionDenied { pid },
            libc::EINVAL => SendError::InvalidSignal { signal },
            _ => SendError::SystemError {
                errno,
                message: std::io::Error::from_raw_os_error(errno).to_string(),
            },
        }
    }
}

impl Default for SignalSender {
    fn default() -> Self {
        Self::new()
    }
}

/// 获取所有标准信号
///
/// 返回一个包含所有 31 个标准信号的切片。
///
/// # 示例
///
/// ```
/// use kill::signal::standard_signals;
///
/// let signals = standard_signals();
/// assert_eq!(signals.len(), 31);
/// ```
pub fn standard_signals() -> &'static [StandardSignal] {
    &[
        StandardSignal::SIGHUP,
        StandardSignal::SIGINT,
        StandardSignal::SIGQUIT,
        StandardSignal::SIGILL,
        StandardSignal::SIGTRAP,
        StandardSignal::SIGABRT,
        StandardSignal::SIGBUS,
        StandardSignal::SIGFPE,
        StandardSignal::SIGKILL,
        StandardSignal::SIGUSR1,
        StandardSignal::SIGSEGV,
        StandardSignal::SIGUSR2,
        StandardSignal::SIGPIPE,
        StandardSignal::SIGALRM,
        StandardSignal::SIGTERM,
        StandardSignal::SIGSTKFLT,
        StandardSignal::SIGCHLD,
        StandardSignal::SIGCONT,
        StandardSignal::SIGSTOP,
        StandardSignal::SIGTSTP,
        StandardSignal::SIGTTIN,
        StandardSignal::SIGTTOU,
        StandardSignal::SIGURG,
        StandardSignal::SIGXCPU,
        StandardSignal::SIGXFSZ,
        StandardSignal::SIGVTALRM,
        StandardSignal::SIGPROF,
        StandardSignal::SIGWINCH,
        StandardSignal::SIGIO,
        StandardSignal::SIGPWR,
        StandardSignal::SIGSYS,
    ]
}

/// 获取实时信号范围
///
/// 返回实时信号的最小和最大编号。
/// 在 Linux 系统上，SIGRTMIN 通常是 34，SIGRTMAX 通常是 64。
///
/// # 返回值
///
/// 返回一个元组 `(min, max)`，表示实时信号的范围。
///
/// # 示例
///
/// ```
/// use kill::signal::realtime_signal_range;
///
/// let (min, max) = realtime_signal_range();
/// assert_eq!(min, 34);
/// assert_eq!(max, 64);
/// ```
pub fn realtime_signal_range() -> (i32, i32) {
    (34, 64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_creation() {
        let parser = SignalParser::new();
        // 基本冒烟测试 - 解析器应该成功创建
        assert_eq!(parser.name_map.len(), 0); // 将在 Task 2.2 中填充
        assert_eq!(parser.number_map.len(), 0); // 将在 Task 2.2 中填充
    }

    #[test]
    fn test_parser_default() {
        let parser = SignalParser::default();
        // Default 应该与 new() 工作方式相同
        assert_eq!(parser.name_map.len(), 0);
        assert_eq!(parser.number_map.len(), 0);
    }

    // Task 2.4: parse_number() 方法测试

    #[test]
    fn test_parse_number_standard_signals() {
        let parser = SignalParser::new();

        // 测试所有标准信号 (1-31)
        for i in 1..=31 {
            let result = parser.parse_number(&i.to_string());
            assert!(result.is_ok(), "信号 {i} 应该有效");

            if let Ok(Signal::Standard(sig)) = result {
                assert_eq!(sig.number(), i, "信号编号应该匹配");
            } else {
                panic!("信号 {i} 应该是标准信号");
            }
        }
    }

    #[test]
    fn test_parse_number_realtime_signals() {
        let parser = SignalParser::new();

        // 测试实时信号范围 (34-64)
        for i in 34..=64 {
            let result = parser.parse_number(&i.to_string());
            assert!(result.is_ok(), "实时信号 {i} 应该有效");

            if let Ok(Signal::Realtime(offset)) = result {
                assert_eq!(offset as i32, i - 34, "实时信号偏移量应该正确");
            } else {
                panic!("信号 {i} 应该是实时信号");
            }
        }
    }

    #[test]
    fn test_parse_number_specific_signals() {
        let parser = SignalParser::new();

        // SIGTERM (15)
        let result = parser.parse_number("15").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // SIGKILL (9)
        let result = parser.parse_number("9").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));

        // SIGHUP (1)
        let result = parser.parse_number("1").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGHUP));

        // SIGRTMIN (34)
        let result = parser.parse_number("34").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // SIGRTMIN+5 (39)
        let result = parser.parse_number("39").unwrap();
        assert_eq!(result, Signal::Realtime(5));

        // SIGRTMAX (64)
        let result = parser.parse_number("64").unwrap();
        assert_eq!(result, Signal::Realtime(30));
    }

    #[test]
    fn test_parse_number_negative() {
        let parser = SignalParser::new();

        // 负数应该被转换为正数
        let result = parser.parse_number("-15").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse_number("-9").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));

        let result = parser.parse_number("-34").unwrap();
        assert_eq!(result, Signal::Realtime(0));
    }

    #[test]
    fn test_parse_number_with_whitespace() {
        let parser = SignalParser::new();

        // 前导空格
        let result = parser.parse_number("  15").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 尾随空格
        let result = parser.parse_number("15  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 前后空格
        let result = parser.parse_number("  15  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
    }

    #[test]
    fn test_parse_number_invalid_zero() {
        let parser = SignalParser::new();

        // 信号0是有效的null信号
        let result = parser.parse_number("0");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Signal::Null);
    }

    #[test]
    fn test_parse_number_invalid_empty() {
        let parser = SignalParser::new();

        let result = parser.parse_number("");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));

        let result = parser.parse_number("   ");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));
    }

    #[test]
    fn test_parse_number_invalid_non_numeric() {
        let parser = SignalParser::new();

        let result = parser.parse_number("abc");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));

        let result = parser.parse_number("15a");
        assert!(result.is_err());

        let result = parser.parse_number("a15");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_number_invalid_out_of_range() {
        let parser = SignalParser::new();

        // 32-33 之间的间隙（标准信号和实时信号之间）
        let result = parser.parse_number("32");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { signal: 32 }
        ));

        let result = parser.parse_number("33");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { signal: 33 }
        ));

        // 超过 SIGRTMAX
        let result = parser.parse_number("65");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { signal: 65 }
        ));

        let result = parser.parse_number("100");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { signal: 100 }
        ));

        let result = parser.parse_number("999");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { signal: 999 }
        ));
    }

    #[test]
    fn test_parse_number_boundary_values() {
        let parser = SignalParser::new();

        // 标准信号边界
        assert!(parser.parse_number("1").is_ok()); // 最小标准信号
        assert!(parser.parse_number("31").is_ok()); // 最大标准信号

        // 实时信号边界
        assert!(parser.parse_number("34").is_ok()); // SIGRTMIN
        assert!(parser.parse_number("64").is_ok()); // SIGRTMAX

        // 无效边界
        assert!(parser.parse_number("0").is_ok()); // 信号0是有效的null信号
        assert!(parser.parse_number("32").is_err()); // 间隙开始
        assert!(parser.parse_number("33").is_err()); // 间隙结束
        assert!(parser.parse_number("65").is_err()); // 大于最大值
    }

    #[test]
    fn test_parse_number_edge_cases() {
        let parser = SignalParser::new();

        // 负零（abs后变成0，是有效的null信号）
        let result = parser.parse_number("-0");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Signal::Null);

        // 大负数（abs后变成999，超出范围）
        let result = parser.parse_number("-999");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { signal: 999 }
        ));
    }

    // Task 2.5: parse_name() 方法测试

    #[test]
    fn test_parse_name_full_names() {
        let parser = SignalParser::new();

        // 测试完整名称（大写）
        let result = parser.parse_name("SIGTERM").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse_name("SIGKILL").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));

        let result = parser.parse_name("SIGHUP").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGHUP));

        let result = parser.parse_name("SIGINT").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGINT));

        let result = parser.parse_name("SIGQUIT").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGQUIT));
    }

    #[test]
    fn test_parse_name_short_names() {
        let parser = SignalParser::new();

        // 测试短名称（大写）
        let result = parser.parse_name("TERM").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse_name("KILL").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));

        let result = parser.parse_name("HUP").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGHUP));

        let result = parser.parse_name("INT").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGINT));

        let result = parser.parse_name("QUIT").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGQUIT));
    }

    #[test]
    fn test_parse_name_case_insensitive() {
        let parser = SignalParser::new();

        // 测试不区分大小写
        let result = parser.parse_name("sigterm").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse_name("SigTerm").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse_name("SIGTERM").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse_name("term").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse_name("Term").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse_name("TERM").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
    }

    #[test]
    fn test_parse_name_aliases() {
        let parser = SignalParser::new();

        // 测试信号别名
        let result = parser.parse_name("SIGPOLL").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGIO));

        let result = parser.parse_name("POLL").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGIO));

        let result = parser.parse_name("SIGUNUSED").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGSYS));

        let result = parser.parse_name("UNUSED").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGSYS));

        let result = parser.parse_name("IOT").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGABRT));

        let result = parser.parse_name("CLD").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGCHLD));
    }

    #[test]
    fn test_parse_name_all_standard_signals() {
        let parser = SignalParser::new();

        // 测试所有标准信号的完整名称
        let signals = [
            ("SIGHUP", StandardSignal::SIGHUP),
            ("SIGINT", StandardSignal::SIGINT),
            ("SIGQUIT", StandardSignal::SIGQUIT),
            ("SIGILL", StandardSignal::SIGILL),
            ("SIGTRAP", StandardSignal::SIGTRAP),
            ("SIGABRT", StandardSignal::SIGABRT),
            ("SIGBUS", StandardSignal::SIGBUS),
            ("SIGFPE", StandardSignal::SIGFPE),
            ("SIGKILL", StandardSignal::SIGKILL),
            ("SIGUSR1", StandardSignal::SIGUSR1),
            ("SIGSEGV", StandardSignal::SIGSEGV),
            ("SIGUSR2", StandardSignal::SIGUSR2),
            ("SIGPIPE", StandardSignal::SIGPIPE),
            ("SIGALRM", StandardSignal::SIGALRM),
            ("SIGTERM", StandardSignal::SIGTERM),
            ("SIGSTKFLT", StandardSignal::SIGSTKFLT),
            ("SIGCHLD", StandardSignal::SIGCHLD),
            ("SIGCONT", StandardSignal::SIGCONT),
            ("SIGSTOP", StandardSignal::SIGSTOP),
            ("SIGTSTP", StandardSignal::SIGTSTP),
            ("SIGTTIN", StandardSignal::SIGTTIN),
            ("SIGTTOU", StandardSignal::SIGTTOU),
            ("SIGURG", StandardSignal::SIGURG),
            ("SIGXCPU", StandardSignal::SIGXCPU),
            ("SIGXFSZ", StandardSignal::SIGXFSZ),
            ("SIGVTALRM", StandardSignal::SIGVTALRM),
            ("SIGPROF", StandardSignal::SIGPROF),
            ("SIGWINCH", StandardSignal::SIGWINCH),
            ("SIGIO", StandardSignal::SIGIO),
            ("SIGPWR", StandardSignal::SIGPWR),
            ("SIGSYS", StandardSignal::SIGSYS),
        ];

        for (name, expected) in signals {
            let result = parser.parse_name(name).unwrap();
            assert_eq!(result, Signal::Standard(expected), "解析 {name} 失败");
        }
    }

    #[test]
    fn test_parse_name_with_whitespace() {
        let parser = SignalParser::new();

        // 前导空格
        let result = parser.parse_name("  SIGTERM").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 尾随空格
        let result = parser.parse_name("SIGTERM  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 前后空格
        let result = parser.parse_name("  SIGTERM  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 短名称带空格
        let result = parser.parse_name("  TERM  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
    }

    #[test]
    fn test_parse_name_invalid_empty() {
        let parser = SignalParser::new();

        let result = parser.parse_name("");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));

        let result = parser.parse_name("   ");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));
    }

    #[test]
    fn test_parse_name_invalid_unknown() {
        let parser = SignalParser::new();

        let result = parser.parse_name("INVALID");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));

        let result = parser.parse_name("SIGFOO");
        assert!(result.is_err());

        let result = parser.parse_name("FOO");
        assert!(result.is_err());

        let result = parser.parse_name("SIG");
        assert!(result.is_err());

        let result = parser.parse_name("123");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_name_mixed_case_aliases() {
        let parser = SignalParser::new();

        // 测试别名的不区分大小写
        let result = parser.parse_name("sigpoll").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGIO));

        let result = parser.parse_name("SigPoll").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGIO));

        let result = parser.parse_name("iot").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGABRT));

        let result = parser.parse_name("Iot").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGABRT));

        let result = parser.parse_name("cld").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGCHLD));
    }

    #[test]
    fn test_parse_name_roundtrip() {
        let parser = SignalParser::new();

        // 测试往返转换：signal -> name -> signal
        let signals = [
            StandardSignal::SIGHUP,
            StandardSignal::SIGINT,
            StandardSignal::SIGTERM,
            StandardSignal::SIGKILL,
            StandardSignal::SIGUSR1,
        ];

        for sig in signals {
            // 完整名称
            let result = parser.parse_name(sig.name()).unwrap();
            assert_eq!(result, Signal::Standard(sig));

            // 短名称
            let result = parser.parse_name(sig.short_name()).unwrap();
            assert_eq!(result, Signal::Standard(sig));
        }
    }

    // Task 2.6: parse_realtime() 方法测试

    #[test]
    fn test_parse_realtime_sigrtmin() {
        let parser = SignalParser::new();

        // SIGRTMIN (偏移量 0)
        let result = parser.parse_realtime("SIGRTMIN").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // RTMIN (短格式)
        let result = parser.parse_realtime("RTMIN").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // 不区分大小写
        let result = parser.parse_realtime("sigrtmin").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        let result = parser.parse_realtime("rtmin").unwrap();
        assert_eq!(result, Signal::Realtime(0));
    }

    #[test]
    fn test_parse_realtime_sigrtmax() {
        let parser = SignalParser::new();

        // SIGRTMAX (偏移量 30)
        let result = parser.parse_realtime("SIGRTMAX").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        // RTMAX (短格式)
        let result = parser.parse_realtime("RTMAX").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        // 不区分大小写
        let result = parser.parse_realtime("sigrtmax").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        let result = parser.parse_realtime("rtmax").unwrap();
        assert_eq!(result, Signal::Realtime(30));
    }

    #[test]
    fn test_parse_realtime_sigrtmin_plus() {
        let parser = SignalParser::new();

        // SIGRTMIN+0
        let result = parser.parse_realtime("SIGRTMIN+0").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // SIGRTMIN+1
        let result = parser.parse_realtime("SIGRTMIN+1").unwrap();
        assert_eq!(result, Signal::Realtime(1));

        // SIGRTMIN+15 (中间值)
        let result = parser.parse_realtime("SIGRTMIN+15").unwrap();
        assert_eq!(result, Signal::Realtime(15));

        // SIGRTMIN+30 (最大偏移量)
        let result = parser.parse_realtime("SIGRTMIN+30").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        // RTMIN+5 (短格式)
        let result = parser.parse_realtime("RTMIN+5").unwrap();
        assert_eq!(result, Signal::Realtime(5));

        // 不区分大小写
        let result = parser.parse_realtime("sigrtmin+10").unwrap();
        assert_eq!(result, Signal::Realtime(10));

        let result = parser.parse_realtime("rtmin+20").unwrap();
        assert_eq!(result, Signal::Realtime(20));
    }

    #[test]
    fn test_parse_realtime_sigrtmax_minus() {
        let parser = SignalParser::new();

        // SIGRTMAX-0 (等于 SIGRTMAX)
        let result = parser.parse_realtime("SIGRTMAX-0").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        // SIGRTMAX-1
        let result = parser.parse_realtime("SIGRTMAX-1").unwrap();
        assert_eq!(result, Signal::Realtime(29));

        // SIGRTMAX-15 (中间值)
        let result = parser.parse_realtime("SIGRTMAX-15").unwrap();
        assert_eq!(result, Signal::Realtime(15));

        // SIGRTMAX-30 (等于 SIGRTMIN)
        let result = parser.parse_realtime("SIGRTMAX-30").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // RTMAX-5 (短格式)
        let result = parser.parse_realtime("RTMAX-5").unwrap();
        assert_eq!(result, Signal::Realtime(25));

        // 不区分大小写
        let result = parser.parse_realtime("sigrtmax-10").unwrap();
        assert_eq!(result, Signal::Realtime(20));

        let result = parser.parse_realtime("rtmax-20").unwrap();
        assert_eq!(result, Signal::Realtime(10));
    }

    #[test]
    fn test_parse_realtime_with_whitespace() {
        let parser = SignalParser::new();

        // 前导空格
        let result = parser.parse_realtime("  SIGRTMIN").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // 尾随空格
        let result = parser.parse_realtime("SIGRTMIN  ").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // 前后空格
        let result = parser.parse_realtime("  SIGRTMIN+5  ").unwrap();
        assert_eq!(result, Signal::Realtime(5));

        let result = parser.parse_realtime("  SIGRTMAX-3  ").unwrap();
        assert_eq!(result, Signal::Realtime(27));
    }

    #[test]
    fn test_parse_realtime_boundary_values() {
        let parser = SignalParser::new();

        // 最小偏移量
        let result = parser.parse_realtime("SIGRTMIN+0").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // 最大偏移量
        let result = parser.parse_realtime("SIGRTMIN+30").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        // SIGRTMAX 边界
        let result = parser.parse_realtime("SIGRTMAX-0").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        let result = parser.parse_realtime("SIGRTMAX-30").unwrap();
        assert_eq!(result, Signal::Realtime(0));
    }

    #[test]
    fn test_parse_realtime_invalid_empty() {
        let parser = SignalParser::new();

        let result = parser.parse_realtime("");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));

        let result = parser.parse_realtime("   ");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));
    }

    #[test]
    fn test_parse_realtime_invalid_offset_out_of_range() {
        let parser = SignalParser::new();

        // SIGRTMIN+31 (超出范围)
        let result = parser.parse_realtime("SIGRTMIN+31");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));

        // SIGRTMIN+100 (远超范围)
        let result = parser.parse_realtime("SIGRTMIN+100");
        assert!(result.is_err());

        // SIGRTMAX-31 (超出范围)
        let result = parser.parse_realtime("SIGRTMAX-31");
        assert!(result.is_err());

        // SIGRTMAX-100 (远超范围)
        let result = parser.parse_realtime("SIGRTMAX-100");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_realtime_invalid_format() {
        let parser = SignalParser::new();

        // 无效的操作符
        let result = parser.parse_realtime("SIGRTMIN-5");
        assert!(result.is_err());

        let result = parser.parse_realtime("SIGRTMAX+5");
        assert!(result.is_err());

        // 无效的偏移量格式
        let result = parser.parse_realtime("SIGRTMIN+");
        assert!(result.is_err());

        let result = parser.parse_realtime("SIGRTMAX-");
        assert!(result.is_err());

        let result = parser.parse_realtime("SIGRTMIN+abc");
        assert!(result.is_err());

        let result = parser.parse_realtime("SIGRTMAX-xyz");
        assert!(result.is_err());

        // 不是实时信号格式
        let result = parser.parse_realtime("SIGTERM");
        assert!(result.is_err());

        let result = parser.parse_realtime("INVALID");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_realtime_equivalence() {
        let parser = SignalParser::new();

        // SIGRTMIN 和 SIGRTMAX-30 应该相等
        let min = parser.parse_realtime("SIGRTMIN").unwrap();
        let max_minus_30 = parser.parse_realtime("SIGRTMAX-30").unwrap();
        assert_eq!(min, max_minus_30);

        // SIGRTMAX 和 SIGRTMIN+30 应该相等
        let max = parser.parse_realtime("SIGRTMAX").unwrap();
        let min_plus_30 = parser.parse_realtime("SIGRTMIN+30").unwrap();
        assert_eq!(max, min_plus_30);

        // SIGRTMIN+15 和 SIGRTMAX-15 应该相等
        let min_plus_15 = parser.parse_realtime("SIGRTMIN+15").unwrap();
        let max_minus_15 = parser.parse_realtime("SIGRTMAX-15").unwrap();
        assert_eq!(min_plus_15, max_minus_15);
    }

    // Task 2.7: parse() 主解析方法测试

    #[test]
    fn test_parse_realtime_signals() {
        let parser = SignalParser::new();

        // SIGRTMIN
        let result = parser.parse("SIGRTMIN").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // RTMIN
        let result = parser.parse("RTMIN").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        // SIGRTMIN+5
        let result = parser.parse("SIGRTMIN+5").unwrap();
        assert_eq!(result, Signal::Realtime(5));

        // SIGRTMAX
        let result = parser.parse("SIGRTMAX").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        // SIGRTMAX-10
        let result = parser.parse("SIGRTMAX-10").unwrap();
        assert_eq!(result, Signal::Realtime(20));
    }

    #[test]
    fn test_parse_numeric_signals() {
        let parser = SignalParser::new();

        // 标准信号
        let result = parser.parse("9").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));

        let result = parser.parse("15").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 实时信号（数字格式）
        let result = parser.parse("34").unwrap();
        assert_eq!(result, Signal::Realtime(0));

        let result = parser.parse("64").unwrap();
        assert_eq!(result, Signal::Realtime(30));

        // 负数
        let result = parser.parse("-9").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));
    }

    #[test]
    fn test_parse_named_signals() {
        let parser = SignalParser::new();

        // 完整名称
        let result = parser.parse("SIGTERM").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse("SIGKILL").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));

        // 短名称
        let result = parser.parse("TERM").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse("KILL").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));

        // 不区分大小写
        let result = parser.parse("sigterm").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        let result = parser.parse("term").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
    }

    #[test]
    fn test_parse_signal_aliases() {
        let parser = SignalParser::new();

        // SIGPOLL -> SIGIO
        let result = parser.parse("SIGPOLL").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGIO));

        let result = parser.parse("POLL").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGIO));

        // IOT -> SIGABRT
        let result = parser.parse("IOT").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGABRT));

        // CLD -> SIGCHLD
        let result = parser.parse("CLD").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGCHLD));
    }

    #[test]
    fn test_parse_priority_realtime_over_name() {
        let parser = SignalParser::new();

        // "SIGRTMIN" 应该被解析为实时信号，而不是尝试作为标准信号名称
        let result = parser.parse("SIGRTMIN").unwrap();
        assert!(matches!(result, Signal::Realtime(_)));
        assert_eq!(result, Signal::Realtime(0));

        // "RTMAX" 应该被解析为实时信号
        let result = parser.parse("RTMAX").unwrap();
        assert!(matches!(result, Signal::Realtime(_)));
        assert_eq!(result, Signal::Realtime(30));
    }

    #[test]
    fn test_parse_priority_number_over_name() {
        let parser = SignalParser::new();

        // "9" 应该被解析为数字，即使 "9" 可能看起来像名称的一部分
        let result = parser.parse("9").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));

        // "-15" 应该被解析为负数
        let result = parser.parse("-15").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
    }

    #[test]
    fn test_parse_sigtrap_not_realtime() {
        let parser = SignalParser::new();

        // "SIGTRAP" 包含 "RT" 但应该被解析为标准信号
        // 因为实时信号解析会失败，然后回退到名称解析
        let result = parser.parse("SIGTRAP").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTRAP));

        // 短名称也应该工作
        let result = parser.parse("TRAP").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTRAP));
    }

    #[test]
    fn test_parse_with_whitespace() {
        let parser = SignalParser::new();

        // 前导空格
        let result = parser.parse("  SIGTERM").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 尾随空格
        let result = parser.parse("SIGTERM  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 前后空格
        let result = parser.parse("  15  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));

        // 实时信号带空格
        let result = parser.parse("  SIGRTMIN+5  ").unwrap();
        assert_eq!(result, Signal::Realtime(5));
    }

    #[test]
    fn test_parse_invalid_empty() {
        let parser = SignalParser::new();

        let result = parser.parse("");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));

        let result = parser.parse("   ");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));
    }

    #[test]
    fn test_parse_invalid_signal_name() {
        let parser = SignalParser::new();

        let result = parser.parse("INVALID");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::InvalidSignal { .. }
        ));

        let result = parser.parse("SIGFOO");
        assert!(result.is_err());

        let result = parser.parse("FOO");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_number() {
        let parser = SignalParser::new();

        // 信号0是有效的null信号
        let result = parser.parse("0");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Signal::Null);

        // 无效的数字应该返回错误
        let result = parser.parse("999");
        assert!(result.is_err());

        let result = parser.parse("32");
        assert!(result.is_err());

        let result = parser.parse("33");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_all_standard_signals_by_number() {
        let parser = SignalParser::new();

        // 测试所有标准信号编号（1-31）
        for i in 1..=31 {
            let result = parser.parse(&i.to_string());
            assert!(result.is_ok(), "信号 {i} 应该有效");

            if let Ok(Signal::Standard(sig)) = result {
                assert_eq!(sig.number(), i, "信号编号应该匹配");
            } else {
                panic!("信号 {i} 应该是标准信号");
            }
        }
    }

    #[test]
    fn test_parse_all_standard_signals_by_name() {
        let parser = SignalParser::new();

        // 测试一些关键的标准信号名称
        let signals = [
            ("SIGHUP", StandardSignal::SIGHUP),
            ("SIGINT", StandardSignal::SIGINT),
            ("SIGQUIT", StandardSignal::SIGQUIT),
            ("SIGKILL", StandardSignal::SIGKILL),
            ("SIGTERM", StandardSignal::SIGTERM),
            ("SIGSTOP", StandardSignal::SIGSTOP),
            ("SIGCONT", StandardSignal::SIGCONT),
        ];

        for (name, expected) in signals {
            let result = parser.parse(name).unwrap();
            assert_eq!(result, Signal::Standard(expected), "解析 {name} 失败");
        }
    }

    // Task 2.8: 信号列表功能测试

    #[test]
    fn test_list_signals_table_format() {
        let parser = SignalParser::new();

        let output = parser.list_signals(ListFormat::Table);

        // 验证输出不为空
        assert!(!output.is_empty());

        // 验证包含短信号名称（表格格式使用短名称）
        assert!(output.contains("HUP"));
        assert!(output.contains("INT"));
        assert!(output.contains("TERM"));
        assert!(output.contains("KILL"));

        // 验证格式：包含编号（格式为 " 1 HUP"，不是 "1)"）
        assert!(output.contains(" 1 "));
        assert!(output.contains(" 9 "));
        assert!(output.contains("15 "));

        // 验证有多行（表格格式）
        assert!(output.contains('\n'));
        let lines: Vec<&str> = output.lines().collect();
        assert!(lines.len() >= 5); // 31个信号+别名，每行6个，至少5行
    }

    #[test]
    fn test_list_signals_oneline_format() {
        let parser = SignalParser::new();

        let output = parser.list_signals(ListFormat::OneLine);

        // 验证输出不为空
        assert!(!output.is_empty());

        // 验证包含短名称（不带 SIG 前缀）
        assert!(output.contains("HUP"));
        assert!(output.contains("INT"));
        assert!(output.contains("TERM"));
        assert!(output.contains("KILL"));

        // 验证不包含 "SIG" 前缀
        assert!(!output.contains("SIG"));

        // 验证包含换行符（单行格式实际上是多行的）
        assert!(output.contains('\n'));

        // 验证用空格分隔
        assert!(output.contains(' '));
    }

    #[test]
    fn test_format_table_structure() {
        let parser = SignalParser::new();

        let output = parser.format_table();

        // 验证表格结构
        let lines: Vec<&str> = output.lines().collect();

        // 31个信号+3个别名+2个实时信号，每行6列
        assert!(lines.len() >= 5, "应该至少有5行");

        // 验证包含短名称
        assert!(output.contains("HUP"));
        assert!(output.contains("KILL"));
        assert!(output.contains("TERM"));

        // 验证信号编号格式（" 1 HUP"）
        assert!(output.contains(" 1 "));
        assert!(output.contains(" 2 "));
        assert!(output.contains("31 "));
    }

    #[test]
    fn test_format_oneline_all_signals() {
        let parser = SignalParser::new();

        let output = parser.format_oneline();

        // 验证包含所有31个标准信号的短名称
        let expected_names = [
            "HUP", "INT", "QUIT", "ILL", "TRAP", "ABRT", "BUS", "FPE", "KILL", "USR1", "SEGV",
            "USR2", "PIPE", "ALRM", "TERM", "STKFLT", "CHLD", "CONT", "STOP", "TSTP", "TTIN",
            "TTOU", "URG", "XCPU", "XFSZ", "VTALRM", "PROF", "WINCH", "IO", "PWR", "SYS",
        ];

        for name in &expected_names {
            assert!(output.contains(name), "输出应该包含 {name}");
        }
    }

    #[test]
    fn test_format_query_standard_signal() {
        let parser = SignalParser::new();

        // 测试数字格式
        let result = parser.format_query("15").unwrap();
        assert_eq!(result, "TERM");

        let result = parser.format_query("9").unwrap();
        assert_eq!(result, "KILL");

        // 测试完整名称
        let result = parser.format_query("SIGTERM").unwrap();
        assert_eq!(result, "TERM");

        let result = parser.format_query("SIGKILL").unwrap();
        assert_eq!(result, "KILL");

        // 测试短名称
        let result = parser.format_query("TERM").unwrap();
        assert_eq!(result, "TERM");

        let result = parser.format_query("KILL").unwrap();
        assert_eq!(result, "KILL");
    }

    #[test]
    fn test_format_query_realtime_signal() {
        let parser = SignalParser::new();

        // 测试实时信号
        let result = parser.format_query("SIGRTMIN").unwrap();
        assert_eq!(result, "34");

        let result = parser.format_query("SIGRTMIN+5").unwrap();
        assert_eq!(result, "39");

        let result = parser.format_query("SIGRTMAX").unwrap();
        assert_eq!(result, "64");

        let result = parser.format_query("SIGRTMAX-10").unwrap();
        assert_eq!(result, "54");

        // 测试数字格式的实时信号
        let result = parser.format_query("34").unwrap();
        assert_eq!(result, "34");

        let result = parser.format_query("64").unwrap();
        assert_eq!(result, "64");
    }

    #[test]
    fn test_format_query_invalid_signal() {
        let parser = SignalParser::new();

        // 测试无效信号
        let result = parser.format_query("INVALID");
        assert!(result.is_err());

        let result = parser.format_query("999");
        assert!(result.is_err());

        let result = parser.format_query("");
        assert!(result.is_err());
    }

    // Task 3.3: standard_signals() 和 realtime_signal_range() 测试

    #[test]
    fn test_standard_signals_count() {
        let signals = super::standard_signals();
        assert_eq!(signals.len(), 31, "应该有 31 个标准信号");
    }

    #[test]
    fn test_standard_signals_order() {
        let signals = super::standard_signals();

        // 验证信号按编号顺序排列
        for (i, sig) in signals.iter().enumerate() {
            assert_eq!(
                sig.number(),
                (i + 1) as i32,
                "信号 {} 的编号应该是 {}",
                sig.name(),
                i + 1
            );
        }
    }

    #[test]
    fn test_standard_signals_contains_common_signals() {
        let signals = super::standard_signals();

        // 验证包含常用信号
        assert!(signals.contains(&StandardSignal::SIGHUP));
        assert!(signals.contains(&StandardSignal::SIGINT));
        assert!(signals.contains(&StandardSignal::SIGQUIT));
        assert!(signals.contains(&StandardSignal::SIGKILL));
        assert!(signals.contains(&StandardSignal::SIGTERM));
        assert!(signals.contains(&StandardSignal::SIGSTOP));
        assert!(signals.contains(&StandardSignal::SIGCONT));
    }

    #[test]
    fn test_standard_signals_first_and_last() {
        let signals = super::standard_signals();

        // 验证第一个和最后一个信号
        assert_eq!(signals[0], StandardSignal::SIGHUP);
        assert_eq!(signals[0].number(), 1);

        assert_eq!(signals[30], StandardSignal::SIGSYS);
        assert_eq!(signals[30].number(), 31);
    }

    #[test]
    fn test_realtime_signal_range_values() {
        let (min, max) = super::realtime_signal_range();

        assert_eq!(min, 34, "SIGRTMIN 应该是 34");
        assert_eq!(max, 64, "SIGRTMAX 应该是 64");
    }

    #[test]
    fn test_realtime_signal_range_count() {
        let (min, max) = super::realtime_signal_range();

        // 实时信号数量应该是 31 个（34 到 64，包含两端）
        let count = max - min + 1;
        assert_eq!(count, 31, "应该有 31 个实时信号");
    }

    #[test]
    fn test_realtime_signal_range_no_overlap_with_standard() {
        let (rt_min, _rt_max) = super::realtime_signal_range();
        let signals = super::standard_signals();

        // 实时信号范围不应该与标准信号重叠
        for sig in signals {
            assert!(
                sig.number() < rt_min,
                "标准信号 {} ({}) 不应该在实时信号范围内",
                sig.name(),
                sig.number()
            );
        }
    }

    // Task 3.4: SignalSender 单元测试

    #[test]
    fn test_signal_sender_new() {
        let sender = super::SignalSender::new();
        assert_eq!(sender, super::SignalSender);
    }

    #[test]
    fn test_signal_sender_default() {
        let sender = super::SignalSender::default();
        assert_eq!(sender, super::SignalSender::new());
    }

    #[test]
    fn test_signal_sender_check_exists_self() {
        let sender = super::SignalSender::new();
        let pid = std::process::id() as i32;
        let target = Target::Process(pid);

        // 检查当前进程应该成功
        let result = sender.check_exists(target);
        assert!(result.is_ok());
        assert!(result.unwrap()); // 应该有权限
    }

    #[test]
    fn test_signal_sender_check_exists_nonexistent() {
        let sender = super::SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);

        // 检查不存在的进程应该失败
        let result = sender.check_exists(target);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::ProcessNotFound { pid: 999999 }
        ));
    }

    #[test]
    fn test_signal_sender_send_to_nonexistent() {
        let sender = super::SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Standard(StandardSignal::SIGTERM);

        // 发送到不存在的进程应该失败
        let result = sender.send(target, signal);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::ProcessNotFound { pid: 999999 }
        ));
    }

    #[test]
    fn test_signal_sender_send_queue_invalid_pid() {
        let sender = super::SignalSender::new();
        let target = Target::ProcessGroup(1234); // sigqueue 不支持进程组
        let signal = Signal::Standard(StandardSignal::SIGUSR1);

        // sigqueue 不支持进程组，应该返回 InvalidPid 错误
        let result = sender.send_queue(target, signal, 42);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidPid { .. }));
    }

    #[test]
    fn test_signal_sender_send_queue_to_nonexistent() {
        let sender = super::SignalSender::new();
        let nonexistent_pid = 999999;
        let target = Target::Process(nonexistent_pid);
        let signal = Signal::Standard(StandardSignal::SIGUSR1);

        // 发送到不存在的进程应该失败
        let result = sender.send_queue(target, signal, 42);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SendError::ProcessNotFound { pid: 999999 }
        ));
    }

    // 更多测试将在后续任务中添加
}
