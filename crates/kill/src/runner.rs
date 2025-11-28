//! 程序运行器模块
//!
//! 本模块负责协调程序的执行流程，根据配置决定执行列表模式还是发送模式。
//!
//! # 职责
//!
//! - 解析配置并决定执行模式
//! - 列表模式：格式化并输出信号列表
//! - 发送模式：发送信号到目标进程并输出结果
//! - 返回适当的退出码
//!
//! # 退出码
//!
//! - `0`: 成功（列表模式总是返回 0，发送模式所有目标都成功）
//! - `1`: 失败（发送模式至少有一个目标失败）
//!
//! # 示例
//!
//! ```no_run
//! use kill::runner::run;
//! use kill::types::{Config, Signal, StandardSignal, ListFormat};
//!
//! // 列表模式
//! let config = Config {
//!     signal: Signal::Standard(StandardSignal::SIGTERM),
//!     targets: vec![],
//!     list_signals: true,
//!     list_format: Some(ListFormat::Table),
//!     query_signal: None,
//!     verbose: false,
//! };
//! let exit_code = run(&config);
//! assert_eq!(exit_code, 0);
//! ```

#[allow(unused_imports)]
use crate::formatter;
#[allow(unused_imports)]
use crate::sender::SignalSender;
use crate::types::Config;

/// 运行 kill 命令
///
/// 根据配置执行相应的操作：列表模式或发送模式。
///
/// # 参数
///
/// * `config` - 命令配置
///
/// # 返回值
///
/// 返回退出码：
/// - `0`: 成功
/// - `1`: 失败（仅在发送模式下，至少有一个目标失败）
///
/// # 列表模式
///
/// 当 `config.list_signals` 为 `true` 时，格式化并输出信号列表。
/// 列表模式总是返回退出码 0。
///
/// # 发送模式
///
/// 当 `config.list_signals` 为 `false` 时，向目标进程发送信号。
/// 如果所有目标都成功，返回 0；如果至少有一个失败，返回 1。
///
/// # 示例
///
/// ```no_run
/// use kill::runner::run;
/// use kill::types::{Config, Signal, Target, StandardSignal, ListFormat};
///
/// // 发送模式
/// let config = Config {
///     signal: Signal::Standard(StandardSignal::SIGTERM),
///     targets: vec![Target::Process(1234)],
///     list_signals: false,
///     list_format: Some(ListFormat::Table),
///     query_signal: None,
///     verbose: false,
/// };
/// let exit_code = run(&config);
/// // exit_code 取决于信号发送是否成功
/// ```
pub fn run(config: &Config) -> i32 {
    if config.list_signals {
        // 列表模式：格式化并输出信号列表
        let list_format = config.list_format.unwrap_or(crate::types::ListFormat::Table);
        let output = formatter::format_signal_list(list_format, config.query_signal);
        formatter::print_to_stdout(&[output]);
        
        // 列表模式总是返回 0
        0
    } else {
        // TODO: 实现发送模式
        // 这将在 Task 5.8 中实现
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ListFormat, Signal, StandardSignal};

    #[test]
    fn test_run_list_mode_table() {
        let config = Config {
            signal: Signal::Standard(StandardSignal::SIGTERM),
            targets: vec![],
            list_signals: true,
            list_format: Some(ListFormat::Table),
            query_signal: None,
            verbose: false,
        };

        let exit_code = run(&config);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_list_mode_oneline() {
        let config = Config {
            signal: Signal::Standard(StandardSignal::SIGTERM),
            targets: vec![],
            list_signals: true,
            list_format: Some(ListFormat::OneLine),
            query_signal: None,
            verbose: false,
        };

        let exit_code = run(&config);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_list_mode_query() {
        let config = Config {
            signal: Signal::Standard(StandardSignal::SIGTERM),
            targets: vec![],
            list_signals: true,
            list_format: Some(ListFormat::Query),
            query_signal: Some(Signal::Standard(StandardSignal::SIGTERM)),
            verbose: false,
        };

        let exit_code = run(&config);
        assert_eq!(exit_code, 0);
    }
}