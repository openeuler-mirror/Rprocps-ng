//! 测试执行引擎
//!
//! 负责执行原生和 Rust 实现的命令，并捕获输出

use crate::framework::{
    ComparisonResult, OutputValidator, TestConfig, TestResult, TestSuiteResult,
};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// 测试用例
#[derive(Debug, Clone)]
pub struct TestCase {
    pub id: String,
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
}

impl TestCase {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            id: format!("test_{}", name.replace(' ', "_")),
            name,
            command: String::new(),
            args: Vec::new(),
        }
    }

    pub fn command(mut self, cmd: impl Into<String>) -> Self {
        let cmd = cmd.into();
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if let Some(first) = parts.first() {
            self.command = first.to_string();
            self.args = parts[1..].iter().map(|s| s.to_string()).collect();
        }
        self
    }

    pub fn args(mut self, args: Vec<String>) -> Self {
        self.args = args;
        self
    }
}

/// 测试套件
#[derive(Debug, Clone)]
pub struct TestSuite {
    pub name: String,
    pub tests: Vec<TestCase>,
}

impl TestSuite {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tests: Vec::new(),
        }
    }

    pub fn add_test(mut self, test: TestCase) -> Self {
        self.tests.push(test);
        self
    }

    pub fn add_tests(mut self, tests: Vec<TestCase>) -> Self {
        self.tests.extend(tests);
        self
    }
}

/// 命令输出
#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub duration: Duration,
}

/// 测试执行器
pub struct TestExecutor {
    config: TestConfig,
}

impl TestExecutor {
    pub fn new(config: TestConfig) -> Self {
        Self { config }
    }

    pub fn with_default_config() -> Self {
        Self::new(TestConfig::default())
    }

    /// 执行单个测试用例
    pub fn run_test(&self, test: &TestCase) -> Result<TestResult, String> {
        let start = Instant::now();

        // 执行原生命令
        let native_output = self.execute_native(&test.command, &test.args)?;

        // 执行 Rust 实现
        let rust_output = self.execute_rust(&test.command, &test.args)?;

        let duration_ms = start.elapsed().as_millis() as u64;

        // 对比输出
        let comparison = self.compare_outputs(&native_output, &rust_output, test);

        let passed = matches!(
            comparison,
            ComparisonResult::Identical | ComparisonResult::AcceptableDiff { .. }
        );

        Ok(TestResult {
            test_id: test.id.clone(),
            test_name: test.name.clone(),
            passed,
            duration_ms,
            native_output: native_output.stdout.clone(),
            rust_output: rust_output.stdout.clone(),
            comparison,
            error: None,
        })
    }

    /// 执行测试套件
    pub fn run_suite(&self, suite: &TestSuite) -> Result<TestSuiteResult, String> {
        let start = Instant::now();
        let mut results = Vec::new();

        for test in &suite.tests {
            match self.run_test(test) {
                Ok(result) => {
                    let should_stop = self.config.fail_fast && result.failed();
                    results.push(result);
                    if should_stop {
                        break;
                    }
                }
                Err(e) => {
                    results.push(TestResult {
                        test_id: test.id.clone(),
                        test_name: test.name.clone(),
                        passed: false,
                        duration_ms: 0,
                        native_output: String::new(),
                        rust_output: String::new(),
                        comparison: ComparisonResult::Error(e.clone()),
                        error: Some(e),
                    });
                    if self.config.fail_fast {
                        break;
                    }
                }
            }
        }

        let total_duration_ms = start.elapsed().as_millis() as u64;

        Ok(TestSuiteResult {
            suite_name: suite.name.clone(),
            results,
            total_duration_ms,
        })
    }

    /// 执行原生命令
    fn execute_native(&self, cmd: &str, args: &[String]) -> Result<CommandOutput, String> {
        let binary_path = self.config.native_binary.join(cmd);
        self.execute_command(&binary_path, args)
    }

    /// 执行 Rust 实现
    fn execute_rust(&self, cmd: &str, args: &[String]) -> Result<CommandOutput, String> {
        let binary_path = self.config.rust_binary.join(cmd);
        self.execute_command(&binary_path, args)
    }

    /// 执行命令
    fn execute_command(&self, binary: &PathBuf, args: &[String]) -> Result<CommandOutput, String> {
        let start = Instant::now();

        let output = Command::new(binary)
            .args(args)
            .stdout(if self.config.capture_stdout {
                Stdio::piped()
            } else {
                Stdio::inherit()
            })
            .stderr(if self.config.capture_stderr {
                Stdio::piped()
            } else {
                Stdio::inherit()
            })
            .output()
            .map_err(|e| format!("Failed to execute {binary:?}: {e}"))?;

        let duration = start.elapsed();

        Ok(CommandOutput {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
            duration,
        })
    }

    /// 对比输出
    fn compare_outputs(
        &self,
        native: &CommandOutput,
        rust: &CommandOutput,
        _test: &TestCase,
    ) -> ComparisonResult {
        // 使用简单的字节级对比
        if native.stdout == rust.stdout
            && native.stderr == rust.stderr
            && native.exit_code == rust.exit_code
        {
            ComparisonResult::Identical
        } else {
            let mut differences = Vec::new();

            if native.stdout != rust.stdout {
                differences.push("stdout differs".to_string());
            }
            if native.stderr != rust.stderr {
                differences.push("stderr differs".to_string());
            }
            if native.exit_code != rust.exit_code {
                differences.push(format!(
                    "exit code differs: native={}, rust={}",
                    native.exit_code, rust.exit_code
                ));
            }

            ComparisonResult::Different { differences }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_case_creation() {
        let test = TestCase::new("test_free").command("free -h");

        assert_eq!(test.command, "free");
        assert_eq!(test.args, vec!["-h"]);
    }

    #[test]
    fn test_suite_creation() {
        let suite = TestSuite::new("free_tests")
            .add_test(TestCase::new("test1").command("free"))
            .add_test(TestCase::new("test2").command("free -h"));

        assert_eq!(suite.tests.len(), 2);
    }
}
