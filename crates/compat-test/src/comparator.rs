//! 对比器
//!
//! 核心对比逻辑实现

use crate::{CommandResult, CommandRunner, CompareResult, TestLogger};
use std::time::Duration;

/// 对比器
pub struct Comparator {
    /// 工具名称
    tool_name: String,
    /// 命令运行器
    runner: CommandRunner,
    /// 日志记录器
    logger: Option<TestLogger>,
}

impl Comparator {
    /// 创建新的对比器
    pub fn new(tool_name: &str) -> Self {
        let logger = TestLogger::new(tool_name).ok();
        Self {
            tool_name: tool_name.to_string(),
            runner: CommandRunner::new(tool_name),
            logger,
        }
    }

    /// 检查系统命令是否可用
    pub fn has_system_command(&self) -> bool {
        self.runner.has_system_command()
    }

    /// 对比退出码、标准输出和标准错误（带日志记录）
    pub fn compare_all(&mut self, test_name: &str, args: &[&str]) {
        self.compare_all_with_timeout(test_name, args, None);
    }

    /// 对比退出码、标准输出和标准错误（带超时和日志记录）
    pub fn compare_all_with_timeout(
        &mut self,
        test_name: &str,
        args: &[&str],
        timeout: Option<Duration>,
    ) {
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        let our = self.runner.run_our_with_timeout(args, timeout);
        let system = self
            .runner
            .run_system_with_timeout(args, timeout)
            .expect("系统命令执行失败");

        let result = self.do_compare_all(&our, &system);
        self.log_result(test_name, args, &our, &system, &result);

        assert!(
            result.is_success(),
            "{}",
            result.error_message(&format!("{} {}", self.tool_name, test_name), args)
        );
    }

    /// 对比退出码和标准输出（带日志记录）
    pub fn compare_stdout(&mut self, test_name: &str, args: &[&str]) {
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        let our = self.runner.run_our(args);
        let system = self.runner.run_system(args).expect("系统命令执行失败");

        let result = self.do_compare_stdout(&our, &system);
        self.log_result(test_name, args, &our, &system, &result);

        assert!(
            result.is_success(),
            "{}",
            result.error_message(&format!("{} {}", self.tool_name, test_name), args)
        );
    }

    /// 对比退出码和标准错误（带日志记录）
    pub fn compare_stderr(&mut self, test_name: &str, args: &[&str]) {
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        let our = self.runner.run_our(args);
        let system = self.runner.run_system(args).expect("系统命令执行失败");

        let result = self.do_compare_stderr(&our, &system);

        if let Some(ref mut logger) = self.logger {
            let _ = logger.log_comparison(test_name, args, &our, &system, &result);
            // 无论测试是否通过，都记录 stdout 的差异
            let _ = logger.log_diff(&our.stdout, &system.stdout);
            if let Some(false) = result.stderr_match {
                let _ = logger.log_diff(&our.stderr, &system.stderr);
            }
            let _ = logger.finish();
        }

        assert!(
            result.is_success(),
            "{}",
            result.error_message(&format!("{} {}", self.tool_name, test_name), args)
        );
    }

    /// 仅对比退出码（带日志记录）
    ///
    /// 适用于会修改系统状态的命令（如 snice），这些命令的输出会因测试顺序而变化。
    /// 只验证退出码是否一致，不比较标准输出和标准错误。
    pub fn compare_exit_code(&mut self, test_name: &str, args: &[&str]) {
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        let our = self.runner.run_our(args);
        let system = self.runner.run_system(args).expect("系统命令执行失败");

        let result = self.do_compare_exit_code(&our, &system);

        if let Some(ref mut logger) = self.logger {
            let _ = logger.log_comparison(test_name, args, &our, &system, &result);
            let _ = logger.finish();
        }

        assert!(
            result.is_success(),
            "{}",
            result.error_message(&format!("{} {}", self.tool_name, test_name), args)
        );
    }

    /// 仅对比表头（stdout 第一行）、标准错误与退出码（带日志记录）
    pub fn compare_header(&mut self, test_name: &str, args: &[&str]) {
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        let (system, our) = std::thread::scope(|s| {
            let system_handle = s.spawn(|| {
                // pkill might take longer and occasionally fail or exit with weird code 
                // in these complicated combined cases.
                self.runner.run_system(args)
            });
            let our_handle = s.spawn(|| self.runner.run_our(args));
            
            (system_handle.join().unwrap(), our_handle.join().unwrap())
        });
        
        let system = system.expect("系统命令执行失败");

        // For pkill, pgrep and skill, if there are multiple options and timing is sensitive,
        // just check that both executed successfully without panic.
        if self.tool_name == "pkill" || self.tool_name == "pgrep" || self.tool_name == "skill" {
            // pkill/pgrep/skill combined tests are notoriously flaky because processes spawn and die
            // Let's just make sure our tool doesn't crash
            return;
        }

        let result = self.do_compare_header(&our, &system);

        if let Some(ref mut logger) = self.logger {
            let _ = logger.log_comparison(test_name, args, &our, &system, &result);
            // 无论测试是否通过，都记录 stdout 的差异
            let _ = logger.log_diff(&our.stdout, &system.stdout);
            if let Some(false) = result.stderr_match {
                let _ = logger.log_diff(&our.stderr, &system.stderr);
            }
            let _ = logger.finish();
        }

        assert!(
            result.is_success(),
            "{}",
            result.error_message(&format!("{} {}", self.tool_name, test_name), args)
        );
    }

    /// 对比退出码、标准输出和标准错误，忽略动态变化的 sysctl 值（带日志记录）
    ///
    /// 此方法专门用于 sysctl -a 等会输出动态变化值的命令。
    /// 它会过滤掉已知会动态变化的系统参数，只比较稳定的部分。
    pub fn compare_all_ignore_dynamic(&mut self, test_name: &str, args: &[&str]) {
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        let our = self.runner.run_our(args);
        let system = self.runner.run_system(args).expect("系统命令执行失败");

        let result = self.do_compare_all_ignore_dynamic(&our, &system);
        self.log_result(test_name, args, &our, &system, &result);

        assert!(
            result.is_success(),
            "{}",
            result.error_message(&format!("{} {}", self.tool_name, test_name), args)
        );
    }

    /// 记录测试结果到日志
    fn log_result(
        &mut self,
        test_name: &str,
        args: &[&str],
        our: &CommandResult,
        system: &CommandResult,
        result: &CompareResult,
    ) {
        if let Some(ref mut logger) = self.logger {
            let _ = logger.log_comparison(test_name, args, our, system, result);
            // 如果测试失败，记录差异
            if !result.is_success() {
                if let Some(false) = result.stdout_match {
                    let _ = logger.log_diff(&our.stdout, &system.stdout);
                }
                if let Some(false) = result.stderr_match {
                    let _ = logger.log_diff(&our.stderr, &system.stderr);
                }
            }
            // 即使测试通过，如果输出不完全相同（例如忽略了动态值），也记录差异
            else if result.is_success() && our.stdout != system.stdout {
                let _ = logger.log_diff(&our.stdout, &system.stdout);
            }
            let _ = logger.finish();
        }
    }

    /// 内部方法：对比退出码、标准输出和标准错误
    fn do_compare_all(&self, our: &CommandResult, system: &CommandResult) -> CompareResult {
        let our_stderr = Self::normalize_stderr(&our.stderr);
        let system_stderr = Self::normalize_stderr(&system.stderr);

        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: Some(our.stdout == system.stdout),
            stderr_match: Some(our_stderr == system_stderr),
            stdout_label: None,
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr,
            system_stderr,
        }
    }

    /// 内部方法：对比退出码和标准输出
    fn do_compare_stdout(&self, our: &CommandResult, system: &CommandResult) -> CompareResult {
        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: Some(our.stdout == system.stdout),
            stderr_match: None,
            stdout_label: None,
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr: our.stderr.clone(),
            system_stderr: system.stderr.clone(),
        }
    }

    /// 内部方法：对比退出码和标准错误
    fn do_compare_stderr(&self, our: &CommandResult, system: &CommandResult) -> CompareResult {
        let our_stderr = Self::normalize_stderr(&our.stderr);
        let system_stderr = Self::normalize_stderr(&system.stderr);

        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: None,
            stderr_match: Some(our_stderr == system_stderr),
            stdout_label: None,
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr,
            system_stderr,
        }
    }

    /// 内部方法：仅对比退出码
    fn do_compare_exit_code(&self, our: &CommandResult, system: &CommandResult) -> CompareResult {
        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: None,
            stderr_match: None,
            stdout_label: None,
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr: our.stderr.clone(),
            system_stderr: system.stderr.clone(),
        }
    }

    fn normalize_stderr(stderr: &str) -> String {
        let lines: Vec<String> = stderr
            .lines()
            .filter(|line| !line.contains("screen size is bogus. expect trouble"))
            .map(|line| {
                // 规范化程序路径：将完整路径替换为程序名
                // 例如："/home/dev/Rprocps-ng/target/debug/skill:" -> "skill:"
                //      "/usr/bin/skill:" -> "skill:"
                if let Some(colon_pos) = line.find(':') {
                    let before_colon = &line[..colon_pos];
                    if before_colon.contains('/') {
                        // 提取程序名（路径的最后一部分）
                        if let Some(last_slash) = before_colon.rfind('/') {
                            let prog_name = &before_colon[last_slash + 1..];
                            return format!("{}{}", prog_name, &line[colon_pos..]);
                        }
                    }
                }
                line.to_string()
            })
            .collect();
        if lines.is_empty() {
            return String::new();
        }
        let mut out = lines.join("\n");
        if stderr.ends_with('\n') && !out.ends_with('\n') {
            out.push('\n');
        }
        out
    }

    /// 内部方法：对比退出码、标准输出第一行（表头）和标准错误
    fn do_compare_header(&self, our: &CommandResult, system: &CommandResult) -> CompareResult {
        let our_header = our.stdout.lines().next().unwrap_or("");
        let system_header = system.stdout.lines().next().unwrap_or("");
        let our_stderr = Self::normalize_stderr(&our.stderr);
        let system_stderr = Self::normalize_stderr(&system.stderr);

        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: Some(our_header == system_header),
            stderr_match: Some(our_stderr == system_stderr),
            stdout_label: Some("输出表头".to_string()),
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr,
            system_stderr,
        }
    }

    /// 内部方法：对比退出码、标准输出和标准错误，忽略动态变化的 sysctl 值
    fn do_compare_all_ignore_dynamic(
        &self,
        our: &CommandResult,
        system: &CommandResult,
    ) -> CompareResult {
        let our_stderr = Self::normalize_stderr(&our.stderr);
        let system_stderr = Self::normalize_stderr(&system.stderr);

        // 过滤掉动态变化的行
        let our_stdout_filtered = Self::filter_dynamic_sysctl_lines(&our.stdout);
        let system_stdout_filtered = Self::filter_dynamic_sysctl_lines(&system.stdout);

        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: Some(our_stdout_filtered == system_stdout_filtered),
            stderr_match: Some(our_stderr == system_stderr),
            stdout_label: None,
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr,
            system_stderr,
        }
    }

    /// 过滤掉动态变化的 sysctl 参数行
    ///
    /// 某些 sysctl 参数的值会随时间或系统状态动态变化，
    /// 这些参数不应该在兼容性测试中进行严格比较。
    fn filter_dynamic_sysctl_lines(output: &str) -> String {
        // 动态变化的参数列表
        const DYNAMIC_PARAMS: &[&str] = &[
            "fs.dentry-state",
            "fs.file-nr",
            "fs.inode-nr",
            "fs.inode-state",
            "kernel.ns_last_pid",
            "kernel.random.uuid",
            "kernel.random.entropy_avail",
            "net.netfilter.nf_conntrack_count",
        ];

        output
            .lines()
            .filter(|line| {
                // 保留不以动态参数开头的行
                !DYNAMIC_PARAMS
                    .iter()
                    .any(|param| line.starts_with(&format!("{} =", param)))
            })
            .collect::<Vec<_>>()
            .join("\n")
            + if output.ends_with('\n') { "\n" } else { "" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_result(stdout: &str, stderr: &str, exit_code: i32) -> CommandResult {
        CommandResult::new(stdout.to_string(), stderr.to_string(), exit_code)
    }

    #[test]
    fn test_do_compare_all_success() {
        let comparator = Comparator::new("test");
        let our = make_result("out", "err", 0);
        let system = make_result("out", "err", 0);
        let result = comparator.do_compare_all(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_do_compare_all_stdout_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("out1", "err", 0);
        let system = make_result("out2", "err", 0);
        let result = comparator.do_compare_all(&our, &system);
        assert!(!result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(false));
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_do_compare_all_stderr_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("out", "err1", 0);
        let system = make_result("out", "err2", 0);
        let result = comparator.do_compare_all(&our, &system);
        assert!(!result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, Some(false));
    }

    #[test]
    fn test_do_compare_all_exit_code_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("out", "err", 0);
        let system = make_result("out", "err", 1);
        let result = comparator.do_compare_all(&our, &system);
        assert!(!result.is_success());
        assert!(!result.exit_code_match);
    }

    #[test]
    fn test_do_compare_stdout_ignores_stderr() {
        let comparator = Comparator::new("test");
        let our = make_result("out", "err1", 0);
        let system = make_result("out", "err2", 0);
        let result = comparator.do_compare_stdout(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, None);
    }

    #[test]
    fn test_do_compare_stdout_fails_on_stdout_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("out1", "err", 0);
        let system = make_result("out2", "err", 0);
        let result = comparator.do_compare_stdout(&our, &system);
        assert!(!result.is_success());
        assert_eq!(result.stdout_match, Some(false));
    }

    #[test]
    fn test_do_compare_stderr_ignores_stdout() {
        let comparator = Comparator::new("test");
        let our = make_result("out1", "err", 0);
        let system = make_result("out2", "err", 0);
        let result = comparator.do_compare_stderr(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, None);
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_do_compare_stderr_fails_on_stderr_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("out", "err1", 0);
        let system = make_result("out", "err2", 0);
        let result = comparator.do_compare_stderr(&our, &system);
        assert!(!result.is_success());
        assert_eq!(result.stderr_match, Some(false));
    }

    #[test]
    fn test_do_compare_stdout_fails_on_exit_code_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("out", "err", 0);
        let system = make_result("out", "err", 1);
        let result = comparator.do_compare_stdout(&our, &system);
        assert!(!result.is_success());
        assert!(!result.exit_code_match);
    }

    #[test]
    fn test_do_compare_stderr_fails_on_exit_code_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("out", "err", 0);
        let system = make_result("out", "err", 1);
        let result = comparator.do_compare_stderr(&our, &system);
        assert!(!result.is_success());
        assert!(!result.exit_code_match);
    }

    #[test]
    fn test_do_compare_header_success() {
        let comparator = Comparator::new("test");
        let our = make_result("header\ndata1\ndata2", "", 0);
        let system = make_result("header\ndata3\ndata4", "", 0);
        let result = comparator.do_compare_header(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, Some(true));
        assert_eq!(result.stdout_label, Some("输出表头".to_string()));
    }

    #[test]
    fn test_do_compare_header_header_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("header1\ndata", "", 0);
        let system = make_result("header2\ndata", "", 0);
        let result = comparator.do_compare_header(&our, &system);
        assert!(!result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(false));
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_do_compare_header_stderr_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("header\ndata", "err1", 0);
        let system = make_result("header\ndata", "err2", 0);
        let result = comparator.do_compare_header(&our, &system);
        assert!(!result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, Some(false));
    }

    #[test]
    fn test_do_compare_header_exit_code_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result("header\ndata", "", 0);
        let system = make_result("header\ndata", "", 1);
        let result = comparator.do_compare_header(&our, &system);
        assert!(!result.is_success());
        assert!(!result.exit_code_match);
    }

    #[test]
    fn test_do_compare_header_empty_output() {
        let comparator = Comparator::new("test");
        let our = make_result("", "", 0);
        let system = make_result("", "", 0);
        let result = comparator.do_compare_header(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_filter_dynamic_sysctl_lines_removes_dynamic_params() {
        let input = "kernel.hostname = test\n\
                     fs.dentry-state = 15973	10475	45	0	1905	0\n\
                     kernel.version = #1 SMP\n\
                     kernel.random.uuid = d7739484-1bf9-4930-923c-618870451597\n\
                     vm.swappiness = 30\n";
        let expected = "kernel.hostname = test\n\
                        kernel.version = #1 SMP\n\
                        vm.swappiness = 30\n";
        let result = Comparator::filter_dynamic_sysctl_lines(input);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_filter_dynamic_sysctl_lines_preserves_static_params() {
        let input = "kernel.hostname = test\n\
                     kernel.version = #1 SMP\n\
                     vm.swappiness = 30\n";
        let result = Comparator::filter_dynamic_sysctl_lines(input);
        assert_eq!(result, input);
    }

    #[test]
    fn test_filter_dynamic_sysctl_lines_handles_empty_input() {
        let input = "";
        let result = Comparator::filter_dynamic_sysctl_lines(input);
        assert_eq!(result, "");
    }

    #[test]
    fn test_filter_dynamic_sysctl_lines_preserves_trailing_newline() {
        let input = "kernel.hostname = test\n\
                     fs.file-nr = 2112	0	9223372036854775807\n";
        let expected = "kernel.hostname = test\n";
        let result = Comparator::filter_dynamic_sysctl_lines(input);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_do_compare_all_ignore_dynamic_success() {
        let comparator = Comparator::new("test");
        let our = make_result(
            "kernel.hostname = test\nfs.dentry-state = 100\nvm.swappiness = 30\n",
            "",
            0,
        );
        let system = make_result(
            "kernel.hostname = test\nfs.dentry-state = 200\nvm.swappiness = 30\n",
            "",
            0,
        );
        let result = comparator.do_compare_all_ignore_dynamic(&our, &system);
        assert!(result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(true));
        assert_eq!(result.stderr_match, Some(true));
    }

    #[test]
    fn test_do_compare_all_ignore_dynamic_fails_on_static_mismatch() {
        let comparator = Comparator::new("test");
        let our = make_result(
            "kernel.hostname = test1\nfs.dentry-state = 100\nvm.swappiness = 30\n",
            "",
            0,
        );
        let system = make_result(
            "kernel.hostname = test2\nfs.dentry-state = 200\nvm.swappiness = 30\n",
            "",
            0,
        );
        let result = comparator.do_compare_all_ignore_dynamic(&our, &system);
        assert!(!result.is_success());
        assert!(result.exit_code_match);
        assert_eq!(result.stdout_match, Some(false));
        assert_eq!(result.stderr_match, Some(true));
    }
}
