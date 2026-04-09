//! 运行器模块
//!
//! 协调各模块执行 snice 主逻辑。
//!
//! # 概述
//!
//! `Runner` 是 snice 命令的核心组件，负责：
//! 1. 采集系统中的进程信息（复用 skill::collector::ProcessCollector）
//! 2. 根据选择条件匹配进程（复用 skill::matcher::ProcessMatcher）
//! 3. 调整匹配进程的优先级（使用 renice::Renicer）
//!
//! # 功能
//!
//! - 按用户、终端、命令或 PID 选择进程
//! - 调整匹配进程的 nice 值
//! - 支持详细输出和交互确认模式
//! - 返回标准退出码（成功返回 0，失败返回 1）
//!
//! # 示例
//!
//! ```no_run
//! use snice::config::Config;
//! use snice::runner::Runner;
//! use snice::types::SelectCriteria;
//!
//! // 创建配置
//! let mut criteria = SelectCriteria::new();
//! criteria.users.push("root".to_string());
//! let config = Config::new(criteria, 10, false, false, false);
//!
//! // 创建运行器并执行
//! let runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```

use std::io::{self, BufRead, Write};

use skill::collector::ProcessCollector;
use skill::matcher::ProcessMatcher;

use crate::config::Config;
use crate::renice::Renicer;
use crate::types::MatchedProcess;

/// Snice 运行器
///
/// 协调进程采集、匹配和优先级调整的主要组件。
///
/// # 设计说明
///
/// Runner 复用 skill 模块的 ProcessCollector 和 ProcessMatcher，
/// 仅在最终操作上有所不同：snice 调整优先级，skill 发送信号。
///
/// # 退出码
///
/// - 成功时返回 0
/// - 错误时返回 1
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 进程采集器（复用 skill 模块）
    collector: ProcessCollector,
    /// 进程匹配器（复用 skill 模块）
    matcher: ProcessMatcher,
}

// 截断命令名称
fn truncate_command(command: &str, max_len: usize) -> String {
    if command.len() <= max_len {
        command.to_string()
    } else {
        command.chars().take(max_len).collect()
    }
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
    /// ```
    /// use snice::config::Config;
    /// use snice::runner::Runner;
    ///
    /// let config = Config::default();
    /// let runner = Runner::new(config);
    /// ```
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
    /// 协调采集、匹配、调整优先级流程，返回退出码。
    ///
    /// # 流程
    ///
    /// 1. 检查是否有选择条件
    /// 2. 采集并匹配进程
    /// 3. 调整匹配进程的优先级
    ///
    /// # 返回值
    ///
    /// * `0` - 成功调整至少一个进程的优先级
    /// * `1` - 发生错误或无匹配进程
    pub fn run(&self) -> i32 {
        // 检查是否有选择条件
        if self.config.criteria.is_empty() {
            eprintln!("snice: no process selection criteria");
            return 1;
        }

        // 查找匹配的进程
        let matched = match self.collector.find_matching(&self.matcher) {
            Ok(processes) => processes,
            Err(e) => {
                eprintln!("{}", e);
                return 1;
            }
        };

        // 调整优先级
        self.renice_processes(&matched)
    }

    /// 调整匹配进程的优先级
    ///
    /// # 参数
    ///
    /// * `processes` - 匹配的进程列表
    ///
    /// # 返回值
    ///
    /// * `0` - 成功调整至少一个进程的优先级
    /// * `1` - 所有进程都调整失败
    fn renice_processes(&self, processes: &[MatchedProcess]) -> i32 {
        let mut success_count = 0;
        let mut error_count = 0;

        for process in processes {
            // 交互模式下询问确认
            if self.config.interactive && !self.confirm(process) {
                continue;
            }

            // 模拟模式下不实际修改，但在 verbose 模式下需要检查权限并输出格式化信息
            if self.config.no_action {
                if self.config.verbose {
                    let tty_str = process.tty.as_deref().unwrap_or("?");
                    // 检查是否有权限修改（通过尝试调整当前 priority）
                    match Renicer::renice(process.pid, self.config.nice_value) {
                        Ok(()) => {
                            let cmd = truncate_command(&process.command, 16);
                            eprintln!(
                                "{:<8} {:<8} {:>5} {:<18} Success",
                                tty_str, process.user, process.pid, cmd
                            );
                            success_count += 1;
                        }
                        Err(e) => {
                            let status = match e {
                                crate::error::SniceError::PermissionDenied { .. } => {
                                    "Operation not permitted"
                                }
                                crate::error::SniceError::NoSuchProcess { .. } => "No such process",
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
                    // 原生 snice 的 no-action 行为：输出 PID（除非在 verbose 模式下）
                    println!("{}", process.pid);
                    success_count += 1;
                }
                continue;
            }

            // 调整优先级
            match Renicer::renice(process.pid, self.config.nice_value) {
                Ok(()) => {
                    success_count += 1;

                    // 详细模式下输出信息
                    if self.config.verbose {
                        let tty_str = process.tty.as_deref().unwrap_or("?");
                        let cmd = truncate_command(&process.command, 16);
                        eprintln!(
                            "{:<8} {:<8} {:>5} {:<18} Success",
                            tty_str, process.user, process.pid, cmd
                        );
                    }
                }
                Err(e) => {
                    error_count += 1;
                    if self.config.verbose {
                        let tty_str = process.tty.as_deref().unwrap_or("?");
                        let cmd = truncate_command(&process.command, 16);
                        // 输出错误状态
                        let status = match e {
                            crate::error::SniceError::PermissionDenied { .. } => "Operation not permitted",
                            crate::error::SniceError::NoSuchProcess { .. } => "No such process",
                            _ => "Error",
                        };
                        eprintln!(
                            "{:<8} {:<8} {:>5} {:<18} {}",
                            tty_str, process.user, process.pid, cmd, status
                        );
                    }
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
    /// 在交互模式下询问用户是否调整指定进程的优先级。
    ///
    /// # 参数
    ///
    /// * `process` - 要确认的进程
    ///
    /// # 返回值
    ///
    /// * `true` - 用户确认调整
    /// * `false` - 用户拒绝调整
    fn confirm(&self, process: &MatchedProcess) -> bool {
        let tty_str = process.tty.as_deref().unwrap_or("?");
        print!(
            "Renice {}(pid {}) on {} to {} ? (y/n) ",
            process.command, process.pid, tty_str, self.config.nice_value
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{SelectCriteria, NICE_DEFAULT};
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

    /// 创建测试用的配置
    fn make_config(criteria: SelectCriteria) -> Config {
        Config::new(criteria, NICE_DEFAULT, false, false, false)
    }

    /// 创建带选项的测试配置
    fn make_config_with_options(
        criteria: SelectCriteria,
        nice_value: i32,
        verbose: bool,
        interactive: bool,
    ) -> Config {
        Config::new(criteria, nice_value, verbose, interactive, false)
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
    fn test_runner_new_with_nice_value() {
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, 10, false, false);
        let runner = Runner::new(config);

        assert_eq!(runner.config.nice_value, 10);
    }

    #[test]
    fn test_runner_new_with_negative_nice() {
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, -5, false, false);
        let runner = Runner::new(config);

        assert_eq!(runner.config.nice_value, -5);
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
        let config = make_config_with_options(criteria, NICE_DEFAULT, true, false);
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_no_matching_command() {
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

    // ========== renice_processes() 方法测试 ==========

    #[test]
    fn test_renice_processes_empty_list() {
        // 空列表应该返回 0
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let exit_code = runner.renice_processes(&[]);
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_renice_processes_to_test_process() {
        // 成功调整优先级应该返回 0
        // 使用专门创建的测试进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, 19, false, false); // 使用最大 nice 值
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.renice_processes(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0, "调整测试进程优先级应该成功");
    }

    #[test]
    fn test_renice_processes_nonexistent_process() {
        // 调整失败应该返回 1
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            i32::MAX - 1,
            "test".to_string(),
            Some("pts/0".to_string()),
            "test_cmd".to_string(),
        )];

        let exit_code = runner.renice_processes(&processes);
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_renice_processes_multiple_test_processes() {
        // 多个进程都成功时返回 0
        let mut children: Vec<Child> = (0..3).map(|_| spawn_test_process()).collect();
        let pids: Vec<i32> = children.iter().map(|c| c.id() as i32).collect();

        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, 19, false, false);
        let runner = Runner::new(config);

        let processes: Vec<MatchedProcess> = pids
            .iter()
            .enumerate()
            .map(|(i, &pid)| {
                MatchedProcess::new(pid, "test".to_string(), None, format!("sleep_{}", i))
            })
            .collect();

        let exit_code = runner.renice_processes(&processes);

        // 清理测试进程
        for child in &mut children {
            let _ = child.kill();
            let _ = child.wait();
        }

        assert_eq!(exit_code, 0, "调整多个测试进程优先级应该成功");
    }

    #[test]
    fn test_renice_processes_multiple_nonexistent_processes() {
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

        let exit_code = runner.renice_processes(&processes);
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_renice_processes_mixed_processes() {
        // 测试混合场景：部分成功部分失败
        // 只要有一个成功就返回 0
        let mut child = spawn_test_process();
        let real_pid = child.id() as i32;
        let fake_pid = i32::MAX - 1;

        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, 19, false, false);
        let runner = Runner::new(config);

        let processes = vec![
            MatchedProcess::new(real_pid, "test".to_string(), None, "sleep".to_string()),
            MatchedProcess::new(fake_pid, "fake".to_string(), None, "fake".to_string()),
        ];

        let exit_code = runner.renice_processes(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0, "至少有一个成功时应该返回 0");
    }

    #[test]
    fn test_renice_processes_with_verbose() {
        // 测试 verbose 模式下的优先级调整
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, 19, true, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            Some("pts/0".to_string()),
            "sleep".to_string(),
        )];

        let exit_code = runner.renice_processes(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_renice_processes_process_without_tty() {
        // 测试没有终端的进程
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, 19, false, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None, // 无终端
            "sleep".to_string(),
        )];

        let exit_code = runner.renice_processes(&processes);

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
    fn test_exit_code_renice_failure_returns_1() {
        // 调整失败返回 1
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            i32::MAX - 1,
            "test".to_string(),
            None,
            "test".to_string(),
        )];

        assert_eq!(runner.renice_processes(&processes), 1);
    }

    #[test]
    fn test_exit_code_renice_success_returns_0() {
        // 调整成功返回 0
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, 19, false, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.renice_processes(&processes);

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        assert_eq!(exit_code, 0);
    }

    // ========== 配置验证测试 ==========

    #[test]
    fn test_runner_config_verbose_flag() {
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, NICE_DEFAULT, true, false);
        let runner = Runner::new(config);

        assert!(runner.config.verbose);
        assert!(!runner.config.interactive);
    }

    #[test]
    fn test_runner_config_interactive_flag() {
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, NICE_DEFAULT, false, true);
        let runner = Runner::new(config);

        assert!(!runner.config.verbose);
        assert!(runner.config.interactive);
    }

    #[test]
    fn test_runner_config_both_flags() {
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, NICE_DEFAULT, true, true);
        let runner = Runner::new(config);

        assert!(runner.config.verbose);
        assert!(runner.config.interactive);
    }

    // ========== 验证优先级实际被调整 ==========

    #[test]
    fn test_renice_actually_changes_priority() {
        // 验证优先级确实被调整了
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        // 先获取原始优先级
        let original_nice = Renicer::get_priority(pid).unwrap_or(0);

        // 设置新的优先级
        let new_nice = 19;
        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, new_nice, false, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.renice_processes(&processes);
        assert_eq!(exit_code, 0);

        // 验证优先级已更改
        let current_nice = Renicer::get_priority(pid).unwrap();

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();

        // 如果原始优先级不是 19，则应该已更改
        if original_nice != new_nice {
            assert_eq!(current_nice, new_nice, "优先级应该被调整为 {}", new_nice);
        }
    }

    #[test]
    fn test_renice_with_max_nice_value() {
        // 测试设置最大 nice 值（19）
        // 这总是可以成功的，因为任何用户都可以增加自己进程的 nice 值
        let mut child = spawn_test_process();
        let pid = child.id() as i32;

        let criteria = SelectCriteria::new();
        let config = make_config_with_options(criteria, 19, false, false);
        let runner = Runner::new(config);

        let processes = vec![MatchedProcess::new(
            pid,
            "test".to_string(),
            None,
            "sleep".to_string(),
        )];

        let exit_code = runner.renice_processes(&processes);
        assert_eq!(exit_code, 0, "设置 nice=19 应该成功");

        let current = Renicer::get_priority(pid).unwrap();
        assert_eq!(current, 19, "优先级应该是 19");

        // 清理测试进程
        let _ = child.kill();
        let _ = child.wait();
    }
}
