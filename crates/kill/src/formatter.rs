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
                // 返回信号的短名称
                signal.short_name()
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
            Some(format!(
                "sent {} to {}\n",
                result.signal.name(),
                result.target
            ))
        } else {
            None
        }
    } else {
        // 失败时，总是输出错误信息
        let error = result.error().unwrap();
        Some(format!("kill: ({}): {}\n", result.target_pid(), error))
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

        // 验证包含信号名称
        assert!(output.contains("SIGHUP"));
        assert!(output.contains("SIGINT"));
        assert!(output.contains("SIGTERM"));
        assert!(output.contains("SIGKILL"));

        // 验证包含编号
        assert!(output.contains("1)"));
        assert!(output.contains("9)"));
        assert!(output.contains("15)"));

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

        // 验证不包含完整名称
        assert!(!output.contains("SIGHUP"));
        assert!(!output.contains("SIGINT"));

        // 验证是单行格式（不包含换行符）
        assert!(!output.contains('\n'));
    }

    #[test]
    fn test_format_signal_list_query_with_signal() {
        // 测试标准信号查询
        let signal = Signal::Standard(StandardSignal::SIGTERM);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "TERM");

        let signal = Signal::Standard(StandardSignal::SIGKILL);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "KILL");

        // 测试实时信号查询
        let signal = Signal::Realtime(0);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "RTMIN");

        let signal = Signal::Realtime(5);
        let output = format_signal_list(ListFormat::Query, Some(signal));
        assert_eq!(output, "RTMIN+5");
    }

    #[test]
    fn test_format_send_result_success_verbose() {
        use crate::types::{SendResult, StandardSignal, Target};

        let result = SendResult::success(
            Target::Process(1234),
            Signal::Standard(StandardSignal::SIGTERM),
        );

        let output = format_send_result(&result, true);
        assert_eq!(output, Some("sent SIGTERM to process 1234\n".to_string()));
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
            Some("kill: (1234): process 1234 not found\n".to_string())
        );

        // verbose 模式下也应该输出错误
        let output = format_send_result(&result, true);
        assert_eq!(
            output,
            Some("kill: (1234): process 1234 not found\n".to_string())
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
            Some("kill: (1): permission denied for process 1\n".to_string())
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
            Some("kill: (1234): invalid signal: 999\n".to_string())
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
            Some("kill: (1234): I/O error (errno: 5)\n".to_string())
        );
    }
}