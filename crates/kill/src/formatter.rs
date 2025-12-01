//! 输出格式化模块
//!
//! 本模块负责格式化输出信号列表和发送结果。
//!
//! # 功能
//!
//! - 格式化信号列表（表格格式、单行格式、查询格式）
//! - 格式化单个发送结果
//! - 格式化批量发送结果
//! - 输出辅助函数
//!
//! # 示例
//!
//! ```no_run
//! use kill::formatter::format_signal_list;
//! use kill::types::ListFormat;
//!
//! // 格式化信号列表（表格格式）
//! let output = format_signal_list(ListFormat::Table, None);
//! println!("{}", output);
//! ```

use crate::signal::SignalParser;
use crate::types::{ListFormat, SendResult, Signal};

/// 格式化信号列表输出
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
///
/// # 示例
///
/// ```no_run
/// use kill::formatter::format_signal_list;
/// use kill::types::{ListFormat, Signal, StandardSignal};
///
/// // 表格格式
/// let output = format_signal_list(ListFormat::Table, None);
///
/// // 单行格式
/// let output = format_signal_list(ListFormat::OneLine, None);
///
/// // 查询格式
/// let signal = Signal::Standard(StandardSignal::SIGTERM);
/// let output = format_signal_list(ListFormat::Query, Some(signal));
/// ```
pub fn format_signal_list(format: ListFormat, query: Option<Signal>) -> String {
    let parser = SignalParser::new();

    match format {
        ListFormat::Table => parser.list_signals(ListFormat::Table),
        ListFormat::OneLine => parser.list_signals(ListFormat::OneLine),
        ListFormat::Query => {
            if let Some(signal) = query {
                // 返回信号的短名称，添加换行符以匹配原生 kill 命令
                format!("{}\n", signal.short_name())
            } else {
                // 如果没有提供查询信号，返回空字符串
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
/// * `Some(String)` - 需要输出的消息（成功且 verbose=true，或失败）
/// * `None` - 不需要输出（成功且 verbose=false）
///
/// # 输出格式
///
/// - 成功 + verbose=true: `"sent <signal> to <target>\n"`
/// - 成功 + verbose=false: `None`（静默成功）
/// - 失败: `"kill: (<pid>): <error>\n"`
///
/// # 示例
///
/// ```no_run
/// use kill::formatter::format_send_result;
/// use kill::types::{SendResult, Target, Signal, StandardSignal};
///
/// // 成功 + verbose
/// let result = SendResult::success(
///     Target::Process(1234),
///     Signal::Standard(StandardSignal::SIGTERM),
/// );
/// let output = format_send_result(&result, true);
/// assert_eq!(output, Some("sent SIGTERM to process 1234\n".to_string()));
///
/// // 成功 + 非 verbose
/// let output = format_send_result(&result, false);
/// assert_eq!(output, None);
///
/// // 失败
/// use kill::types::SendError;
/// let result = SendResult::failure(
///     Target::Process(1234),
///     Signal::Standard(StandardSignal::SIGTERM),
///     SendError::ProcessNotFound { pid: 1234 },
/// );
/// let output = format_send_result(&result, false);
/// assert_eq!(output, Some("kill: (1234): process 1234 not found\n".to_string()));
/// ```
pub fn format_send_result(result: &SendResult, verbose: bool) -> Option<String> {
    if result.is_success() {
        // 成功时，只有在 verbose 模式下才输出
        if verbose {
            // 匹配原生 kill 的 verbose 输出格式：
            // "sending signal <number> to pid <pid>"
            Some(format!(
                "sending signal {} to pid {}\n",
                result.signal.number(),
                result.target_pid()
            ))
        } else {
            None
        }
    } else {
        // 失败时，总是输出错误信息
        // 格式：kill: sending signal to <pid> failed: <reason>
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
/// 返回 `(success_messages, error_messages)` 元组：
/// - `success_messages`: 成功消息列表（仅在 verbose=true 时非空）
/// - `error_messages`: 错误消息列表
///
/// # 行为
///
/// - 遍历所有结果，调用 `format_send_result()` 格式化每个结果
/// - 成功消息仅在 verbose 模式下收集
/// - 错误消息总是收集
/// - 保持结果的原始顺序
///
/// # 示例
///
/// ```no_run
/// use kill::formatter::format_batch_results;
/// use kill::types::{SendResult, Target, Signal, StandardSignal, SendError};
///
/// let results = vec![
///     SendResult::success(
///         Target::Process(1234),
///         Signal::Standard(StandardSignal::SIGTERM),
///     ),
///     SendResult::failure(
///         Target::Process(5678),
///         Signal::Standard(StandardSignal::SIGTERM),
///         SendError::ProcessNotFound { pid: 5678 },
///     ),
/// ];
///
/// let (success_msgs, error_msgs) = format_batch_results(&results, true);
/// assert_eq!(success_msgs.len(), 1);
/// assert_eq!(error_msgs.len(), 1);
/// ```
pub fn format_batch_results(results: &[SendResult], verbose: bool) -> (Vec<String>, Vec<String>) {
    let mut success_messages = Vec::new();
    let mut error_messages = Vec::new();

    for result in results {
        if result.is_success() {
            // 成功：只在 verbose 模式下输出到 stdout
            if let Some(message) = format_send_result(result, verbose) {
                success_messages.push(message);
            }
        } else {
            // 失败：
            // - verbose 模式：输出 "sending signal X to pid Y" 到 stdout
            // - 总是输出错误信息到 stderr，格式：kill: sending signal to <pid> failed: <reason>
            if verbose {
                success_messages.push(format!(
                    "sending signal {} to pid {}\n",
                    result.signal.number(),
                    result.target_pid()
                ));
            }
            // 错误信息总是输出到 stderr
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
/// 将消息列表输出到标准输出（stdout），不添加额外的换行符。
/// 每个消息应该已经包含必要的换行符。
///
/// # 参数
///
/// * `messages` - 要输出的消息列表
///
/// # 示例
///
/// ```no_run
/// use kill::formatter::print_to_stdout;
///
/// let messages = vec![
///     "sent SIGTERM to process 1234\n".to_string(),
///     "sent SIGKILL to process 5678\n".to_string(),
/// ];
/// print_to_stdout(&messages);
/// ```
pub fn print_to_stdout(messages: &[String]) {
    for message in messages {
        print!("{message}");
    }
}

/// 输出消息到标准错误
///
/// 将消息列表输出到标准错误（stderr），不添加额外的换行符。
/// 每个消息应该已经包含必要的换行符。
///
/// # 参数
///
/// * `messages` - 要输出的消息列表
///
/// # 示例
///
/// ```no_run
/// use kill::formatter::print_to_stderr;
///
/// let messages = vec![
///     "kill: (1234): process 1234 not found\n".to_string(),
///     "kill: (5678): permission denied for process 5678\n".to_string(),
/// ];
/// print_to_stderr(&messages);
/// ```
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
    use crate::types::StandardSignal;

    #[test]
    fn test_format_signal_list_table() {
        let output = format_signal_list(ListFormat::Table, None);

        // 验证输出不为空
        assert!(!output.is_empty());

        // 验证包含短信号名称（表格格式使用短名称）
        assert!(output.contains("HUP"));
        assert!(output.contains("INT"));
        assert!(output.contains("TERM"));
        assert!(output.contains("KILL"));

        // 验证包含编号（格式为 " 1 HUP"，不是 "1)"）
        assert!(output.contains(" 1 "));
        assert!(output.contains(" 9 "));
        assert!(output.contains("15 "));

        // 验证是多行格式
        assert!(output.contains('\n'));
    }

    #[test]
    fn test_format_signal_list_oneline() {
        let output = format_signal_list(ListFormat::OneLine, None);

        // 验证输出不为空
        assert!(!output.is_empty());

        // 验证包含短名称
        assert!(output.contains("HUP"));
        assert!(output.contains("INT"));
        assert!(output.contains("TERM"));
        assert!(output.contains("KILL"));

        // 验证不包含 "SIG" 前缀
        assert!(!output.contains("SIG"));

        // OneLine格式实际上是多行的（每行多个信号名称）
        assert!(output.contains('\n'));
    }

    #[test]
    fn test_format_signal_list_query_with_signal() {
        // 测试标准信号查询（现在包含换行符）
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "TERM\n");

        let signal = Signal::Standard(StandardSignal::SIGKILL);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "KILL\n");

        // 测试实时信号查询
        let signal = Signal::Realtime(0);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "RTMIN\n");

        let signal = Signal::Realtime(5);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "RTMIN+5\n");
    }

    #[test]
    fn test_format_send_result_success_verbose() {
        use crate::types::{SendResult, StandardSignal, Target};

        let result = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        let output = format_send_result(&result, true);
        assert_eq!(output, Some("sending signal 15 to pid 1234\n".to_string()));
    }

    #[test]
    fn test_format_send_result_success_non_verbose() {
        use crate::types::{SendResult, StandardSignal, Target};

        let result = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        let output = format_send_result(&result, false);
        assert_eq!(output, None);
    }

    #[test]
    fn test_format_send_result_process_not_found() {
        use crate::types::{SendError, SendResult, StandardSignal, Target};

        let result = SendResult::failure(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
            SendError::ProcessNotFound { pid: 1234 },
        );

        let output = format_send_result(&result, false);
        assert_eq!(
            output,
            Some("kill: sending signal to 1234 failed: No such process\n".to_string())
        );

        // verbose 模式下也应该输出错误
        let output = format_send_result(&result, true);
        assert_eq!(
            output,
            Some("kill: sending signal to 1234 failed: No such process\n".to_string())
        );
    }

    #[test]
    fn test_format_send_result_permission_denied() {
        use crate::types::{SendError, SendResult, StandardSignal, Target};

        let result = SendResult::failure(
            Target::Process(1),
            Signal::Standard(StandardSignal::SIGKILL),
            SendError::PermissionDenied { pid: 1 },
        );

        let output = format_send_result(&result, false);
        assert_eq!(
            output,
            Some("kill: sending signal to 1 failed: Operation not permitted\n".to_string())
        );
    }

    #[test]
    fn test_format_send_result_invalid_signal() {
        use crate::types::{SendError, SendResult, StandardSignal, Target};

        let result = SendResult::failure(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
            SendError::InvalidSignal { signal: 999 },
        );

        let output = format_send_result(&result, false);
        assert_eq!(
            output,
            Some("kill: sending signal to 1234 failed: unknown signal: 999\n".to_string())
        );
    }

    #[test]
    fn test_format_send_result_system_error() {
        use crate::types::{SendError, SendResult, StandardSignal, Target};

        let result = SendResult::failure(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
            SendError::SystemError {
                errno: 5,
                message: "I/O error".to_string(),
            },
        );

        let output = format_send_result(&result, false);
        assert_eq!(
            output,
            Some("kill: sending signal to 1234 failed: I/O error (errno: 5)\n".to_string())
        );
    }

    #[test]
    fn test_format_batch_results_empty() {
        let results: Vec<SendResult> = vec![];
        let (success_msgs, error_msgs) = format_batch_results(&results, true);

        assert!(success_msgs.is_empty());
        assert!(error_msgs.is_empty());
    }

    #[test]
    fn test_format_batch_results_all_success_verbose() {
        use crate::types::{SendResult, StandardSignal, Target};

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
        assert!(success_msgs[0].contains("1234"));
        assert!(success_msgs[1].contains("5678"));
    }

    #[test]
    fn test_format_batch_results_all_success_non_verbose() {
        use crate::types::{SendResult, StandardSignal, Target};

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

        let (success_msgs, error_msgs) = format_batch_results(&results, false);

        // 非 verbose 模式下，成功消息为空
        assert_eq!(success_msgs.len(), 0);
        assert_eq!(error_msgs.len(), 0);
    }

    #[test]
    fn test_format_batch_results_all_failures() {
        use crate::types::{SendError, SendResult, StandardSignal, Target};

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
        assert!(error_msgs[0].contains("1234"));
        assert!(error_msgs[0].contains("No such process"));
        assert!(error_msgs[1].contains("5678"));
        assert!(error_msgs[1].contains("Operation not permitted"));
    }

    #[test]
    fn test_format_batch_results_mixed() {
        use crate::types::{SendError, SendResult, StandardSignal, Target};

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
            SendResult::success(
                Target::Process(3333),
                Signal::Standard(StandardSignal::SIGKILL),
            ),
            SendResult::failure(
                Target::Process(4444),
                Signal::Standard(StandardSignal::SIGTERM),
                SendError::PermissionDenied { pid: 4444 },
            ),
        ];

        // verbose 模式：成功的2个 + 失败的2个也会输出"sending signal"消息
        let (success_msgs, error_msgs) = format_batch_results(&results, true);
        assert_eq!(success_msgs.len(), 4); // 2个成功 + 2个失败的"sending signal"
        assert_eq!(error_msgs.len(), 2);
        assert!(success_msgs[0].contains("1111"));
        assert!(success_msgs[1].contains("2222")); // 失败的也输出"sending signal"
        assert!(success_msgs[2].contains("3333"));
        assert!(success_msgs[3].contains("4444")); // 失败的也输出"sending signal"
        assert!(error_msgs[0].contains("2222"));
        assert!(error_msgs[1].contains("4444"));

        // 非 verbose 模式
        let (success_msgs, error_msgs) = format_batch_results(&results, false);
        assert_eq!(success_msgs.len(), 0);
        assert_eq!(error_msgs.len(), 2);
    }

    #[test]
    fn test_print_to_stdout() {
        // 测试空消息列表
        let messages: Vec<String> = vec![];
        print_to_stdout(&messages); // 应该不会 panic

        // 测试单个消息
        let messages = vec!["test message\n".to_string()];
        print_to_stdout(&messages); // 应该不会 panic

        // 测试多个消息
        let messages = vec![
            "message 1\n".to_string(),
            "message 2\n".to_string(),
            "message 3\n".to_string(),
        ];
        print_to_stdout(&messages); // 应该不会 panic
    }

    #[test]
    fn test_print_to_stderr() {
        // 测试空消息列表
        let messages: Vec<String> = vec![];
        print_to_stderr(&messages); // 应该不会 panic

        // 测试单个消息
        let messages = vec!["error message\n".to_string()];
        print_to_stderr(&messages); // 应该不会 panic

        // 测试多个消息
        let messages = vec![
            "error 1\n".to_string(),
            "error 2\n".to_string(),
            "error 3\n".to_string(),
        ];
        print_to_stderr(&messages); // 应该不会 panic
    }
}
