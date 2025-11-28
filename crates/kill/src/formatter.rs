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
use crate::types::{ListFormat, Signal};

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
}