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

use crate::types::{ListFormat, SendResult, Signal, StandardSignal};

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
    /// 格式化信号列表（-l 选项，单行格式）
    ///
    /// 输出格式与原生 `kill -l` 完全一致，每行 5 个信号，
    /// 使用 `编号) 名称` 格式。
    ///
    /// # 返回值
    ///
    /// 格式化的信号列表字符串，包含所有标准信号和实时信号。
    ///
    /// # 输出格式示例
    ///
    /// ```text
    ///  1) SIGHUP       2) SIGINT       3) SIGQUIT      4) SIGILL       5) SIGTRAP
    ///  6) SIGABRT      7) SIGBUS       8) SIGFPE       9) SIGKILL     10) SIGUSR1
    /// ...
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
        Self::format_signal_table_internal()
    }

    /// 格式化信号表格（-L 选项，表格格式）
    ///
    /// 输出格式与原生 `kill -L` 完全一致。
    /// 实际上 `-l` 和 `-L` 在 util-linux kill 中输出格式相同。
    ///
    /// # 返回值
    ///
    /// 格式化的信号表格字符串。
    ///
    /// # 输出格式示例
    ///
    /// ```text
    ///  1) SIGHUP       2) SIGINT       3) SIGQUIT      4) SIGILL       5) SIGTRAP
    ///  6) SIGABRT      7) SIGBUS       8) SIGFPE       9) SIGKILL     10) SIGUSR1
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

    /// 内部方法：格式化信号表格
    ///
    /// 生成与原生 kill -l/-L 完全一致的输出格式。
    fn format_signal_table_internal() -> String {
        let mut output = String::new();
        let mut items: Vec<(i32, String)> = Vec::new();

        // 收集所有标准信号（1-31）
        for num in 1..=31 {
            if let Some(sig) = StandardSignal::from_number(num) {
                items.push((num, format!("SIG{}", sig.short_name())));
            }
        }

        // 添加实时信号（34-64）
        // SIGRTMIN = 34, SIGRTMAX = 64
        const SIGRTMIN: i32 = 34;
        const SIGRTMAX: i32 = 64;
        const RTMIN_OFFSET: i32 = 15; // SIGRTMIN+15 之后切换到 SIGRTMAX-N 格式

        for num in SIGRTMIN..=SIGRTMAX {
            let offset = num - SIGRTMIN;
            let max_offset = SIGRTMAX - num;

            let name = if offset == 0 {
                "SIGRTMIN".to_string()
            } else if offset <= RTMIN_OFFSET {
                format!("SIGRTMIN+{}", offset)
            } else if max_offset == 0 {
                "SIGRTMAX".to_string()
            } else {
                format!("SIGRTMAX-{}", max_offset)
            };

            items.push((num, name));
        }

        // 每行 5 列的表格布局（与原生 kill 一致）
        const COLS: usize = 5;
        const COL_WIDTH: usize = 16; // 每列宽度

        for (i, chunk) in items.chunks(COLS).enumerate() {
            for (j, (num, name)) in chunk.iter().enumerate() {
                // 格式：" 1) SIGHUP      " 或 "10) SIGUSR1    "
                // 数字右对齐 2 位，名称左对齐
                let formatted = format!("{:2}) {:<width$}", num, name, width = COL_WIDTH - 4);

                // 最后一列不需要尾随空格
                if j == chunk.len() - 1 {
                    output.push_str(formatted.trim_end());
                } else {
                    output.push_str(&formatted);
                }
            }
            // 每行末尾添加换行符
            output.push('\n');

            // 如果不是最后一行，继续
            let _ = i; // 消除未使用警告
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
    use crate::types::SendError;

    // ==================== KillFormatter::format_signal_list() 测试 ====================

    #[test]
    fn test_format_signal_list_not_empty() {
        let output = KillFormatter::format_signal_list();
        assert!(!output.is_empty(), "信号列表不应为空");
    }

    #[test]
    fn test_format_signal_list_contains_standard_signals() {
        let output = KillFormatter::format_signal_list();

        // 验证包含常用标准信号
        assert!(output.contains("SIGHUP"), "应包含 SIGHUP");
        assert!(output.contains("SIGINT"), "应包含 SIGINT");
        assert!(output.contains("SIGQUIT"), "应包含 SIGQUIT");
        assert!(output.contains("SIGKILL"), "应包含 SIGKILL");
        assert!(output.contains("SIGTERM"), "应包含 SIGTERM");
        assert!(output.contains("SIGCHLD"), "应包含 SIGCHLD");
        assert!(output.contains("SIGSYS"), "应包含 SIGSYS");
    }

    #[test]
    fn test_format_signal_list_contains_realtime_signals() {
        let output = KillFormatter::format_signal_list();

        // 验证包含实时信号
        assert!(output.contains("SIGRTMIN"), "应包含 SIGRTMIN");
        assert!(output.contains("SIGRTMAX"), "应包含 SIGRTMAX");
        assert!(output.contains("SIGRTMIN+1"), "应包含 SIGRTMIN+1");
        assert!(output.contains("SIGRTMAX-1"), "应包含 SIGRTMAX-1");
    }

    #[test]
    fn test_format_signal_list_format() {
        let output = KillFormatter::format_signal_list();

        // 验证格式：编号) 名称
        assert!(output.contains(" 1) SIGHUP"), "应包含 ' 1) SIGHUP'");
        assert!(output.contains(" 9) SIGKILL"), "应包含 ' 9) SIGKILL'");
        assert!(output.contains("15) SIGTERM"), "应包含 '15) SIGTERM'");
        assert!(output.contains("31) SIGSYS"), "应包含 '31) SIGSYS'");
        assert!(output.contains("34) SIGRTMIN"), "应包含 '34) SIGRTMIN'");
        assert!(output.contains("64) SIGRTMAX"), "应包含 '64) SIGRTMAX'");
    }

    #[test]
    fn test_format_signal_list_multiline() {
        let output = KillFormatter::format_signal_list();

        // 验证是多行格式
        let lines: Vec<&str> = output.lines().collect();
        assert!(lines.len() > 1, "应该是多行格式");

        // 每行应该有多个信号（5列布局）
        let first_line = lines[0];
        let signal_count = first_line.matches(") SIG").count();
        assert_eq!(signal_count, 5, "每行应该有 5 个信号");
    }

    // ==================== format_signal_table() 测试 ====================

    #[test]
    fn test_format_signal_table_not_empty() {
        let output = KillFormatter::format_signal_table();
        assert!(!output.is_empty(), "信号表格不应为空");
    }

    #[test]
    fn test_format_signal_table_same_as_list() {
        // -l 和 -L 在 util-linux kill 中输出格式相同
        let list = KillFormatter::format_signal_list();
        let table = KillFormatter::format_signal_table();
        assert_eq!(list, table, "-l 和 -L 输出应该相同");
    }

    #[test]
    fn test_format_signal_table_contains_all_standard_signals() {
        let output = KillFormatter::format_signal_table();

        // 验证包含所有 31 个标准信号
        for num in 1..=31 {
            let pattern = format!("{:2}) SIG", num);
            // 对于单位数，格式是 " 1)"
            let pattern_single = format!(" {}) SIG", num);
            assert!(
                output.contains(&pattern) || output.contains(&pattern_single),
                "应包含信号 {}",
                num
            );
        }
    }

    #[test]
    fn test_format_signal_table_contains_all_realtime_signals() {
        let output = KillFormatter::format_signal_table();

        // 验证包含所有实时信号（34-64）
        for num in 34..=64 {
            let pattern = format!("{}) ", num);
            assert!(output.contains(&pattern), "应包含实时信号 {}", num);
        }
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
        let formatter = KillFormatter::default();
        // 验证 Default trait 实现
        let _ = formatter;
    }

    #[test]
    fn test_kill_formatter_clone() {
        let formatter = KillFormatter;
        let cloned = formatter.clone();
        // 验证 Clone trait 实现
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
        assert!(output.contains("SIGHUP"));
        assert!(output.contains("SIGTERM"));
    }

    #[test]
    fn test_compat_format_signal_list_oneline() {
        let output = format_signal_list(ListFormat::OneLine, None);
        assert!(!output.is_empty());
        assert!(output.contains("SIGHUP"));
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
