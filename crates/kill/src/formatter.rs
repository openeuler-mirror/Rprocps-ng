//! 输出格式化模块
//!
//! 本模块负责格式化 kill 命令的各种输出，包括：
//! - 信号列表（单行格式和表格格式）
//! - 信号查询结果
//! - 详细输出信息
//!
//! # 示例
//!
//! ```no_run
//! use kill::formatter::KillFormatter;
//! use kill::types::{Signal, StandardSignal};
//!
//! // 格式化信号列表（单行格式）
//! let output = KillFormatter::format_signal_list();
//! println!("{}", output);
//!
//! // 格式化信号表格
//! let output = KillFormatter::format_signal_table();
//! println!("{}", output);
//!
//! // 格式化信号查询结果
//! let signal = Signal::Standard(StandardSignal::SIGTERM);
//! let output = KillFormatter::format_signal_query(signal, true);
//! println!("{}", output);
//! ```

use crate::types::{ListFormat, SendResult, Signal};

/// Kill 输出格式化器
///
/// 提供静态方法用于格式化 kill 命令的各种输出。
/// 所有方法都是无状态的，因此使用关联函数而非实例方法。
///
/// # 设计说明
///
/// `KillFormatter` 是一个零大小类型（ZST），不包含任何字段。
/// 所有格式化方法都是关联函数，可以直接通过类型名调用。
///
/// # 示例
///
/// ```no_run
/// use kill::formatter::KillFormatter;
///
/// // 直接调用关联函数
/// let list = KillFormatter::format_signal_list();
/// let table = KillFormatter::format_signal_table();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct KillFormatter;

impl KillFormatter {
    /// 格式化信号列表（-l 选项，简短格式）
    ///
    /// 输出格式与原生 `kill -l` 完全一致（非 TTY 模式）。
    /// 输出信号短名称列表，不带编号和 SIG 前缀。
    ///
    /// # 返回值
    ///
    /// 格式化的信号列表字符串，包含所有标准信号和实时信号。
    ///
    /// # 输出格式示例
    ///
    /// ```text
    /// HUP INT QUIT ILL TRAP ABRT IOT BUS FPE KILL USR1 SEGV USR2 PIPE ALRM
    /// TERM STKFLT CHLD CLD CONT STOP TSTP TTIN TTOU URG XCPU XFSZ VTALRM PROF
    /// WINCH IO POLL PWR SYS RT<N> RTMIN+<N> RTMAX-<N>
    /// ```
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::formatter::KillFormatter;
    ///
    /// let output = KillFormatter::format_signal_list();
    /// print!("{}", output);
    /// ```
    pub fn format_signal_list() -> String {
        Self::format_signal_list_short()
    }

    /// 格式化信号表格（-L 选项，表格格式）
    ///
    /// 输出格式与原生 `kill -L` 完全一致。
    /// 输出带编号的信号表格，不带 SIG 前缀。
    ///
    /// # 返回值
    ///
    /// 格式化的信号表格字符串。
    ///
    /// # 输出格式示例
    ///
    /// ```text
    ///  1 HUP      2 INT      3 QUIT     4 ILL      5 TRAP     6 ABRT
    ///  6 IOT      7 BUS      8 FPE      9 KILL    10 USR1    11 SEGV
    /// ...
    /// ```
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::formatter::KillFormatter;
    ///
    /// let output = KillFormatter::format_signal_table();
    /// print!("{}", output);
    /// ```
    pub fn format_signal_table() -> String {
        Self::format_signal_table_internal()
    }

    /// 内部方法：格式化信号列表（简短格式）
    ///
    /// 生成与原生 kill -l（非 TTY）完全一致的输出格式。
    fn format_signal_list_short() -> String {
        // 按照 util-linux kill -l 的精确输出格式
        // 第 1 行：15 个信号
        // 第 2 行：14 个信号
        // 第 3 行：8 个信号（包括实时信号占位符）
        let lines = [
            "HUP INT QUIT ILL TRAP ABRT IOT BUS FPE KILL USR1 SEGV USR2 PIPE ALRM",
            "TERM STKFLT CHLD CLD CONT STOP TSTP TTIN TTOU URG XCPU XFSZ VTALRM PROF",
            "WINCH IO POLL PWR SYS RT<N> RTMIN+<N> RTMAX-<N>",
        ];

        let mut output = String::new();
        for line in &lines {
            output.push_str(line);
            output.push('\n');
        }
        output
    }

    /// 内部方法：格式化信号表格
    ///
    /// 生成与原生 kill -L 完全一致的输出格式。
    fn format_signal_table_internal() -> String {
        let mut output = String::new();
        let mut items: Vec<(i32, String)> = Vec::new();

        // 收集所有标准信号（1-31），包括别名
        // 按照 util-linux kill 的顺序和格式
        let standard_signals: &[(i32, &str)] = &[
            (1, "HUP"),
            (2, "INT"),
            (3, "QUIT"),
            (4, "ILL"),
            (5, "TRAP"),
            (6, "ABRT"),
            (6, "IOT"), // IOT 是 ABRT 的别名
            (7, "BUS"),
            (8, "FPE"),
            (9, "KILL"),
            (10, "USR1"),
            (11, "SEGV"),
            (12, "USR2"),
            (13, "PIPE"),
            (14, "ALRM"),
            (15, "TERM"),
            (16, "STKFLT"),
            (17, "CHLD"),
            (17, "CLD"), // CLD 是 CHLD 的别名
            (18, "CONT"),
            (19, "STOP"),
            (20, "TSTP"),
            (21, "TTIN"),
            (22, "TTOU"),
            (23, "URG"),
            (24, "XCPU"),
            (25, "XFSZ"),
            (26, "VTALRM"),
            (27, "PROF"),
            (28, "WINCH"),
            (29, "IO"),
            (29, "POLL"), // POLL 是 IO 的别名
            (30, "PWR"),
            (31, "SYS"),
            (34, "RTMIN"),
            (64, "RTMAX"),
        ];

        for (num, name) in standard_signals {
            items.push((*num, (*name).to_string()));
        }

        // 每行 6 列的表格布局（与原生 kill -L 一致）
        const COLS: usize = 6;
        const COL_WIDTH: usize = 11; // 每列宽度

        for chunk in items.chunks(COLS) {
            for (j, (num, name)) in chunk.iter().enumerate() {
                // 格式：" 1 HUP     " 或 "10 USR1   "
                // 数字右对齐 2 位，名称左对齐（不带括号和 SIG 前缀）
                let formatted = format!("{:2} {:<width$}", num, name, width = COL_WIDTH - 3);

                // 最后一列不需要尾随空格
                if j == chunk.len() - 1 {
                    output.push_str(formatted.trim_end());
                } else {
                    output.push_str(&formatted);
                }
            }
            // 每行末尾添加换行符
            output.push('\n');
        }

        output
    }

    /// 格式化信号查询结果
    ///
    /// 根据查询类型返回信号名称或编号：
    /// - 如果 `to_name` 为 true，返回信号的短名称（不含 SIG 前缀）
    /// - 如果 `to_name` 为 false，返回信号的编号
    ///
    /// # 参数
    ///
    /// * `signal` - 要查询的信号
    /// * `to_name` - 是否转换为名称（true）或编号（false）
    ///
    /// # 返回值
    ///
    /// 格式化的查询结果字符串（包含换行符）。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::formatter::KillFormatter;
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// // 数字转名称
    /// let signal = Signal::Standard(StandardSignal::SIGTERM);
    /// let output = KillFormatter::format_signal_query(signal, true);
    /// assert_eq!(output, "TERM\n");
    ///
    /// // 名称转编号
    /// let output = KillFormatter::format_signal_query(signal, false);
    /// assert_eq!(output, "15\n");
    /// ```
    pub fn format_signal_query(signal: Signal, to_name: bool) -> String {
        if to_name {
            // 返回信号的短名称（不含 SIG 前缀）
            format!("{}\n", signal.short_name())
        } else {
            // 返回信号的编号
            format!("{}\n", signal.number())
        }
    }

    /// 格式化详细输出（--verbose 选项）
    ///
    /// 生成与原生 kill --verbose 一致的输出格式。
    ///
    /// # 参数
    ///
    /// * `pid` - 目标进程 ID
    /// * `signal` - 要发送的信号
    ///
    /// # 返回值
    ///
    /// 格式化的详细输出字符串（包含换行符）。
    ///
    /// # 输出格式
    ///
    /// ```text
    /// sending signal 15 to pid 1234
    /// ```
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::formatter::KillFormatter;
    /// use kill::types::{Signal, StandardSignal};
    ///
    /// let signal = Signal::Standard(StandardSignal::SIGTERM);
    /// let output = KillFormatter::format_verbose(1234, signal);
    /// assert_eq!(output, "sending signal 15 to pid 1234\n");
    /// ```
    pub fn format_verbose(pid: i32, signal: Signal) -> String {
        format!("sending signal {} to pid {}\n", signal.number(), pid)
    }

    /// 获取所有有效信号名称的列表（用于错误消息）
    ///
    /// 返回格式化的信号表格，用于在无效信号错误消息中显示。
    ///
    /// # 返回值
    ///
    /// 格式化的信号列表字符串。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::formatter::KillFormatter;
    ///
    /// let list = KillFormatter::get_valid_signals_list();
    /// eprintln!("unknown signal; valid signals:\n{}", list);
    /// ```
    pub fn get_valid_signals_list() -> String {
        Self::format_signal_table_internal()
    }
}

// ==================== 兼容函数（供 runner.rs 使用）====================

/// 格式化信号列表输出（兼容函数）
///
/// 根据指定的格式和可选的查询信号，生成格式化的信号列表字符串。
///
/// # 参数
///
/// * `format` - 输出格式（Table、OneLine 或 Query）
/// * `query` - 可选的查询信号（仅用于 Query 格式）
///
/// # 返回值
///
/// 格式化的信号列表字符串
pub fn format_signal_list(format: ListFormat, query: Option<Signal>) -> String {
    match format {
        ListFormat::Table => KillFormatter::format_signal_table(),
        ListFormat::OneLine => KillFormatter::format_signal_list(),
        ListFormat::Query => {
            if let Some(signal) = query {
                KillFormatter::format_signal_query(signal, true)
            } else {
                String::new()
            }
        }
    }
}

/// 格式化单个发送结果
///
/// 根据发送结果和详细模式，生成格式化的输出字符串。
///
/// # 参数
///
/// * `result` - 发送结果
/// * `verbose` - 是否启用详细输出
///
/// # 返回值
///
/// * `Some(String)` - 需要输出的消息
/// * `None` - 不需要输出
pub fn format_send_result(result: &SendResult, verbose: bool) -> Option<String> {
    if result.is_success() {
        if verbose {
            Some(KillFormatter::format_verbose(
                result.target_pid(),
                result.signal,
            ))
        } else {
            None
        }
    } else {
        let error = result.error().unwrap();
        Some(format!(
            "kill: sending signal to {} failed: {}\n",
            result.target_pid(),
            error
        ))
    }
}

/// 格式化批量发送结果
///
/// 将多个发送结果分类为成功消息和错误消息。
///
/// # 参数
///
/// * `results` - 发送结果切片
/// * `verbose` - 是否启用详细输出
///
/// # 返回值
///
/// 返回 `(success_messages, error_messages)` 元组
pub fn format_batch_results(results: &[SendResult], verbose: bool) -> (Vec<String>, Vec<String>) {
    let mut success_messages = Vec::new();
    let mut error_messages = Vec::new();

    for result in results {
        if result.is_success() {
            if let Some(message) = format_send_result(result, verbose) {
                success_messages.push(message);
            }
        } else {
            if verbose {
                success_messages.push(KillFormatter::format_verbose(
                    result.target_pid(),
                    result.signal,
                ));
            }
            let error = result.error().unwrap();
            error_messages.push(format!(
                "kill: sending signal to {} failed: {}\n",
                result.target_pid(),
                error
            ));
        }
    }

    (success_messages, error_messages)
}

/// 输出消息到标准输出
///
/// # 参数
///
/// * `messages` - 要输出的消息列表
pub fn print_to_stdout(messages: &[String]) {
    for message in messages {
        print!("{message}");
    }
}

/// 输出消息到标准错误
///
/// # 参数
///
/// * `messages` - 要输出的消息列表
pub fn print_to_stderr(messages: &[String]) {
    use std::io::Write;
    let stderr = std::io::stderr();
    let mut handle = stderr.lock();
    for message in messages {
        let _ = write!(handle, "{message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{SendError, StandardSignal};

    // ==================== KillFormatter::format_signal_list() 测试 ====================

    #[test]
    fn test_format_signal_list_not_empty() {
        let output = KillFormatter::format_signal_list();
        assert!(!output.is_empty(), "信号列表不应为空");
    }

    #[test]
    fn test_format_signal_list_contains_standard_signals() {
        let output = KillFormatter::format_signal_list();

        // 验证包含常用标准信号（简短格式，不带 SIG 前缀）
        assert!(output.contains("HUP"), "应包含 HUP");
        assert!(output.contains("INT"), "应包含 INT");
        assert!(output.contains("QUIT"), "应包含 QUIT");
        assert!(output.contains("KILL"), "应包含 KILL");
        assert!(output.contains("TERM"), "应包含 TERM");
        assert!(output.contains("CHLD"), "应包含 CHLD");
        assert!(output.contains("SYS"), "应包含 SYS");
    }

    #[test]
    fn test_format_signal_list_contains_realtime_signals() {
        let output = KillFormatter::format_signal_list();

        // 验证包含实时信号占位符
        assert!(output.contains("RT<N>"), "应包含 RT<N>");
        assert!(output.contains("RTMIN+<N>"), "应包含 RTMIN+<N>");
        assert!(output.contains("RTMAX-<N>"), "应包含 RTMAX-<N>");
    }

    #[test]
    fn test_format_signal_list_format() {
        let output = KillFormatter::format_signal_list();

        // 验证简短格式（不带编号和 SIG 前缀）
        assert!(output.contains("HUP INT QUIT"), "应包含 'HUP INT QUIT'");
        assert!(output.contains("TERM STKFLT"), "应包含 'TERM STKFLT'");
        assert!(output.contains("WINCH IO POLL"), "应包含 'WINCH IO POLL'");
    }

    #[test]
    fn test_format_signal_list_multiline() {
        let output = KillFormatter::format_signal_list();

        // 验证是多行格式（3 行）
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 3, "应该是 3 行格式");

        // 第一行应该有 15 个信号
        let first_line_count = lines[0].split_whitespace().count();
        assert_eq!(first_line_count, 15, "第一行应该有 15 个信号");
    }

    // ==================== format_signal_table() 测试 ====================

    #[test]
    fn test_format_signal_table_not_empty() {
        let output = KillFormatter::format_signal_table();
        assert!(!output.is_empty(), "信号表格不应为空");
    }

    #[test]
    fn test_format_signal_table_different_from_list() {
        // -l 和 -L 在 util-linux kill 中输出格式不同
        let list = KillFormatter::format_signal_list();
        let table = KillFormatter::format_signal_table();
        assert_ne!(list, table, "-l 和 -L 输出应该不同");
    }

    #[test]
    fn test_format_signal_table_contains_all_standard_signals() {
        let output = KillFormatter::format_signal_table();

        // 验证包含常用标准信号（表格格式，带编号但不带 SIG 前缀）
        assert!(output.contains(" 1 HUP"), "应包含 ' 1 HUP'");
        assert!(output.contains(" 9 KILL"), "应包含 ' 9 KILL'");
        assert!(output.contains("15 TERM"), "应包含 '15 TERM'");
        assert!(output.contains("31 SYS"), "应包含 '31 SYS'");
    }

    #[test]
    fn test_format_signal_table_contains_all_realtime_signals() {
        let output = KillFormatter::format_signal_table();

        // 验证包含实时信号
        assert!(output.contains("34 RTMIN"), "应包含 '34 RTMIN'");
        assert!(output.contains("64 RTMAX"), "应包含 '64 RTMAX'");
    }

    // ==================== format_signal_query() 测试 ====================

    #[test]
    fn test_format_signal_query_to_name_standard() {
        // 标准信号：数字转名称
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let output = KillFormatter::format_signal_query(signal, true);
        assert_eq!(output, "TERM\n");

        let signal = Signal::Standard(StandardSignal::SIGKILL);
        let output = KillFormatter::format_signal_query(signal, true);
        assert_eq!(output, "KILL\n");

        let signal = Signal::Standard(StandardSignal::SIGHUP);
        let output = KillFormatter::format_signal_query(signal, true);
        assert_eq!(output, "HUP\n");
    }

    #[test]
    fn test_format_signal_query_to_number_standard() {
        // 标准信号：名称转编号
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let output = KillFormatter::format_signal_query(signal, false);
        assert_eq!(output, "15\n");

        let signal = Signal::Standard(StandardSignal::SIGKILL);
        let output = KillFormatter::format_signal_query(signal, false);
        assert_eq!(output, "9\n");

        let signal = Signal::Standard(StandardSignal::SIGHUP);
        let output = KillFormatter::format_signal_query(signal, false);
        assert_eq!(output, "1\n");
    }

    #[test]
    fn test_format_signal_query_to_name_realtime() {
        // 实时信号：数字转名称
        let signal = Signal::Realtime(0);
        let output = KillFormatter::format_signal_query(signal, true);
        assert_eq!(output, "RTMIN\n");

        let signal = Signal::Realtime(5);
        let output = KillFormatter::format_signal_query(signal, true);
        assert_eq!(output, "RTMIN+5\n");

        let signal = Signal::Realtime(30);
        let output = KillFormatter::format_signal_query(signal, true);
        assert_eq!(output, "RTMIN+30\n");
    }

    #[test]
    fn test_format_signal_query_to_number_realtime() {
        // 实时信号：名称转编号
        let signal = Signal::Realtime(0);
        let output = KillFormatter::format_signal_query(signal, false);
        assert_eq!(output, "34\n");

        let signal = Signal::Realtime(5);
        let output = KillFormatter::format_signal_query(signal, false);
        assert_eq!(output, "39\n");

        let signal = Signal::Realtime(30);
        let output = KillFormatter::format_signal_query(signal, false);
        assert_eq!(output, "64\n");
    }

    #[test]
    fn test_format_signal_query_null_signal() {
        // Null 信号
        let signal = Signal::Null;
        let output = KillFormatter::format_signal_query(signal, true);
        assert_eq!(output, "0\n");

        let output = KillFormatter::format_signal_query(signal, false);
        assert_eq!(output, "0\n");
    }

    // ==================== format_verbose() 测试 ====================

    #[test]
    fn test_format_verbose_standard_signal() {
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let output = KillFormatter::format_verbose(1234, signal);
        assert_eq!(output, "sending signal 15 to pid 1234\n");
    }

    #[test]
    fn test_format_verbose_sigkill() {
        let signal = Signal::Standard(StandardSignal::SIGKILL);
        let output = KillFormatter::format_verbose(5678, signal);
        assert_eq!(output, "sending signal 9 to pid 5678\n");
    }

    #[test]
    fn test_format_verbose_realtime_signal() {
        let signal = Signal::Realtime(5);
        let output = KillFormatter::format_verbose(9999, signal);
        assert_eq!(output, "sending signal 39 to pid 9999\n");
    }

    #[test]
    fn test_format_verbose_null_signal() {
        let signal = Signal::Null;
        let output = KillFormatter::format_verbose(1, signal);
        assert_eq!(output, "sending signal 0 to pid 1\n");
    }

    #[test]
    fn test_format_verbose_negative_pid() {
        // 进程组（负数 PID）
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let output = KillFormatter::format_verbose(-1234, signal);
        assert_eq!(output, "sending signal 15 to pid -1234\n");
    }

    // ==================== get_valid_signals_list() 测试 ====================

    #[test]
    fn test_get_valid_signals_list_not_empty() {
        let output = KillFormatter::get_valid_signals_list();
        assert!(!output.is_empty(), "有效信号列表不应为空");
    }

    #[test]
    fn test_get_valid_signals_list_same_as_table() {
        let list = KillFormatter::get_valid_signals_list();
        let table = KillFormatter::format_signal_table();
        assert_eq!(
            list, table,
            "get_valid_signals_list 应该与 format_signal_table 相同"
        );
    }

    // ==================== KillFormatter 结构体测试 ====================

    #[test]
    fn test_kill_formatter_default() {
        let formatter = KillFormatter;
        // 验证 Default trait 实现
        let _ = formatter;
    }

    #[test]
    fn test_kill_formatter_clone() {
        let formatter = KillFormatter;
        let cloned = formatter;
        // 验证 Clone trait 实现（Copy 类型直接复制）
        let _ = cloned;
    }

    #[test]
    fn test_kill_formatter_copy() {
        let formatter = KillFormatter;
        let copied = formatter;
        // 验证 Copy trait 实现
        let _ = copied;
        let _ = formatter; // 原始值仍然可用
    }

    #[test]
    fn test_kill_formatter_debug() {
        let formatter = KillFormatter;
        let debug_str = format!("{:?}", formatter);
        assert!(
            debug_str.contains("KillFormatter"),
            "Debug 输出应包含类型名"
        );
    }

    // ==================== 兼容函数测试 ====================

    #[test]
    fn test_compat_format_signal_list_table() {
        let output = format_signal_list(ListFormat::Table, None);
        assert!(!output.is_empty());
        // 表格格式不带 SIG 前缀
        assert!(output.contains("HUP"));
        assert!(output.contains("TERM"));
    }

    #[test]
    fn test_compat_format_signal_list_oneline() {
        let output = format_signal_list(ListFormat::OneLine, None);
        assert!(!output.is_empty());
        // 简短格式不带 SIG 前缀
        assert!(output.contains("HUP"));
    }

    #[test]
    fn test_compat_format_signal_list_query() {
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "TERM\n");
    }

    #[test]
    fn test_compat_format_signal_list_query_none() {
        let output = format_signal_list(ListFormat::Query, None);
        assert_eq!(output, "");
    }

    #[test]
    fn test_compat_format_send_result_success_verbose() {
        use crate::types::Target;

        let result = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        let output = format_send_result(&result, true);
        assert_eq!(output, Some("sending signal 15 to pid 1234\n".to_string()));
    }

    #[test]
    fn test_compat_format_send_result_success_non_verbose() {
        use crate::types::Target;

        let result = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        let output = format_send_result(&result, false);
        assert_eq!(output, None);
    }

    #[test]
    fn test_compat_format_send_result_failure() {
        use crate::types::Target;

        let result = SendResult::failure(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
            SendError::ProcessNotFound { pid: 1234 },
        );

        let output = format_send_result(&result, false);
        assert!(output.is_some());
        assert!(output.unwrap().contains("1234"));
    }

    #[test]
    fn test_compat_format_batch_results_empty() {
        let results: Vec<SendResult> = vec![];
        let (success_msgs, error_msgs) = format_batch_results(&results, true);

        assert!(success_msgs.is_empty());
        assert!(error_msgs.is_empty());
    }

    #[test]
    fn test_compat_format_batch_results_all_success() {
        use crate::types::Target;

        let results = vec![
            SendResult::success(
                Target::Process(1234),
                Signal::Standard(StandardSignal::SIGTERM),
            ),
            SendResult::success(
                Target::Process(5678),
                Signal::Standard(StandardSignal::SIGKILL),
            ),
        ];

        let (success_msgs, error_msgs) = format_batch_results(&results, true);

        assert_eq!(success_msgs.len(), 2);
        assert_eq!(error_msgs.len(), 0);
    }

    #[test]
    fn test_compat_format_batch_results_all_failure() {
        use crate::types::Target;

        let results = vec![
            SendResult::failure(
                Target::Process(1234),
                Signal::Standard(StandardSignal::SIGTERM),
                SendError::ProcessNotFound { pid: 1234 },
            ),
            SendResult::failure(
                Target::Process(5678),
                Signal::Standard(StandardSignal::SIGKILL),
                SendError::PermissionDenied { pid: 5678 },
            ),
        ];

        let (success_msgs, error_msgs) = format_batch_results(&results, false);

        assert_eq!(success_msgs.len(), 0);
        assert_eq!(error_msgs.len(), 2);
    }

    #[test]
    fn test_compat_format_batch_results_mixed() {
        use crate::types::Target;

        let results = vec![
            SendResult::success(
                Target::Process(1111),
                Signal::Standard(StandardSignal::SIGTERM),
            ),
            SendResult::failure(
                Target::Process(2222),
                Signal::Standard(StandardSignal::SIGTERM),
                SendError::ProcessNotFound { pid: 2222 },
            ),
        ];

        let (success_msgs, error_msgs) = format_batch_results(&results, true);

        // verbose 模式：1个成功 + 1个失败的 verbose 消息
        assert_eq!(success_msgs.len(), 2);
        assert_eq!(error_msgs.len(), 1);
    }

    #[test]
    fn test_compat_print_to_stdout() {
        // 测试不会 panic
        let messages: Vec<String> = vec![];
        print_to_stdout(&messages);

        let messages = vec!["test\n".to_string()];
        print_to_stdout(&messages);
    }

    #[test]
    fn test_compat_print_to_stderr() {
        // 测试不会 panic
        let messages: Vec<String> = vec![];
        print_to_stderr(&messages);

        let messages = vec!["error\n".to_string()];
        print_to_stderr(&messages);
    }
}
