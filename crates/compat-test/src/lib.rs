//! procps-ng 工具兼容性测试框架
//!
//! 本 crate 提供了一个全面的框架，用于测试重新实现的 procps-ng 工具
//! 与系统原生工具之间的兼容性。

use regex::Regex;
use std::process::{Command, Output};

// 重新导出
pub use regex;

// ============================================================================
// 命令执行工具
// ============================================================================

/// 通用命令运行器，用于测试
pub struct CommandRunner {
    /// 二进制文件名（例如："w"、"kill"、"ps"）
    pub binary_name: String,
    /// 要尝试的系统二进制文件路径
    pub system_paths: Vec<String>,
}

impl CommandRunner {
    /// 创建新的命令运行器
    pub fn new(binary_name: &str) -> Self {
        Self {
            binary_name: binary_name.to_string(),
            system_paths: vec![
                format!("/usr/bin/{}", binary_name),
                format!("/bin/{}", binary_name),
                binary_name.to_string(),
            ],
        }
    }

    /// 运行我们的实现
    pub fn run_our(&self, args: &[&str]) -> CommandResult {
        let bin_path = std::env::var(format!("CARGO_BIN_EXE_{}", self.binary_name))
            .unwrap_or_else(|_| {
                let mut path = std::env::current_exe()
                    .expect("无法获取当前可执行文件路径");
                path.pop();
                if path.ends_with("deps") {
                    path.pop();
                }
                path.push(&self.binary_name);
                path.to_string_lossy().to_string()
            });

        let output = Command::new(&bin_path)
            .args(args)
            .output()
            .expect("执行命令失败");

        CommandResult::from_output(output)
    }

    /// 运行系统实现
    pub fn run_system(&self, args: &[&str]) -> Option<CommandResult> {
        for path in &self.system_paths {
            if let Ok(output) = Command::new(path)
                .args(args)
                .env("LANG", "C")
                .env("LC_ALL", "C")
                .output()
            {
                return Some(CommandResult::from_output(output));
            }
        }
        None
    }

    /// 检查系统命令是否可用
    pub fn has_system_command(&self) -> bool {
        for path in &self.system_paths[..2] {
            // 只检查 /usr/bin 和 /bin
            if Command::new(path)
                .arg("--version")
                .env("LANG", "C")
                .env("LC_ALL", "C")
                .output()
                .is_ok()
            {
                return true;
            }
        }
        false
    }
}

/// 对比模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompareMode {
    /// 标准输出完全对比
    StdoutExact,
    /// 标准输出过滤对比
    StdoutFiltered,
    /// 标准错误完全对比
    StderrExact,
    /// 退出码对比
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

/// 命令执行结果
#[derive(Debug, Clone)]
pub struct CommandResult {
    /// 标准输出
    pub stdout: String,
    /// 标准错误输出
    pub stderr: String,
    /// 退出码
    pub exit_code: i32,
}

impl CommandResult {
    /// 从 Output 创建 CommandResult
    pub fn from_output(output: Output) -> Self {
        Self {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
        }
    }
}

/// 单个对比结果
#[derive(Debug, Clone)]
pub struct SingleCompareResult {
    /// 对比模式
    pub mode: CompareMode,
    /// 是否匹配
    pub matched: bool,
    /// 差异描述
    pub diff: Option<String>,
    /// 我们的值
    pub our_value: String,
    /// 系统的值
    pub system_value: String,
}

impl SingleCompareResult {
    /// 创建成功的对比结果
    pub fn success(mode: CompareMode, our_value: String, system_value: String) -> Self {
        Self { mode, matched: true, diff: None, our_value, system_value }
    }

    /// 创建失败的对比结果
    pub fn failure(mode: CompareMode, our_value: String, system_value: String, diff: String) -> Self {
        Self { mode, matched: false, diff: Some(diff), our_value, system_value }
    }

    /// 检查是否匹配
    pub fn is_matched(&self) -> bool {
        self.matched
    }
}

/// 组合对比结果
#[derive(Debug, Clone)]
pub struct CompareResult {
    /// 所有单个对比结果
    pub results: Vec<SingleCompareResult>,
    /// 是否全部匹配
    pub all_matched: bool,
}

impl CompareResult {
    /// 创建新的对比结果
    pub fn new() -> Self {
        Self { results: Vec::new(), all_matched: true }
    }

    /// 添加单个对比结果
    pub fn add(&mut self, result: SingleCompareResult) {
        if !result.matched {
            self.all_matched = false;
        }
        self.results.push(result);
    }

    /// 检查是否成功
    pub fn is_success(&self) -> bool {
        self.all_matched
    }

    /// 获取所有失败的结果
    pub fn failures(&self) -> Vec<&SingleCompareResult> {
        self.results.iter().filter(|r| !r.matched).collect()
    }

    /// 获取指定模式的结果
    pub fn get_result(&self, mode: CompareMode) -> Option<&SingleCompareResult> {
        self.results.iter().find(|r| r.mode == mode)
    }

    /// 生成错误消息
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

/// 过滤规则
#[derive(Debug, Clone)]
pub struct FilterRule {
    /// 规则名称
    pub name: String,
    /// 匹配模式（正则表达式）
    pub pattern: Regex,
    /// 替换文本
    pub replacement: String,
}

impl FilterRule {
    /// 创建新的过滤规则
    pub fn new(name: &str, pattern: &str, replacement: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            name: name.to_string(),
            pattern: Regex::new(pattern)?,
            replacement: replacement.to_string(),
        })
    }

    /// 应用过滤规则
    pub fn apply(&self, input: &str) -> String {
        self.pattern.replace_all(input, &self.replacement).to_string()
    }
}

/// 预定义过滤规则集
pub struct FilterRules;

impl FilterRules {
    /// 应用所有过滤规则
    pub fn apply_all(rules: &[FilterRule], input: &str) -> String {
        let mut result = input.to_string();
        for rule in rules {
            result = rule.apply(&result);
        }
        result
    }

    /// 常用时间相关过滤规则
    pub fn time_rules() -> Vec<FilterRule> {
        vec![
            FilterRule::new("time", r"\d{1,2}:\d{2}:\d{2}", "<TIME>")
                .expect("无效的时间模式"),
            FilterRule::new("date", r"\d{4}-\d{2}-\d{2}", "<DATE>")
                .expect("无效的日期模式"),
        ]
    }

    /// 常用负载平均值过滤规则
    pub fn load_average_rule() -> FilterRule {
        FilterRule::new(
            "load_average",
            r"load average:\s*[\d.]+,\s*[\d.]+,\s*[\d.]+",
            "load average: <LOAD>, <LOAD>, <LOAD>",
        )
        .expect("无效的负载平均值模式")
    }

    /// 常用运行时间过滤规则
    pub fn uptime_rule() -> FilterRule {
        FilterRule::new(
            "uptime",
            r"up\s+(?:\d+\s+days?,\s*)?\d+:\d+|up\s+\d+\s+min",
            "up <UPTIME>",
        )
        .expect("无效的运行时间模式")
    }

    /// 常用用户数量过滤规则
    pub fn user_count_rule() -> FilterRule {
        FilterRule::new("user_count", r"\d+\s+users?", "<N> users")
            .expect("无效的用户数量模式")
    }
}

/// 对比器（支持 Builder 模式）
pub struct Comparator {
    /// 过滤规则列表
    pub filter_rules: Vec<FilterRule>,
}

impl Comparator {
    /// 使用自定义过滤规则创建新的对比器
    pub fn new(filter_rules: Vec<FilterRule>) -> Self {
        Self { filter_rules }
    }

    /// 创建对比器构建器
    pub fn builder() -> ComparatorBuilder {
        ComparatorBuilder::new()
    }

    /// 创建不使用过滤规则的对比器（仅精确对比）
    pub fn exact() -> Self {
        Self { filter_rules: Vec::new() }
    }

    /// 对比标准输出（精确匹配）
    pub fn compare_stdout_exact(&self, our: &CommandResult, system: &CommandResult) -> SingleCompareResult {
        if our.stdout == system.stdout {
            SingleCompareResult::success(CompareMode::StdoutExact, our.stdout.clone(), system.stdout.clone())
        } else {
            let diff = format!("长度不同: {} vs {}", our.stdout.len(), system.stdout.len());
            SingleCompareResult::failure(CompareMode::StdoutExact, our.stdout.clone(), system.stdout.clone(), diff)
        }
    }

    /// 对比标准输出（应用过滤规则）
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

    /// 对比标准错误（精确匹配）
    pub fn compare_stderr_exact(&self, our: &CommandResult, system: &CommandResult) -> SingleCompareResult {
        if our.stderr == system.stderr {
            SingleCompareResult::success(CompareMode::StderrExact, our.stderr.clone(), system.stderr.clone())
        } else {
            let diff = format!("长度不同: {} vs {}", our.stderr.len(), system.stderr.len());
            SingleCompareResult::failure(CompareMode::StderrExact, our.stderr.clone(), system.stderr.clone(), diff)
        }
    }

    /// 对比退出码
    pub fn compare_exit_code(&self, our: &CommandResult, system: &CommandResult) -> SingleCompareResult {
        if our.exit_code == system.exit_code {
            SingleCompareResult::success(CompareMode::ExitCode, our.exit_code.to_string(), system.exit_code.to_string())
        } else {
            let diff = format!("退出码不同: {} vs {}", our.exit_code, system.exit_code);
            SingleCompareResult::failure(CompareMode::ExitCode, our.exit_code.to_string(), system.exit_code.to_string(), diff)
        }
    }

    /// 执行对比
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

/// 对比器构建器
pub struct ComparatorBuilder {
    filter_rules: Vec<FilterRule>,
}

impl ComparatorBuilder {
    /// 创建新的构建器
    pub fn new() -> Self {
        Self { filter_rules: Vec::new() }
    }

    /// 添加自定义过滤规则
    pub fn add_rule(mut self, rule: FilterRule) -> Self {
        self.filter_rules.push(rule);
        self
    }

    /// 添加多个过滤规则
    pub fn add_rules(mut self, rules: Vec<FilterRule>) -> Self {
        self.filter_rules.extend(rules);
        self
    }

    /// 添加常用时间相关规则
    pub fn with_time_rules(mut self) -> Self {
        self.filter_rules.extend(FilterRules::time_rules());
        self
    }

    /// 添加负载平均值规则
    pub fn with_load_average(mut self) -> Self {
        self.filter_rules.push(FilterRules::load_average_rule());
        self
    }

    /// 添加运行时间规则
    pub fn with_uptime(mut self) -> Self {
        self.filter_rules.push(FilterRules::uptime_rule());
        self
    }

    /// 添加用户数量规则
    pub fn with_user_count(mut self) -> Self {
        self.filter_rules.push(FilterRules::user_count_rule());
        self
    }

    /// 构建对比器
    pub fn build(self) -> Comparator {
        Comparator { filter_rules: self.filter_rules }
    }
}

impl Default for ComparatorBuilder {
    fn default() -> Self {
        Self::new()
    }
}
