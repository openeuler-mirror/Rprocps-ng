//! 对比器
//!
//! 核心对比逻辑实现

use crate::{
    CommandResult, CompareMode, CompareResult, FilterRule, FilterRules, SingleCompareResult,
};

/// 对比器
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
        Self {
            filter_rules: Vec::new(),
        }
    }

    /// 设置过滤规则
    pub fn with_filter_rules(mut self, rules: Vec<FilterRule>) -> Self {
        self.filter_rules = rules;
        self
    }

    /// 对比标准输出（精确匹配）
    pub fn compare_stdout_exact(
        &self,
        our: &CommandResult,
        system: &CommandResult,
    ) -> SingleCompareResult {
        if our.stdout == system.stdout {
            SingleCompareResult::success(
                CompareMode::StdoutExact,
                our.stdout.clone(),
                system.stdout.clone(),
            )
        } else {
            let diff = self.generate_diff(&our.stdout, &system.stdout);
            SingleCompareResult::failure(
                CompareMode::StdoutExact,
                our.stdout.clone(),
                system.stdout.clone(),
                diff,
            )
        }
    }

    /// 对比标准输出（应用过滤规则）
    pub fn compare_stdout_filtered(
        &self,
        our: &CommandResult,
        system: &CommandResult,
    ) -> SingleCompareResult {
        let our_filtered = self.apply_filters(&our.stdout);
        let system_filtered = self.apply_filters(&system.stdout);
        if our_filtered == system_filtered {
            SingleCompareResult::success(CompareMode::StdoutFiltered, our_filtered, system_filtered)
        } else {
            let diff = self.generate_diff(&our_filtered, &system_filtered);
            SingleCompareResult::failure(
                CompareMode::StdoutFiltered,
                our_filtered,
                system_filtered,
                diff,
            )
        }
    }

    /// 对比标准错误（精确匹配）
    pub fn compare_stderr_exact(
        &self,
        our: &CommandResult,
        system: &CommandResult,
    ) -> SingleCompareResult {
        if our.stderr == system.stderr {
            SingleCompareResult::success(
                CompareMode::StderrExact,
                our.stderr.clone(),
                system.stderr.clone(),
            )
        } else {
            let diff = self.generate_diff(&our.stderr, &system.stderr);
            SingleCompareResult::failure(
                CompareMode::StderrExact,
                our.stderr.clone(),
                system.stderr.clone(),
                diff,
            )
        }
    }

    /// 对比标准错误（应用过滤规则）
    pub fn compare_stderr_filtered(
        &self,
        our: &CommandResult,
        system: &CommandResult,
    ) -> SingleCompareResult {
        let our_filtered = self.apply_filters(&our.stderr);
        let system_filtered = self.apply_filters(&system.stderr);
        if our_filtered == system_filtered {
            SingleCompareResult::success(CompareMode::StderrFiltered, our_filtered, system_filtered)
        } else {
            let diff = self.generate_diff(&our_filtered, &system_filtered);
            SingleCompareResult::failure(
                CompareMode::StderrFiltered,
                our_filtered,
                system_filtered,
                diff,
            )
        }
    }

    /// 对比退出码
    pub fn compare_exit_code(
        &self,
        our: &CommandResult,
        system: &CommandResult,
    ) -> SingleCompareResult {
        if our.exit_code == system.exit_code {
            SingleCompareResult::success(
                CompareMode::ExitCode,
                our.exit_code.to_string(),
                system.exit_code.to_string(),
            )
        } else {
            let diff = format!("退出码不同: {} vs {}", our.exit_code, system.exit_code);
            SingleCompareResult::failure(
                CompareMode::ExitCode,
                our.exit_code.to_string(),
                system.exit_code.to_string(),
                diff,
            )
        }
    }

    /// 执行对比
    pub fn compare(
        &self,
        our: &CommandResult,
        system: &CommandResult,
        modes: &[CompareMode],
    ) -> CompareResult {
        let mut result = CompareResult::new();
        for mode in modes {
            let single = match mode {
                CompareMode::StdoutExact => self.compare_stdout_exact(our, system),
                CompareMode::StdoutFiltered => self.compare_stdout_filtered(our, system),
                CompareMode::StderrExact => self.compare_stderr_exact(our, system),
                CompareMode::StderrFiltered => self.compare_stderr_filtered(our, system),
                CompareMode::ExitCode => self.compare_exit_code(our, system),
                CompareMode::Interactive => {
                    // 交互模式由 InteractiveRunner 处理
                    continue;
                }
            };
            result.add(single);
        }
        result
    }

    /// 应用过滤规则
    fn apply_filters(&self, input: &str) -> String {
        FilterRules::apply_all(&self.filter_rules, input)
    }

    /// 生成差异描述
    fn generate_diff(&self, our: &str, system: &str) -> String {
        let our_lines: Vec<&str> = our.lines().collect();
        let system_lines: Vec<&str> = system.lines().collect();

        let mut diff = String::new();
        diff.push_str(&format!(
            "行数: {} vs {}\n",
            our_lines.len(),
            system_lines.len()
        ));

        // 找出第一个不同的行
        for (i, (our_line, system_line)) in our_lines.iter().zip(system_lines.iter()).enumerate() {
            if our_line != system_line {
                diff.push_str(&format!("第 {} 行不同:\n", i + 1));
                diff.push_str(&format!("  重构: {:?}\n", our_line));
                diff.push_str(&format!("  原生: {:?}\n", system_line));
                break;
            }
        }

        diff
    }
}

/// 对比器构建器
pub struct ComparatorBuilder {
    filter_rules: Vec<FilterRule>,
}

impl ComparatorBuilder {
    /// 创建新的构建器
    pub fn new() -> Self {
        Self {
            filter_rules: Vec::new(),
        }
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
        Comparator {
            filter_rules: self.filter_rules,
        }
    }
}

impl Default for ComparatorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_result(stdout: &str, stderr: &str, exit_code: i32) -> CommandResult {
        CommandResult::new(stdout.to_string(), stderr.to_string(), exit_code)
    }

    #[test]
    fn test_compare_stdout_exact_match() {
        let comparator = Comparator::exact();
        let our = make_result("hello", "", 0);
        let system = make_result("hello", "", 0);
        let result = comparator.compare_stdout_exact(&our, &system);
        assert!(result.is_matched());
    }

    #[test]
    fn test_compare_stdout_exact_mismatch() {
        let comparator = Comparator::exact();
        let our = make_result("hello", "", 0);
        let system = make_result("world", "", 0);
        let result = comparator.compare_stdout_exact(&our, &system);
        assert!(!result.is_matched());
    }

    #[test]
    fn test_compare_stdout_filtered() {
        let comparator = Comparator::builder()
            .add_rule(FilterRule::new("num", r"\d+", "<NUM>").unwrap())
            .build();
        let our = make_result("count: 123", "", 0);
        let system = make_result("count: 456", "", 0);
        let result = comparator.compare_stdout_filtered(&our, &system);
        assert!(result.is_matched());
    }

    #[test]
    fn test_compare_stderr_exact_match() {
        let comparator = Comparator::exact();
        let our = make_result("", "error", 1);
        let system = make_result("", "error", 1);
        let result = comparator.compare_stderr_exact(&our, &system);
        assert!(result.is_matched());
    }

    #[test]
    fn test_compare_stderr_filtered() {
        let comparator = Comparator::builder()
            .add_rule(FilterRule::new("num", r"\d+", "<NUM>").unwrap())
            .build();
        let our = make_result("", "error at line 10", 1);
        let system = make_result("", "error at line 20", 1);
        let result = comparator.compare_stderr_filtered(&our, &system);
        assert!(result.is_matched());
    }

    #[test]
    fn test_compare_exit_code_match() {
        let comparator = Comparator::exact();
        let our = make_result("", "", 0);
        let system = make_result("", "", 0);
        let result = comparator.compare_exit_code(&our, &system);
        assert!(result.is_matched());
    }

    #[test]
    fn test_compare_exit_code_mismatch() {
        let comparator = Comparator::exact();
        let our = make_result("", "", 0);
        let system = make_result("", "", 1);
        let result = comparator.compare_exit_code(&our, &system);
        assert!(!result.is_matched());
    }

    #[test]
    fn test_compare_multiple_modes() {
        let comparator = Comparator::exact();
        let our = make_result("hello", "", 0);
        let system = make_result("hello", "", 0);
        let result = comparator.compare(
            &our,
            &system,
            &[
                CompareMode::StdoutExact,
                CompareMode::StderrExact,
                CompareMode::ExitCode,
            ],
        );
        assert!(result.is_success());
        assert_eq!(result.results.len(), 3);
    }

    #[test]
    fn test_builder_pattern() {
        let comparator = Comparator::builder()
            .with_time_rules()
            .with_load_average()
            .with_uptime()
            .with_user_count()
            .build();
        assert!(!comparator.filter_rules.is_empty());
    }
}
