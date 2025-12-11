//! Compatibility Testing Framework for procps-ng Tools

use regex::Regex;
use std::process::Output;

// Re-exports
pub use regex;

/// Comparison modes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompareMode {
    StdoutExact,
    StdoutFiltered,
    StderrExact,
    ExitCode,
}

impl std::fmt::Display for CompareMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompareMode::StdoutExact => write!(f, "标准输出完全对比"),
            CompareMode::StdoutFiltered => write!(f, "标准输出过滤对比"),
            CompareMode::StderrExact => write!(f, "标准错误完全对比"),
            CompareMode::ExitCode => write!(f, "退出码对比"),
        }
    }
}

/// Command execution result
#[derive(Debug, Clone)]
pub struct CommandResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

impl CommandResult {
    pub fn from_output(output: Output) -> Self {
        Self {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
        }
    }
}

/// Single comparison result
#[derive(Debug, Clone)]
pub struct SingleCompareResult {
    pub mode: CompareMode,
    pub matched: bool,
    pub diff: Option<String>,
    pub our_value: String,
    pub system_value: String,
}

impl SingleCompareResult {
    pub fn success(mode: CompareMode, our_value: String, system_value: String) -> Self {
        Self { mode, matched: true, diff: None, our_value, system_value }
    }

    pub fn failure(mode: CompareMode, our_value: String, system_value: String, diff: String) -> Self {
        Self { mode, matched: false, diff: Some(diff), our_value, system_value }
    }

    pub fn is_matched(&self) -> bool {
        self.matched
    }
}

/// Combined comparison result
#[derive(Debug, Clone)]
pub struct CompareResult {
    pub results: Vec<SingleCompareResult>,
    pub all_matched: bool,
}

impl CompareResult {
    pub fn new() -> Self {
        Self { results: Vec::new(), all_matched: true }
    }

    pub fn add(&mut self, result: SingleCompareResult) {
        if !result.matched {
            self.all_matched = false;
        }
        self.results.push(result);
    }

    pub fn is_success(&self) -> bool {
        self.all_matched
    }

    pub fn failures(&self) -> Vec<&SingleCompareResult> {
        self.results.iter().filter(|r| !r.matched).collect()
    }

    pub fn get_result(&self, mode: CompareMode) -> Option<&SingleCompareResult> {
        self.results.iter().find(|r| r.mode == mode)
    }

    pub fn error_message(&self, test_name: &str, args: &[&str]) -> String {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: {}\n", args.join(" ")));
        msg.push('\n');
        for result in &self.results {
            if !result.matched {
                msg.push_str(&format!("【{}失败】\n", result.mode));
                if let Some(ref diff) = result.diff {
                    msg.push_str(&format!("  差异: {}\n", diff));
                }
                msg.push_str(&format!("  重构版本: {:?}\n", result.our_value));
                msg.push_str(&format!("  原生版本: {:?}\n", result.system_value));
                msg.push('\n');
            }
        }
        msg
    }
}

impl Default for CompareResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Filter rule
#[derive(Debug, Clone)]
pub struct FilterRule {
    pub name: String,
    pub pattern: Regex,
    pub replacement: String,
}

impl FilterRule {
    pub fn new(name: &str, pattern: &str, replacement: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            name: name.to_string(),
            pattern: Regex::new(pattern)?,
            replacement: replacement.to_string(),
        })
    }

    pub fn apply(&self, input: &str) -> String {
        self.pattern.replace_all(input, &self.replacement).to_string()
    }
}

/// Predefined filter rules
pub struct FilterRules;

impl FilterRules {
    pub fn apply_all(rules: &[FilterRule], input: &str) -> String {
        let mut result = input.to_string();
        for rule in rules {
            result = rule.apply(&result);
        }
        result
    }
}

/// Comparator
pub struct Comparator {
    pub filter_rules: Vec<FilterRule>,
}

impl Comparator {
    pub fn new(filter_rules: Vec<FilterRule>) -> Self {
        Self { filter_rules }
    }

    pub fn compare_stdout_exact(&self, our: &CommandResult, system: &CommandResult) -> SingleCompareResult {
        if our.stdout == system.stdout {
            SingleCompareResult::success(CompareMode::StdoutExact, our.stdout.clone(), system.stdout.clone())
        } else {
            let diff = format!("长度不同: {} vs {}", our.stdout.len(), system.stdout.len());
            SingleCompareResult::failure(CompareMode::StdoutExact, our.stdout.clone(), system.stdout.clone(), diff)
        }
    }

    pub fn compare_stdout_filtered(&self, our: &CommandResult, system: &CommandResult) -> SingleCompareResult {
        let our_filtered = FilterRules::apply_all(&self.filter_rules, &our.stdout);
        let system_filtered = FilterRules::apply_all(&self.filter_rules, &system.stdout);
        if our_filtered == system_filtered {
            SingleCompareResult::success(CompareMode::StdoutFiltered, our_filtered, system_filtered)
        } else {
            let diff = format!("长度不同: {} vs {}", our_filtered.len(), system_filtered.len());
            SingleCompareResult::failure(CompareMode::StdoutFiltered, our_filtered, system_filtered, diff)
        }
    }

    pub fn compare_stderr_exact(&self, our: &CommandResult, system: &CommandResult) -> SingleCompareResult {
        if our.stderr == system.stderr {
            SingleCompareResult::success(CompareMode::StderrExact, our.stderr.clone(), system.stderr.clone())
        } else {
            let diff = format!("长度不同: {} vs {}", our.stderr.len(), system.stderr.len());
            SingleCompareResult::failure(CompareMode::StderrExact, our.stderr.clone(), system.stderr.clone(), diff)
        }
    }

    pub fn compare_exit_code(&self, our: &CommandResult, system: &CommandResult) -> SingleCompareResult {
        if our.exit_code == system.exit_code {
            SingleCompareResult::success(CompareMode::ExitCode, our.exit_code.to_string(), system.exit_code.to_string())
        } else {
            let diff = format!("退出码不同: {} vs {}", our.exit_code, system.exit_code);
            SingleCompareResult::failure(CompareMode::ExitCode, our.exit_code.to_string(), system.exit_code.to_string(), diff)
        }
    }

    pub fn compare(&self, our: &CommandResult, system: &CommandResult, modes: &[CompareMode]) -> CompareResult {
        let mut result = CompareResult::new();
        for mode in modes {
            let single = match mode {
                CompareMode::StdoutExact => self.compare_stdout_exact(our, system),
                CompareMode::StdoutFiltered => self.compare_stdout_filtered(our, system),
                CompareMode::StderrExact => self.compare_stderr_exact(our, system),
                CompareMode::ExitCode => self.compare_exit_code(our, system),
            };
            result.add(single);
        }
        result
    }
}
