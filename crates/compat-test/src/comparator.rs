//! 对比器
//!
//! 核心对比逻辑实现

use crate::{CommandResult, CommandRunner, CompareResult, TestLogger};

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
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        let our = self.runner.run_our(args);
        let system = self.runner.run_system(args).expect("系统命令执行失败");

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

        let our = self.runner.run_our(args);
        let system = self.runner.run_system(args).expect("系统命令执行失败");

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
            if !result.is_success() {
                if let Some(false) = result.stdout_match {
                    let _ = logger.log_diff(&our.stdout, &system.stdout);
                }
                if let Some(false) = result.stderr_match {
                    let _ = logger.log_diff(&our.stderr, &system.stderr);
                }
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
}
