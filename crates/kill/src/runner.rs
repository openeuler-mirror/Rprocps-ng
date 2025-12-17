//! 主运行逻辑模块
//!
//! 本模块负责协调 kill 命令的执行流程，根据配置决定执行的操作类型。
//!
//! # 职责
//!
//! - 根据配置分发到不同的操作处理
//! - 发送信号到目标进程
//! - 列出信号（单行或表格格式）
//! - 查询信号（名称<->编号转换）
//! - 显示 PID（不发送信号）
//!
//! # 退出码
//!
//! - `0`: 成功
//! - `1`: 失败（至少有一个目标失败）
//! - `64`: 部分失败（多个目标，部分成功部分失败）
//!
//! # 示例
//!
//! ```no_run
//! use kill::config::Config;
//! use kill::runner::Runner;
//!
//! let config = Config::default();
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```

use crate::config::Config;
use crate::error::{KillError, Result};
use crate::formatter::KillFormatter;
use crate::signal::{SignalParser, SignalSender};
use crate::types::{Operation, Signal, Target};
use std::fs;

/// Kill 运行器
///
/// 该结构体负责协调 kill 命令的执行流程。
///
/// # 字段
///
/// - `config`: 运行时配置
///
/// # 示例
///
/// ```no_run
/// use kill::config::Config;
/// use kill::runner::Runner;
///
/// let config = Config::default();
/// let runner = Runner::new(config);
/// let exit_code = runner.run();
/// ```
pub struct Runner {
    /// 运行时配置
    config: Config,
}

impl Runner {
    /// 创建新的运行器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::config::Config;
    /// use kill::runner::Runner;
    ///
    /// let config = Config::default();
    /// let runner = Runner::new(config);
    /// ```
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行主逻辑并返回退出码
    ///
    /// 根据配置执行相应的操作，并返回退出码。
    ///
    /// # 返回值
    ///
    /// - `0`: 成功
    /// - `1`: 失败
    /// - `64`: 部分失败（多个目标时）
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::config::Config;
    /// use kill::runner::Runner;
    ///
    /// let config = Config::default();
    /// let runner = Runner::new(config);
    /// let exit_code = runner.run();
    /// ```
    pub fn run(&self) -> i32 {
        match self.execute() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("{}", e);
                e.exit_code()
            }
        }
    }

    /// 执行操作
    ///
    /// 根据配置的操作类型分发到相应的处理方法。
    fn execute(&self) -> Result<()> {
        match &self.config.operation {
            Operation::SendSignal => self.send_signals(),
            Operation::ListSignals => self.list_signals(),
            Operation::ListSignalsTable => self.list_signals_table(),
            Operation::QuerySignal(s) => self.query_signal(s),
            Operation::ShowPid => self.show_pids(),
        }
    }

    /// 发送信号到目标进程
    ///
    /// 遍历所有目标发送信号，支持：
    /// - verbose 模式输出
    /// - queue_value 使用 sigqueue
    /// - require_handler 检查
    /// - timeout 超时后续信号
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 所有目标都成功
    /// - `Err(KillError)`: 至少有一个目标失败
    fn send_signals(&self) -> Result<()> {
        let sender = SignalSender::new();
        let mut has_error = false;
        let mut success_count = 0;
        let mut failure_count = 0;

        // 如果启用了 require_handler，先过滤目标
        let targets = if self.config.require_handler {
            self.filter_targets_with_handler()?
        } else {
            self.config.targets.clone()
        };

        // 如果没有目标，返回错误
        if targets.is_empty() {
            return Err(KillError::NotEnoughArguments);
        }

        // 遍历所有目标发送信号
        for target in &targets {
            let pid = target.as_pid();

            // verbose 模式输出
            if self.config.verbose {
                println!(
                    "sending signal {} to pid {}",
                    self.config.signal.number(),
                    pid
                );
            }

            // 发送信号
            let result = if let Some(value) = self.config.queue_value {
                // 使用 sigqueue 发送信号
                sender.send_queue(*target, self.config.signal, value)
            } else {
                // 使用普通 kill 发送信号
                sender.send(*target, self.config.signal)
            };

            // 处理结果
            match result {
                Ok(()) => {
                    success_count += 1;
                }
                Err(e) => {
                    has_error = true;
                    failure_count += 1;
                    // 输出错误消息
                    eprintln!("kill: ({}) - {}", pid, e);
                }
            }
        }

        // 处理超时后续信号
        if let Some(ref timeout_config) = self.config.timeout {
            self.handle_timeout(&targets, &sender, timeout_config)?;
        }

        // 返回结果
        if has_error {
            if success_count > 0 && failure_count > 0 && targets.len() > 1 {
                // 多个目标，部分成功部分失败，返回 64
                // 通过返回特殊错误来表示
                return Err(KillError::ArgumentError {
                    argument: "partial failure".to_string(),
                });
            }
            // 单个目标失败或全部失败，返回 1
            Err(KillError::NotEnoughArguments)
        } else {
            Ok(())
        }
    }

    /// 过滤有信号处理器的目标
    ///
    /// 检查每个目标进程是否有指定信号的处理器，
    /// 只返回有处理器的目标。
    fn filter_targets_with_handler(&self) -> Result<Vec<Target>> {
        let mut filtered = Vec::new();

        for target in &self.config.targets {
            let pid = target.as_pid();

            // 只检查正数 PID（单个进程）
            if pid > 0 {
                match self.has_signal_handler(pid, self.config.signal) {
                    Ok(true) => {
                        filtered.push(*target);
                    }
                    Ok(false) => {
                        if self.config.verbose && self.config.signal.number() != 0 {
                            println!(
                                "not signalling pid {}, it has no userspace handler for signal {}",
                                pid,
                                self.config.signal.number()
                            );
                        }
                    }
                    Err(_) => {
                        if self.config.verbose && self.config.signal.number() != 0 {
                            println!(
                                "not signalling pid {}, it has no userspace handler for signal {}",
                                pid,
                                self.config.signal.number()
                            );
                        }
                    }
                }
            } else {
                // 负数 PID（进程组或所有进程），直接添加
                filtered.push(*target);
            }
        }

        Ok(filtered)
    }

    /// 检查进程是否有指定信号的处理器
    ///
    /// 通过读取 /proc/[pid]/status 文件中的 SigCgt 字段来判断。
    fn has_signal_handler(&self, pid: i32, signal: Signal) -> Result<bool> {
        let status_path = format!("/proc/{}/status", pid);
        let content = fs::read_to_string(&status_path).map_err(KillError::Io)?;

        // 查找 SigCgt 行（caught signals 的位掩码）
        for line in content.lines() {
            if line.starts_with("SigCgt:") {
                if let Some(mask_str) = line.split_whitespace().nth(1) {
                    if let Ok(mask) = u64::from_str_radix(mask_str, 16) {
                        let signal_num = signal.number();
                        if signal_num > 0 && signal_num <= 64 {
                            let bit = 1u64 << (signal_num - 1);
                            return Ok((mask & bit) != 0);
                        }
                    }
                }
                break;
            }
        }

        Ok(false)
    }

    /// 处理超时后续信号
    ///
    /// 等待指定时间后，检查进程是否仍然存在，
    /// 如果存在则发送后续信号。
    fn handle_timeout(
        &self,
        targets: &[Target],
        sender: &SignalSender,
        timeout_config: &crate::config::TimeoutConfig,
    ) -> Result<()> {
        // 等待指定的超时时间
        std::thread::sleep(std::time::Duration::from_millis(
            timeout_config.milliseconds,
        ));

        // 检查哪些进程仍然存在
        for target in targets {
            let pid = target.as_pid();
            if pid > 0 && self.process_exists(pid) {
                // 进程仍然存在，发送后续信号
                if self.config.verbose {
                    println!(
                        "sending signal {} to pid {}",
                        timeout_config.signal.number(),
                        pid
                    );
                }

                let result = if let Some(value) = self.config.queue_value {
                    sender.send_queue(*target, timeout_config.signal, value)
                } else {
                    sender.send(*target, timeout_config.signal)
                };

                if let Err(e) = result {
                    eprintln!("kill: ({}) - {}", pid, e);
                }
            }
        }

        Ok(())
    }

    /// 检查进程是否存在
    fn process_exists(&self, pid: i32) -> bool {
        unsafe { libc::kill(pid, 0) == 0 }
    }

    /// 列出所有信号（单行格式）
    ///
    /// 对应 `-l` 选项（无参数时）。
    fn list_signals(&self) -> Result<()> {
        let output = KillFormatter::format_signal_list();
        print!("{}", output);
        Ok(())
    }

    /// 以表格格式列出信号
    ///
    /// 对应 `-L` 或 `--table` 选项。
    fn list_signals_table(&self) -> Result<()> {
        let output = KillFormatter::format_signal_table();
        print!("{}", output);
        Ok(())
    }

    /// 查询信号
    ///
    /// 解析信号参数，数字转名称，名称转编号。
    ///
    /// # 参数
    ///
    /// * `signal_spec` - 信号规范字符串
    fn query_signal(&self, signal_spec: &str) -> Result<()> {
        let parser = SignalParser::new();

        // 尝试解析为数字
        if let Ok(num) = signal_spec.parse::<i32>() {
            // 数字转名称
            match parser.parse(&num.to_string()) {
                Ok(signal) => {
                    // 输出信号的短名称（不含 SIG 前缀）
                    println!("{}", signal.short_name());
                    Ok(())
                }
                Err(_) => {
                    let valid_signals = parser.get_valid_signals_list();
                    Err(KillError::invalid_signal(signal_spec, valid_signals))
                }
            }
        } else {
            // 名称转编号
            match parser.parse(signal_spec) {
                Ok(signal) => {
                    // 输出信号编号
                    println!("{}", signal.number());
                    Ok(())
                }
                Err(_) => {
                    let valid_signals = parser.get_valid_signals_list();
                    Err(KillError::invalid_signal(signal_spec, valid_signals))
                }
            }
        }
    }

    /// 仅显示 PID，不发送信号
    ///
    /// 对应 `-p` 或 `--pid` 选项。
    fn show_pids(&self) -> Result<()> {
        for target in &self.config.targets {
            let pid = target.as_pid();

            if self.config.verbose {
                println!(
                    "sending signal {} to pid {}",
                    self.config.signal.number(),
                    pid
                );
            }

            println!("{}", pid);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::StandardSignal;

    #[test]
    fn test_runner_new() {
        let config = Config::default();
        let runner = Runner::new(config);
        assert!(runner.config.targets.is_empty());
    }

    #[test]
    fn test_runner_list_signals() {
        let config = Config {
            operation: Operation::ListSignals,
            ..Default::default()
        };
        let runner = Runner::new(config);

        let result = runner.execute();
        assert!(result.is_ok());
    }

    #[test]
    fn test_runner_list_signals_table() {
        let config = Config {
            operation: Operation::ListSignalsTable,
            ..Default::default()
        };
        let runner = Runner::new(config);

        let result = runner.execute();
        assert!(result.is_ok());
    }

    #[test]
    fn test_runner_query_signal_number_to_name() {
        let config = Config {
            operation: Operation::QuerySignal("15".to_string()),
            ..Default::default()
        };
        let runner = Runner::new(config);

        let result = runner.execute();
        assert!(result.is_ok());
    }

    #[test]
    fn test_runner_query_signal_name_to_number() {
        let config = Config {
            operation: Operation::QuerySignal("TERM".to_string()),
            ..Default::default()
        };
        let runner = Runner::new(config);

        let result = runner.execute();
        assert!(result.is_ok());
    }

    #[test]
    fn test_runner_query_signal_invalid() {
        let config = Config {
            operation: Operation::QuerySignal("INVALID".to_string()),
            ..Default::default()
        };
        let runner = Runner::new(config);

        let result = runner.execute();
        assert!(result.is_err());
    }

    #[test]
    fn test_runner_show_pids() {
        let config = Config {
            operation: Operation::ShowPid,
            targets: vec![Target::Process(1234)],
            ..Default::default()
        };
        let runner = Runner::new(config);

        let result = runner.execute();
        assert!(result.is_ok());
    }

    #[test]
    fn test_runner_show_pids_verbose() {
        let config = Config {
            operation: Operation::ShowPid,
            targets: vec![Target::Process(1234)],
            verbose: true,
            ..Default::default()
        };
        let runner = Runner::new(config);

        let result = runner.execute();
        assert!(result.is_ok());
    }

    #[test]
    fn test_runner_send_signals_no_targets() {
        let config = Config {
            operation: Operation::SendSignal,
            ..Default::default()
        };
        let runner = Runner::new(config);

        let result = runner.execute();
        assert!(result.is_err());
    }

    #[test]
    fn test_runner_send_signals_nonexistent_process() {
        let config = Config {
            operation: Operation::SendSignal,
            targets: vec![Target::Process(999999)],
            signal: Signal::Standard(StandardSignal::SIGTERM),
            ..Default::default()
        };
        let runner = Runner::new(config);

        // 发送到不存在的进程应该失败
        let exit_code = runner.run();
        assert_ne!(exit_code, 0);
    }

    #[test]
    fn test_runner_send_signals_to_self_null_signal() {
        let pid = std::process::id() as i32;
        let config = Config {
            operation: Operation::SendSignal,
            targets: vec![Target::Process(pid)],
            signal: Signal::Null,
            ..Default::default()
        };
        let runner = Runner::new(config);

        // 发送信号 0 到自己应该成功
        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_runner_process_exists() {
        let config = Config::default();
        let runner = Runner::new(config);

        // 当前进程应该存在
        let pid = std::process::id() as i32;
        assert!(runner.process_exists(pid));

        // 不存在的进程
        assert!(!runner.process_exists(999999));
    }

    #[test]
    fn test_runner_run_returns_zero_on_success() {
        let config = Config {
            operation: Operation::ListSignals,
            ..Default::default()
        };
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_runner_run_returns_nonzero_on_failure() {
        let config = Config {
            operation: Operation::SendSignal,
            // 没有目标，应该失败
            ..Default::default()
        };
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_ne!(exit_code, 0);
    }
}
