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
//!     require_handler: false,
//!     queue_value: None,
//!     all: false,
//!     timeout: None,
//! };
//! let exit_code = run(&config);
//! assert_eq!(exit_code, 0);
//! ```

use crate::formatter;
use crate::sender::SignalSender;
use crate::types::{Config, Signal};
use std::fs;

/// 检查进程是否有指定信号的处理器
///
/// 通过读取 /proc/[pid]/status 文件中的 SigCgt (caught signals) 字段来判断。
///
/// # 参数
///
/// * `pid` - 进程 ID
/// * `signal` - 要检查的信号
///
/// # 返回值
///
/// * `Ok(true)` - 进程有该信号的处理器
/// * `Ok(false)` - 进程没有该信号的处理器
/// * `Err(String)` - 读取失败（进程不存在或无权限）
fn has_signal_handler(pid: i32, signal: Signal) -> Result<bool, String> {
    let status_path = format!("/proc/{}/status", pid);
    let content = fs::read_to_string(&status_path)
        .map_err(|e| format!("cannot read {}: {}", status_path, e))?;
    
    // 查找 SigCgt 行（caught signals 的位掩码）
    for line in content.lines() {
        if line.starts_with("SigCgt:") {
            if let Some(mask_str) = line.split_whitespace().nth(1) {
                // 解析十六进制掩码
                if let Ok(mask) = u64::from_str_radix(mask_str, 16) {
                    let signal_num = signal.number();
                    if signal_num > 0 && signal_num <= 64 {
                        // 检查对应位是否被设置
                        let bit = 1u64 << (signal_num - 1);
                        return Ok((mask & bit) != 0);
                    }
                }
            }
            break;
        }
    }
    
    // 如果找不到 SigCgt 行或解析失败，返回 false
    Ok(false)
}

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
///     require_handler: false,
///     queue_value: None,
///     all: false,
///     timeout: None,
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
        
        // 如果启用了 require_handler，先检查信号处理器
        if config.require_handler {
            let mut filtered_targets = Vec::new();
            let mut has_error = false;
            
            for target in &config.targets {
                let pid = target.as_pid();
                // 只检查正数 PID（单个进程）
                if pid > 0 {
                    match has_signal_handler(pid, config.signal) {
                        Ok(true) => {
                            // 有信号处理器，添加到目标列表
                            filtered_targets.push(*target);
                        }
                        Ok(false) => {
                            // 没有信号处理器
                            // 只有在 verbose 模式且不是信号 0 时才输出消息
                            if config.verbose && config.signal.number() != 0 {
                                println!("not signalling pid {}, it has no userspace handler for signal {}",
                                        pid, config.signal.number());
                            }
                            has_error = true;
                        }
                        Err(_) => {
                            // 读取失败（进程不存在）
                            // 只有在 verbose 模式且不是信号 0 时才输出消息
                            if config.verbose && config.signal.number() != 0 {
                                println!("not signalling pid {}, it has no userspace handler for signal {}",
                                        pid, config.signal.number());
                            }
                            has_error = true;
                        }
                    }
                } else {
                    // 负数 PID（进程组或所有进程），直接添加
                    // 注意：原生 kill 对进程组也会检查，但实现较复杂，这里简化处理
                    filtered_targets.push(*target);
                }
            }
            
            // 如果所有目标都被过滤掉了，返回错误码
            if filtered_targets.is_empty() {
                return 1;
            }
            
            // 使用过滤后的目标列表发送信号
            let sender = SignalSender::new();
            
            // 根据是否有 queue_value 选择发送方式
            let results = if let Some(value) = config.queue_value {
                // 使用 sigqueue 发送信号并传递值
                filtered_targets
                    .iter()
                    .map(|&target| sender.send_with_value(target, config.signal, value))
                    .collect()
            } else {
                // 使用普通 kill 发送信号
                sender.send_batch(&filtered_targets, config.signal)
            };
            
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
            
            // 如果有任何错误（包括被过滤的目标），返回 1
            if has_error || results.iter().any(|r| r.is_failure()) {
                return 1;
            }
            
            return 0;
        }
        
        // 正常发送模式（不检查信号处理器）
        let sender = SignalSender::new();
        
        // 根据是否有 queue_value 选择发送方式
        let results = if let Some(value) = config.queue_value {
            // 使用 sigqueue 发送信号并传递值
            config.targets
                .iter()
                .map(|&target| sender.send_with_value(target, config.signal, value))
                .collect()
        } else {
            // 使用普通 kill 发送信号
            sender.send_batch(&config.targets, config.signal)
        };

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
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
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
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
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
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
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
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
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
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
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
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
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
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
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
            require_handler: false,
            queue_value: None,
            all: false,
            timeout: None,
        };

        let exit_code = run(&config);

        // 应该返回 0（成功）
        assert_eq!(exit_code, 0);
    }
}
