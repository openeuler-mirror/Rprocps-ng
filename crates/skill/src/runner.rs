//! 程序运行器
//!
//! 定义 skill 命令的主运行逻辑。
//!
use std::io::{self, BufRead, Write};

use crate::collector::ProcessCollector;
use crate::config::Config;
use crate::matcher::ProcessMatcher;
use crate::signal::SignalSender;
use crate::types::{MatchedProcess, Signal};

/// Skill 运行器
///
/// 协调进程采集、匹配和信号发送的主要组件。
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 进程采集器
    collector: ProcessCollector,
    /// 进程匹配器
    matcher: ProcessMatcher,
}

impl Runner {
    /// 创建新的运行器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    pub fn new(config: Config) -> Self {
        let collector = ProcessCollector::new();
        let matcher = ProcessMatcher::new(config.criteria.clone());
        Self {
            config,
            collector,
            matcher,
        }
    }

    /// 执行主逻辑
    ///
    /// 协调采集、匹配、发送流程，返回退出码。
    ///
    /// # 返回值
    ///
    /// * `0` - 成功发送信号到至少一个进程
    /// * `1` - 发生错误或无匹配进程
    pub fn run(&self) -> i32 {
        // 检查是否有选择条件
        if self.config.criteria.is_empty() {
            eprintln!("skill: no process selection criteria");
            return 1;
        }

        // 查找匹配的进程
        let matched = match self.collector.find_matching(&self.matcher) {
            Ok(processes) => processes,
            Err(e) => {
                eprintln!("{}", e);
                return e.exit_code();
            }
        };

        // 检查是否有匹配的进程
        if matched.is_empty() {
            // 与上游行为一致：无匹配进程时静默返回
            return 0;
        }

        // 发送信号
        self.send_signals(&matched)
    }

    /// 向匹配进程发送信号
    ///
    /// # 参数
    ///
    /// * `processes` - 匹配的进程列表
    ///
    /// # 返回值
    ///
    /// * `0` - 成功发送信号到至少一个进程
    /// * `1` - 所有进程都发送失败
    fn send_signals(&self, processes: &[MatchedProcess]) -> i32 {
        let sender = SignalSender::new();
        let mut success_count = 0;
        let mut error_count = 0;

        for process in processes {
            // 交互模式下询问确认
            if self.config.interactive && !self.confirm(process) {
                continue;
            }

            // 模拟模式下不实际发送信号，但在 verbose 模式下需要检查权限
            if self.config.no_action {
                if self.config.verbose {
                    // 在 no-action 模式下，使用信号 0 检查权限
                    let check_signal = Signal {
                        number: 0,
                        name: "NULL",
                    };
                    let tty_str = process.tty.as_deref().unwrap_or("?");
                    match sender.send(process.pid, check_signal) {
                        Ok(()) => {
                            // 原生格式：tty user pid command status
                            // 命令名称截断为 16 个字符以匹配原生行为
                            let cmd = truncate_command(&process.command, 16);
                            eprintln!(
                                "{:<8} {:<8} {:>5} {:<18} Success",
                                tty_str, process.user, process.pid, cmd
                            );
                            success_count += 1;
                        }
                        Err(e) => {
                            // 输出错误状态
                            let status = match e {
                                crate::error::SkillError::PermissionDenied { .. } => {
                                    "Operation not permitted"
                                }
                                crate::error::SkillError::NoSuchProcess { .. } => "No such process",
                                _ => "Error",
                            };
                            let cmd = truncate_command(&process.command, 16);
                            eprintln!(
                                "{:<8} {:<8} {:>5} {:<18} {}",
                                tty_str, process.user, process.pid, cmd, status
                            );
                            error_count += 1;
                        }
                    }
                } else {
                    // 原生 skill 的 no-action 行为：输出 PID（除非在 verbose 模式下）
                    println!("{}", process.pid);
                    success_count += 1;
                }
                continue;
            }

            // 发送信号
            match sender.send(process.pid, self.config.signal) {
                Ok(()) => {
                    if self.config.verbose {
                        let tty_str = process.tty.as_deref().unwrap_or("?");
                        let cmd = truncate_command(&process.command, 16);
                        eprintln!(
                            "{:<8} {:<8} {:>5} {:<18} Success",
                            tty_str, process.user, process.pid, cmd
                        );
                    }
                    success_count += 1;
                }
                Err(e) => {
                    if self.config.verbose {
                        let tty_str = process.tty.as_deref().unwrap_or("?");
                        let status = match e {
                            crate::error::SkillError::PermissionDenied { .. } => {
                                "Operation not permitted"
                            }
                            crate::error::SkillError::NoSuchProcess { .. } => "No such process",
                            _ => "Error",
                        };
                        let cmd = truncate_command(&process.command, 16);
                        eprintln!(
                            "{:<8} {:<8} {:>5} {:<18} {}",
                            tty_str, process.user, process.pid, cmd, status
                        );
                    } else {
                        // 输出错误信息
                        eprintln!("{}", e);
                    }
                    error_count += 1;
                }
            }
        }

        // 如果至少有一个成功，返回 0
        if success_count > 0 {
            0
        } else if error_count > 0 {
            1
        } else {
            // 所有进程都被跳过（交互模式下用户拒绝）
            0
        }
    }

    /// 交互确认
    ///
    /// 在交互模式下询问用户是否向指定进程发送信号。
    ///
    /// # 参数
    ///
    /// * `process` - 要确认的进程
    ///
    /// # 返回值
    ///
    /// * `true` - 用户确认发送
    /// * `false` - 用户拒绝发送
    fn confirm(&self, process: &MatchedProcess) -> bool {
        let tty_str = process.tty.as_deref().unwrap_or("?");
        print!(
            "Signal {} {}(pid {}) on {} ? (y/n) ",
            self.config.signal.name, process.command, process.pid, tty_str
        );

        // 刷新输出缓冲区
        if io::stdout().flush().is_err() {
            return false;
        }

        // 读取用户输入
        let stdin = io::stdin();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).is_err() {
            return false;
        }

        // 检查用户输入
        let response = line.trim().to_lowercase();
        response == "y" || response == "yes"
    }
}

/// 截断命令名称以匹配原生 skill 的行为
///
/// 原生 skill 将命令名称截断为固定长度（16 个字符）
///
/// # 参数
///
/// * `command` - 原始命令名称
/// * `max_len` - 最大长度
///
/// # 返回
///
/// 截断后的命令名称
fn truncate_command(command: &str, max_len: usize) -> String {
    if command.len() <= max_len {
        command.to_string()
    } else {
        command.chars().take(max_len).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{SelectCriteria, Signal};
    use std::process::{Child, Command, Stdio};

    /// 创建一个用于测试的子进程
    /// 使用 sleep 命令创建一个长时间运行的进程
    fn spawn_test_process() -> Child {
        Command::new("sleep")
            .arg("60")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("无法创建测试进程")
    }

    /// 获取无害信号 SIGCONT (18)
    /// SIGCONT 用于恢复暂停的进程，对正常运行的进程无影响
    fn harmless_signal() -> Signal {
        Signal::from_number(18).expect("SIGCONT 应该是有效信号")
    }

    /// 创建测试用的配置（使用无害信号）
    fn make_config(criteria: SelectCriteria) -> Config {
        Config::new(criteria, harmless_signal(), false, false, false)
    }

    /// 创建带选项的测试配置
    fn make_config_with_options(
        criteria: SelectCriteria,
        signal: Signal,
        verbose: bool,
        interactive: bool,
    ) -> Config {
        Config::new(criteria, signal, verbose, interactive, false)
    }

    // ========== Runner 创建测试 ==========

    #[test]
    fn test_runner_new() {
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let _runner = Runner::new(config);
    }

    #[test]
    fn test_runner_new_with_criteria() {
        let mut criteria = SelectCriteria::new();
        criteria.users.push("root".to_string());
        criteria.ttys.push("pts/0".to_string());
        let config = make_config(criteria);
        let runner = Runner::new(config);

        // 验证配置被正确保存
        assert_eq!(runner.config.criteria.users, vec!["root".to_string()]);
        assert_eq!(runner.config.criteria.ttys, vec!["pts/0".to_string()]);
    }

    #[test]
    fn test_runner_new_with_signal() {
        let criteria = SelectCriteria::new();
        let signal = Signal::from_number(18).unwrap(); // SIGCONT - 无害信号
        let config = make_config_with_options(criteria, signal, false, false);
        let runner = Runner::new(config);

        assert_eq!(runner.config.signal.number, 18);
        assert_eq!(runner.config.signal.name, "CONT");
    }

    // ========== run() 方法测试 ==========

    #[test]
    fn test_run_empty_criteria() {
        // 空条件应该返回错误退出码 1
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_no_matching_process() {
        // 无匹配进程时返回 0（与上游行为一致）
        let mut criteria = SelectCriteria::new();
        criteria.users.push("nonexistent_user_12345".to_string());
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_with_verbose() {
        let mut criteria = SelectCriteria::new();
        criteria.users.push("nonexistent_user_12345".to_string());
        let config = Config::new(criteria, harmless_signal(), true, false, false);
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_no_matching_command() {
        // 无匹配进程时返回适当退出码
        let mut criteria = SelectCriteria::new();
        criteria
            .commands
            .push("nonexistent_command_xyz_12345".to_string());
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_no_matching_tty() {
        // 终端不存在时的行为
        let mut criteria = SelectCriteria::new();
        criteria.ttys.push("nonexistent_tty_xyz".to_string());
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_with_multiple_criteria() {
        // 测试多个条件组合
        let mut criteria = SelectCriteria::new();
        criteria.users.push("nonexistent_user_12345".to_string());
        criteria.commands.push("nonexistent_cmd_12345".to_string());
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    // ========== send_signals() 方法测试 ==========

    #[test]
    fn test_send_signals_empty_list() {
        // 空列表应该返回 0
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let exit_code = runner.send_signals(&[]);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_send_signals_to_test_process() {
        // 成功发送信号应该返回 0
        // 使用专门创建的测试进程和无害信号
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config(criteria); // 使用 SIGCONT
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.send_signals(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0, "发送 SIGCONT 到测试进程应该成功");
    }

    #[test]
    fn test_send_signals_nonexistent_process() {
        // 发送失败应该返回 1
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            i32::MAX - 1,
            "test".to_string(),
            Some("pts/0".to_string()),
            "test_cmd".to_string(),
        )];

        let exit_code = runner.send_signals(&processes);
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_send_signals_multiple_test_processes() {
        // 多个进程都成功时返回 0
        let mut children: Vec<Child> = (0..3).map(|_| spawn_test_process()).collect();
        let pids: Vec<i32> = children.iter().map(|c| c.id() as i32).collect();

        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes: Vec<MatchedProcess> = pids
            .iter()
            .enumerate()
            .map(|(i, &pid)| {
                MatchedProcess::new(pid, "test".to_string(), None, format!("sleep_{}", i))
            })
            .collect();

        let exit_code = runner.send_signals(&processes);

        // 清理测试进程
        for child in &mut children {
            let _ = child.kill();
            let _ = child.wait();
        }

        assert_eq!(exit_code, 0, "发送 SIGCONT 到多个测试进程应该成功");
    }

    #[test]
    fn test_send_signals_multiple_nonexistent_processes() {
        // 多个进程都失败时返回 1
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes = vec![
            MatchedProcess::new(
                i32::MAX - 1,
                "test1".to_string(),
                Some("pts/0".to_string()),
                "cmd1".to_string(),
            ),
            MatchedProcess::new(
                i32::MAX - 2,
                "test2".to_string(),
                Some("pts/1".to_string()),
                "cmd2".to_string(),
            ),
            MatchedProcess::new(i32::MAX - 3, "test3".to_string(), None, "cmd3".to_string()),
        ];

        let exit_code = runner.send_signals(&processes);
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_send_signals_mixed_processes() {
        // 测试混合场景：部分成功部分失败
        // 只要有一个成功就返回 0
        let mut child = spawn_test_process();
        let real_pid = child.id() as i32;
        let fake_pid = i32::MAX - 1;

        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes = vec![
            MatchedProcess::new(real_pid, "test".to_string(), None, "sleep".to_string()),
            MatchedProcess::new(fake_pid, "fake".to_string(), None, "fake".to_string()),
        ];

        let exit_code = runner.send_signals(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0, "至少有一个成功时应该返回 0");
    }

    #[test]
    fn test_send_signals_with_verbose() {
        // 测试 verbose 模式下的信号发送
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, harmless_signal(), true, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            Some("pts/0".to_string()),
            "sleep".to_string(),
        )];

        let exit_code = runner.send_signals(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_send_signals_with_different_harmless_signals() {
        // 测试不同的无害信号
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        // 使用 SIGCONT (18) - 无害信号
        let signal = Signal::from_number(18).unwrap();
        let config = make_config_with_options(criteria, signal, false, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.send_signals(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_send_signals_process_without_tty() {
        // 测试没有终端的进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None, // 无终端
            "sleep".to_string(),
        )];

        let exit_code = runner.send_signals(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0);
    }

    // ========== 退出码测试 ==========

    #[test]
    fn test_exit_code_empty_criteria_returns_1() {
        // 空条件返回 1
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        assert_eq!(runner.run(), 1);
    }

    #[test]
    fn test_exit_code_no_match_returns_0() {
        // 无匹配进程返回 0（与上游一致）
        let mut criteria = SelectCriteria::new();
        criteria
            .users
            .push("nonexistent_user_xyz_99999".to_string());
        let config = make_config(criteria);
        let runner = Runner::new(config);

        assert_eq!(runner.run(), 0);
    }

    #[test]
    fn test_exit_code_send_failure_returns_1() {
        // 发送失败返回 1
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            i32::MAX - 1,
            "test".to_string(),
            None,
            "test".to_string(),
        )];

        assert_eq!(runner.send_signals(&processes), 1);
    }

    #[test]
    fn test_exit_code_send_success_returns_0() {
        // 发送成功返回 0
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.send_signals(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0);
    }

    // ========== 配置验证测试 ==========

    #[test]
    fn test_runner_config_verbose_flag() {
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, harmless_signal(), true, false);
        let runner = Runner::new(config);

        assert!(runner.config.verbose);
        assert!(!runner.config.interactive);
    }

    #[test]
    fn test_runner_config_interactive_flag() {
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, harmless_signal(), false, true);
        let runner = Runner::new(config);

        assert!(!runner.config.verbose);
        assert!(runner.config.interactive);
    }

    #[test]
    fn test_runner_config_both_flags() {
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, harmless_signal(), true, true);
        let runner = Runner::new(config);

        assert!(runner.config.verbose);
        assert!(runner.config.interactive);
    }

    // ========== 使用测试进程测试终止信号 ==========

    #[test]
    fn test_send_sigterm_to_test_process() {
        // 测试发送 SIGTERM 到专门创建的测试进程
        // 这是安全的，因为我们控制这个进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let signal = Signal::default(); // SIGTERM
        let config = make_config_with_options(criteria, signal, false, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.send_signals(&processes);

        // 等待进程终止
        let _ = child.wait();

        assert_eq!(exit_code, 0, "发送 SIGTERM 到测试进程应该成功");
    }

    #[test]
    fn test_send_sigkill_to_test_process() {
        // 测试发送 SIGKILL 到专门创建的测试进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let signal = Signal::from_number(9).expect("SIGKILL 应该有效");
        let config = make_config_with_options(criteria, signal, false, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.send_signals(&processes);

        // 等待进程终止
        let _ = child.wait();

        assert_eq!(exit_code, 0, "发送 SIGKILL 到测试进程应该成功");
    }
}
