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
//!     print_pids: false,
//! };
//! let exit_code = run(&config);
//! assert_eq!(exit_code, 0);
//! ```

use crate::formatter;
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
///     print_pids: false,
/// };
/// let exit_code = run(&config);
/// // exit_code 取决于信号发送是否成功
/// ```
pub fn run(config: &Config) -> i32 {
    if config.list_signals {
        // 列表模式：格式化并输出信号列表
        let list_format = config
            .list_format
            .unwrap_or(crate::types::ListFormat::Table);
        let output = formatter::format_signal_list(list_format, config.query_signal);
        formatter::print_to_stdout(&[output]);

        // 列表模式总是返回 0
        0
    } else if config.print_pids {
        // 打印 PID 模式：仅打印目标进程的 PID，不发送信号
        // 如果启用了 verbose，也输出 "sending signal" 消息（但实际不发送）
        for target in &config.targets {
            if config.verbose {
                println!("sending signal {} to pid {}", config.signal.number(), target.as_pid());
            }
            println!("{}", target.as_pid());
        }
        
        // 打印 PID 模式总是返回 0
        0
    } else {
        // 发送模式：向目标进程发送信号
        let sender = SignalSender::new();
        let results = sender.send_batch(&config.targets, config.signal);

        // 格式化结果
        let (success_msgs, error_msgs) = formatter::format_batch_results(&results, config.verbose);

        // 输出成功消息到 stdout
        if !success_msgs.is_empty() {
            formatter::print_to_stdout(&success_msgs);
        }

        // 输出错误消息到 stderr
        if !error_msgs.is_empty() {
            formatter::print_to_stderr(&error_msgs);
        }

        // 检查是否有失败
        let has_failure = results.iter().any(|r| r.is_failure());
        let has_success = results.iter().any(|r| r.is_success());

        // 返回退出码：
        // - 全部成功：返回 0
        // - 单个目标失败：返回 1
        // - 多个目标部分失败：返回 64
        // 符合 util-linux kill 命令的行为
        if has_failure {
            if has_success && results.len() > 1 {
                // 多个目标，部分成功部分失败
                64
            } else {
                // 单个目标失败，或全部失败
                1
            }
        } else {
            0
        }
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
            print_pids: false,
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
            print_pids: false,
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
            print_pids: false,
        };

        let exit_code = run(&config);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_send_mode_single_success() {
        // 测试发送模式 - 单个进程成功
        use crate::types::Target;

        let config = Config {
            targets: vec![Target::Process(1)],
            signal: Signal::Standard(StandardSignal::SIGTERM),
            list_signals: false,
            list_format: None,
            query_signal: None,
            verbose: false,
            print_pids: false,
        };

        let exit_code = run(&config);

        // 应该返回 0（成功）
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_send_mode_multiple_success() {
        // 测试发送模式 - 多个进程全部成功
        use crate::types::Target;

        let config = Config {
            targets: vec![Target::Process(1), Target::Process(2)],
            signal: Signal::Standard(StandardSignal::SIGTERM),
            list_signals: false,
            list_format: None,
            query_signal: None,
            verbose: false,
            print_pids: false,
        };

        let exit_code = run(&config);

        // 应该返回 0（全部成功）
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_send_mode_single_failure() {
        // 测试发送模式 - 单个进程失败（无效 PID）
        use crate::types::Target;

        let config = Config {
            targets: vec![Target::Process(999999)],
            signal: Signal::Standard(StandardSignal::SIGTERM),
            list_signals: false,
            list_format: None,
            query_signal: None,
            verbose: false,
            print_pids: false,
        };

        let exit_code = run(&config);

        // 应该返回 1（失败）
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_send_mode_mixed_results() {
        // 测试发送模式 - 混合结果（部分成功，部分失败）
        use crate::types::Target;

        let config = Config {
            targets: vec![Target::Process(1), Target::Process(999999)],
            signal: Signal::Standard(StandardSignal::SIGTERM),
            list_signals: false,
            list_format: None,
            query_signal: None,
            verbose: false,
            print_pids: false,
        };

        let exit_code = run(&config);

        // 应该返回 64（多个目标，部分失败）
        assert_eq!(exit_code, 64);
    }

    #[test]
    fn test_run_send_mode_verbose() {
        // 测试发送模式 - verbose 模式
        use crate::types::Target;

        let config = Config {
            targets: vec![Target::Process(1)],
            signal: Signal::Standard(StandardSignal::SIGKILL),
            list_signals: false,
            list_format: None,
            query_signal: None,
            verbose: true,
            print_pids: false,
        };

        let exit_code = run(&config);

        // 应该返回 0（成功）
        assert_eq!(exit_code, 0);
    }
}
