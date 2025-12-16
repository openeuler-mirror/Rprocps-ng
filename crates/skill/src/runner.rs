//! 程序运行器
//!
//! 定义 skill 命令的主运行逻辑。
//!
//! # 需求
//!
//! - 需求 5.1: 成功发送信号时返回退出码 0
//! - 需求 5.2: 发生错误时返回与上游一致的非零退出码

use std::io::{self, BufRead, Write};

use crate::collector::ProcessCollector;
use crate::config::Config;
use crate::matcher::ProcessMatcher;
use crate::signal::SignalSender;
use crate::types::MatchedProcess;

/// Skill 运行器
///
/// 协调进程采集、匹配和信号发送的主要组件。
///
/// # 需求
///
/// - 需求 5.1: 成功发送信号时返回退出码 0
/// - 需求 5.2: 发生错误时返回与上游一致的非零退出码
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
    ///
    /// # 需求
    ///
    /// - 需求 5.1: 成功发送信号时返回退出码 0
    /// - 需求 5.2: 发生错误时返回与上游一致的非零退出码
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
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 向指定用户的所有进程发送信号
    /// - 需求 5.1: 成功发送信号时返回退出码 0
    fn send_signals(&self, processes: &[MatchedProcess]) -> i32 {
        let sender = SignalSender::new();
        let mut success_count = 0;
        let mut error_count = 0;

        for process in processes {
            // 交互模式下询问确认
            if self.config.interactive && !self.confirm(process) {
                continue;
            }

            // 详细模式下输出信息
            if self.config.verbose {
                let tty_str = process.tty.as_deref().unwrap_or("?");
                eprintln!(
                    "skill: sending signal {} to {} (pid {}) on {}",
                    self.config.signal.name, process.command, process.pid, tty_str
                );
            }

            // 发送信号
            match sender.send(process.pid, self.config.signal) {
                Ok(()) => {
                    success_count += 1;
                }
                Err(e) => {
                    // 输出错误信息
                    eprintln!("{}", e);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{SelectCriteria, Signal};

    /// 创建测试用的配置
    fn make_config(criteria: SelectCriteria) -> Config {
        Config::new(criteria, Signal::default(), false, false)
    }

    #[test]
    fn test_runner_new() {
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let _runner = Runner::new(config);
    }

    #[test]
    fn test_run_empty_criteria() {
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        // 空条件应该返回错误
        let exit_code = runner.run();
        assert_eq!(exit_code, 1);
    }

    #[test]
    fn test_run_no_matching_process() {
        let mut criteria = SelectCriteria::new();
        // 使用一个不太可能存在的用户名
        criteria.users.push("nonexistent_user_12345".to_string());
        let config = make_config(criteria);
        let runner = Runner::new(config);

        // 无匹配进程应该返回 0（与上游行为一致）
        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_run_with_verbose() {
        let mut criteria = SelectCriteria::new();
        criteria.users.push("nonexistent_user_12345".to_string());
        let config = Config::new(criteria, Signal::default(), true, false);
        let runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_send_signals_empty_list() {
        let criteria = SelectCriteria::new();
        let config = make_config(criteria);
        let runner = Runner::new(config);

        let exit_code = runner.send_signals(&[]);
        // 空列表应该返回 0
        assert_eq!(exit_code, 0);
    }

    #[test]
    fn test_send_signals_nonexistent_process() {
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
        // 发送失败应该返回 1
        assert_eq!(exit_code, 1);
    }
}
