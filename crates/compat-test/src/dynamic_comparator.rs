//! 动态命令比较器
//!
//! 提供动态命令输出的比较功能

use crate::{
    CaptureConfig, ComparisonOptions, DynamicCommandResult, DynamicCommandRunner, TestLogger,
};
use std::fmt;

/// 单次迭代的比较结果
#[derive(Debug, Clone)]
pub struct IterationComparison {
    /// 迭代索引
    pub index: usize,
    /// 是否匹配
    pub matches: bool,
    /// 我们的实现输出
    pub our_output: String,
    /// 系统实现输出
    pub system_output: String,
}

impl IterationComparison {
    /// 创建新的迭代比较结果
    pub fn new(index: usize, matches: bool, our_output: String, system_output: String) -> Self {
        Self {
            index,
            matches,
            our_output,
            system_output,
        }
    }
}

/// 动态命令比较结果
#[derive(Debug, Clone)]
pub struct DynamicCompareResult {
    /// 迭代次数是否匹配
    pub iteration_count_match: bool,
    /// 我们的实现迭代次数
    pub our_iteration_count: usize,
    /// 系统实现迭代次数
    pub system_iteration_count: usize,
    /// 每次迭代的比较结果
    pub iteration_comparisons: Vec<IterationComparison>,
    /// 退出码是否匹配
    pub exit_code_match: bool,
    /// 我们的实现退出码
    pub our_exit_code: Option<i32>,
    /// 系统实现退出码
    pub system_exit_code: Option<i32>,
}

impl DynamicCompareResult {
    /// 创建新的动态比较结果
    pub fn new(
        our: &DynamicCommandResult,
        system: &DynamicCommandResult,
        iteration_comparisons: Vec<IterationComparison>,
    ) -> Self {
        let iteration_count_match = our.iteration_count() == system.iteration_count();
        let exit_code_match = our.exit_code == system.exit_code;

        Self {
            iteration_count_match,
            our_iteration_count: our.iteration_count(),
            system_iteration_count: system.iteration_count(),
            iteration_comparisons,
            exit_code_match,
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
        }
    }

    /// 测试是否成功（所有检查都通过）
    pub fn is_success(&self) -> bool {
        self.iteration_count_match
            && self.exit_code_match
            && self.iteration_comparisons.iter().all(|c| c.matches)
    }

    /// 生成错误消息
    pub fn error_message(&self, test_name: &str, args: &[&str]) -> String {
        let mut msg = format!("动态命令测试失败: {} {:?}\n", test_name, args);

        if !self.iteration_count_match {
            msg.push_str(&format!(
                "  迭代次数不匹配: 我们={}, 系统={}\n",
                self.our_iteration_count, self.system_iteration_count
            ));
        }

        if !self.exit_code_match {
            msg.push_str(&format!(
                "  退出码不匹配: 我们={:?}, 系统={:?}\n",
                self.our_exit_code, self.system_exit_code
            ));
        }

        let mismatched: Vec<_> = self
            .iteration_comparisons
            .iter()
            .filter(|c| !c.matches)
            .collect();

        if !mismatched.is_empty() {
            msg.push_str(&format!("  {} 次迭代输出不匹配:\n", mismatched.len()));
            for comp in mismatched.iter().take(3) {
                // 只显示前3个不匹配的迭代
                msg.push_str(&format!("    迭代 {}:\n", comp.index));
                msg.push_str(&format!("      我们: {:?}\n", comp.our_output));
                msg.push_str(&format!("      系统: {:?}\n", comp.system_output));
            }
            if mismatched.len() > 3 {
                msg.push_str(&format!("    ... 还有 {} 次不匹配\n", mismatched.len() - 3));
            }
        }

        msg
    }

    /// 获取匹配的迭代次数
    pub fn matching_iterations(&self) -> usize {
        self.iteration_comparisons
            .iter()
            .filter(|c| c.matches)
            .count()
    }

    /// 获取不匹配的迭代索引列表
    pub fn mismatched_iterations(&self) -> Vec<usize> {
        self.iteration_comparisons
            .iter()
            .filter(|c| !c.matches)
            .map(|c| c.index)
            .collect()
    }
}

impl fmt::Display for DynamicCompareResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_success() {
            write!(f, "所有 {} 次迭代匹配", self.our_iteration_count)
        } else {
            write!(
                f,
                "失败: {} 次迭代不匹配",
                self.mismatched_iterations().len()
            )
        }
    }
}

/// 动态命令比较器
pub struct DynamicComparator {
    /// 工具名称
    tool_name: String,
    /// 命令运行器
    runner: DynamicCommandRunner,
    /// 日志记录器
    logger: Option<TestLogger>,
}

impl DynamicComparator {
    /// 创建新的动态比较器
    pub fn new(tool_name: &str) -> Self {
        let logger = TestLogger::new(tool_name).ok();
        Self {
            tool_name: tool_name.to_string(),
            runner: DynamicCommandRunner::new(tool_name),
            logger,
        }
    }

    /// 检查系统命令是否可用
    pub fn has_system_command(&self) -> bool {
        self.runner.has_system_command()
    }

    /// 比较动态命令输出
    pub fn compare_dynamic(
        &mut self,
        test_name: &str,
        args: &[&str],
        config: &CaptureConfig,
        options: &ComparisonOptions,
    ) {
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        // 执行我们的实现
        let our = match self.runner.run_our_dynamic(args, config) {
            Ok(result) => result,
            Err(e) => {
                panic!("我们的实现执行失败: {}", e);
            }
        };

        // 执行系统实现
        let system = match self.runner.run_system_dynamic(args, config) {
            Some(Ok(result)) => result,
            Some(Err(e)) => {
                panic!("系统实现执行失败: {}", e);
            }
            None => {
                println!("跳过测试: 系统没有 {} 命令", self.tool_name);
                return;
            }
        };

        // 比较结果
        let result = self.do_compare(&our, &system, options);

        // 记录结果
        self.log_dynamic_result(test_name, args, &our, &system, &result);

        // 断言测试通过
        assert!(
            result.is_success(),
            "{}",
            result.error_message(&format!("{} {}", self.tool_name, test_name), args)
        );
    }

    /// 使用自定义规范化函数比较动态命令输出
    pub fn compare_dynamic_with_normalizer<F>(
        &mut self,
        test_name: &str,
        args: &[&str],
        config: &CaptureConfig,
        normalizer: F,
    ) where
        F: Fn(&str) -> String + 'static,
    {
        let options = ComparisonOptions::default();
        
        if !self.runner.has_system_command() {
            println!("跳过测试: 系统没有 {} 命令", self.tool_name);
            return;
        }

        // 执行我们的实现
        let our = match self.runner.run_our_dynamic(args, config) {
            Ok(result) => result,
            Err(e) => {
                panic!("我们的实现执行失败: {}", e);
            }
        };

        // 执行系统实现
        let system = match self.runner.run_system_dynamic(args, config) {
            Some(Ok(result)) => result,
            Some(Err(e)) => {
                panic!("系统实现执行失败: {}", e);
            }
            None => {
                println!("跳过测试: 系统没有 {} 命令", self.tool_name);
                return;
            }
        };

        // 使用自定义规范化器比较
        let result = self.do_compare_with_custom_normalizer(&our, &system, &options, &normalizer);

        // 记录结果
        self.log_dynamic_result(test_name, args, &our, &system, &result);

        // 断言测试通过
        assert!(
            result.is_success(),
            "{}",
            result.error_message(&format!("{} {}", self.tool_name, test_name), args)
        );
    }

    /// 使用自定义规范化器进行比较
    fn do_compare_with_custom_normalizer<F>(
        &self,
        our: &DynamicCommandResult,
        system: &DynamicCommandResult,
        _options: &ComparisonOptions,
        normalizer: &F,
    ) -> DynamicCompareResult
    where
        F: Fn(&str) -> String,
    {
        let min_iterations = our.iteration_count().min(system.iteration_count());
        let mut iteration_comparisons = Vec::new();

        // 比较每次迭代
        for i in 0..min_iterations {
            let our_iter = our.get_iteration(i).unwrap();
            let system_iter = system.get_iteration(i).unwrap();

            let our_output = normalizer(&our_iter.parsed_output);
            let system_output = normalizer(&system_iter.parsed_output);

            let matches = our_output == system_output;

            iteration_comparisons.push(IterationComparison::new(
                i,
                matches,
                our_output,
                system_output,
            ));
        }

        DynamicCompareResult::new(our, system, iteration_comparisons)
    }

    /// 内部方法：执行比较
    fn do_compare(
        &self,
        our: &DynamicCommandResult,
        system: &DynamicCommandResult,
        options: &ComparisonOptions,
    ) -> DynamicCompareResult {
        let min_iterations = our.iteration_count().min(system.iteration_count());
        let mut iteration_comparisons = Vec::new();

        // 比较每次迭代
        for i in 0..min_iterations {
            let our_iter = our.get_iteration(i).unwrap();
            let system_iter = system.get_iteration(i).unwrap();

            let our_output = self.normalize_output(&our_iter.parsed_output, options);
            let system_output = self.normalize_output(&system_iter.parsed_output, options);

            let matches = our_output == system_output;

            iteration_comparisons.push(IterationComparison::new(
                i,
                matches,
                our_output,
                system_output,
            ));
        }

        DynamicCompareResult::new(our, system, iteration_comparisons)
    }

    /// 规范化输出
    fn normalize_output(&self, output: &str, options: &ComparisonOptions) -> String {
        let mut normalized = output.to_string();

        // 应用自定义规范化函数
        if let Some(normalizer) = options.custom_normalizer {
            normalized = normalizer(&normalized);
        }

        // 规范化空白字符
        if options.normalize_whitespace {
            normalized = normalized
                .lines()
                .map(|line| line.trim())
                .collect::<Vec<_>>()
                .join("\n");
        }

        // 忽略时间戳（使用简单的正则替换）
        if options.ignore_timestamps {
            normalized = self.remove_timestamps(&normalized);
        }

        // 规范化环境特定数据
        if options.normalize_environment_data {
            normalized = self.normalize_environment_data(&normalized);
        }

        normalized
    }

    /// 移除时间戳
    fn remove_timestamps(&self, output: &str) -> String {
        // 简单的时间戳移除策略：
        // 1. 移除形如 HH:MM:SS 的时间
        // 2. 移除形如 YYYY-MM-DD 的日期
        // 3. 移除形如 HH:MM 的时间
        let mut result = output.to_string();

        // 移除 HH:MM:SS 格式
        result = result
            .lines()
            .map(|line| {
                let re = regex::bytes::RegexBuilder::new(r"\b\d{2}:\d{2}:\d{2}\b").unicode(false).build().unwrap();
                let result = re.replace_all(line.as_bytes(), b"XX:XX:XX");
                String::from_utf8_lossy(&result).into_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");

        // 移除 HH:MM 格式
        result = result
            .lines()
            .map(|line| {
                let re = regex::bytes::RegexBuilder::new(r"\b\d{2}:\d{2}\b").unicode(false).build().unwrap();
                let result = re.replace_all(line.as_bytes(), b"XX:XX");
                String::from_utf8_lossy(&result).into_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");

        // 移除 YYYY-MM-DD 格式
        result = result
            .lines()
            .map(|line| {
                let re = regex::bytes::RegexBuilder::new(r"\b\d{4}-\d{2}-\d{2}\b").unicode(false).build().unwrap();
                let result = re.replace_all(line.as_bytes(), b"XXXX-XX-XX");
                String::from_utf8_lossy(&result).into_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");

        result
    }

    /// 规范化环境特定数据
    fn normalize_environment_data(&self, output: &str) -> String {
        let mut result = output.to_string();

        // 规范化主机名（替换为通用占位符）
        result = result
            .lines()
            .map(|line| {
                // 匹配常见的主机名模式（字母数字和连字符）
                let re = regex::bytes::RegexBuilder::new(r"\b[a-zA-Z0-9][-a-zA-Z0-9]{0,62}\.local\b").unicode(false).build().unwrap();
                let result = re.replace_all(line.as_bytes(), b"hostname.local");
                String::from_utf8_lossy(&result).into_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");

        // 规范化用户名（在常见的用户名上下文中）
        result = result
            .lines()
            .map(|line| {
                // 匹配 "user: username" 或 "USER=username" 模式
                let re = regex::bytes::RegexBuilder::new(r"\b([Uu][Ss][Ee][Rr][:=]\s*)[a-zA-Z0-9_-]+").unicode(false).build().unwrap();
                let result = re.replace_all(line.as_bytes(), b"${1}USERNAME");
                String::from_utf8_lossy(&result).into_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");

        // 规范化进程ID（PID）
        result = result
            .lines()
            .map(|line| {
                // 匹配 "PID: 12345" 或 "pid=12345" 或 "(pid 12345)" 或 "pid 12345" 模式
                let re = regex::bytes::RegexBuilder::new(r"([Pp][Ii][Dd][:=]\s*)\d+").unicode(false).build().unwrap();
                let result = re.replace_all(line.as_bytes(), b"${1}XXXXX");
                
                let re2 = regex::bytes::RegexBuilder::new(r"(?i)\bpid \d+\b").unicode(false).build().unwrap();
                let result2 = re2.replace_all(&result, b"pid XXXXX");
                
                let re3 = regex::bytes::RegexBuilder::new(r"(?i)\(pid \d+\)").unicode(false).build().unwrap();
                let result3 = re3.replace_all(&result2, b"(pid XXXXX)");
                
                // pkill output might contain "pkill killed (pid 12345)"
                let re4 = regex::bytes::RegexBuilder::new(r"pkill killed \(pid \d+\)").unicode(false).build().unwrap();
                let result4 = re4.replace_all(&result3, b"pkill killed (pid XXXXX)");
                
                let re5 = regex::bytes::RegexBuilder::new(r"killed \(pid \d+\)").unicode(false).build().unwrap();
                let result5 = re5.replace_all(&result4, b"killed (pid XXXXX)");
                
                let re6 = regex::bytes::RegexBuilder::new(r"(?i)pkill killed \(pid \d+\)").unicode(false).build().unwrap();
                let result6 = re6.replace_all(&result5, b"pkill killed (pid XXXXX)");
                
                let re7 = regex::bytes::RegexBuilder::new(r"\(pid \d+\)").unicode(false).build().unwrap();
                let result7 = re7.replace_all(&result6, b"(pid XXXXX)");
                
                String::from_utf8_lossy(&result7).into_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");

        // 规范化内存地址（十六进制地址）
        result = result
            .lines()
            .map(|line| {
                // 匹配 0x 开头的十六进制地址
                let re = regex::bytes::RegexBuilder::new(r"\b0x[0-9a-fA-F]+\b").unicode(false).build().unwrap();
                let result = re.replace_all(line.as_bytes(), b"0xADDRESS");
                String::from_utf8_lossy(&result).into_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");

        // 规范化临时文件路径
        result = result
            .lines()
            .map(|line| {
                // 匹配 /tmp/ 路径
                let re = regex::bytes::RegexBuilder::new(r"/tmp/[a-zA-Z0-9_.-]+").unicode(false).build().unwrap();
                let result = re.replace_all(line.as_bytes(), b"/tmp/TEMPFILE");
                String::from_utf8_lossy(&result).into_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");

        result
    }

    /// 记录动态命令测试结果
    fn log_dynamic_result(
        &mut self,
        test_name: &str,
        args: &[&str],
        our: &DynamicCommandResult,
        system: &DynamicCommandResult,
        result: &DynamicCompareResult,
    ) {
        if let Some(ref mut logger) = self.logger {
            let _ = logger.log_dynamic_comparison(test_name, args, our, system, result);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OutputIteration;
    use std::time::Instant;

    fn make_iteration(index: usize, output: &str) -> OutputIteration {
        OutputIteration::new(
            index,
            Instant::now(),
            output.to_string(),
            output.to_string(),
        )
    }

    fn make_result(iterations: Vec<&str>, exit_code: Option<i32>) -> DynamicCommandResult {
        let mut result = DynamicCommandResult::new();
        for (i, output) in iterations.iter().enumerate() {
            result.iterations.push(make_iteration(i, output));
        }
        result.exit_code = exit_code;
        result
    }

    #[test]
    fn test_iteration_comparison_new() {
        let comp = IterationComparison::new(0, true, "out1".to_string(), "out2".to_string());
        assert_eq!(comp.index, 0);
        assert!(comp.matches);
        assert_eq!(comp.our_output, "out1");
        assert_eq!(comp.system_output, "out2");
    }

    #[test]
    fn test_dynamic_compare_result_success() {
        let our = make_result(vec!["iter1", "iter2"], Some(0));
        let system = make_result(vec!["iter1", "iter2"], Some(0));
        let comparisons = vec![
            IterationComparison::new(0, true, "iter1".to_string(), "iter1".to_string()),
            IterationComparison::new(1, true, "iter2".to_string(), "iter2".to_string()),
        ];

        let result = DynamicCompareResult::new(&our, &system, comparisons);
        assert!(result.is_success());
        assert!(result.iteration_count_match);
        assert!(result.exit_code_match);
        assert_eq!(result.matching_iterations(), 2);
        assert_eq!(result.mismatched_iterations().len(), 0);
    }

    #[test]
    fn test_dynamic_compare_result_iteration_count_mismatch() {
        let our = make_result(vec!["iter1", "iter2"], Some(0));
        let system = make_result(vec!["iter1"], Some(0));
        let comparisons = vec![IterationComparison::new(
            0,
            true,
            "iter1".to_string(),
            "iter1".to_string(),
        )];

        let result = DynamicCompareResult::new(&our, &system, comparisons);
        assert!(!result.is_success());
        assert!(!result.iteration_count_match);
        assert_eq!(result.our_iteration_count, 2);
        assert_eq!(result.system_iteration_count, 1);
    }

    #[test]
    fn test_dynamic_compare_result_exit_code_mismatch() {
        let our = make_result(vec!["iter1"], Some(0));
        let system = make_result(vec!["iter1"], Some(1));
        let comparisons = vec![IterationComparison::new(
            0,
            true,
            "iter1".to_string(),
            "iter1".to_string(),
        )];

        let result = DynamicCompareResult::new(&our, &system, comparisons);
        assert!(!result.is_success());
        assert!(!result.exit_code_match);
        assert_eq!(result.our_exit_code, Some(0));
        assert_eq!(result.system_exit_code, Some(1));
    }

    #[test]
    fn test_dynamic_compare_result_iteration_mismatch() {
        let our = make_result(vec!["iter1", "iter2"], Some(0));
        let system = make_result(vec!["iter1", "iter3"], Some(0));
        let comparisons = vec![
            IterationComparison::new(0, true, "iter1".to_string(), "iter1".to_string()),
            IterationComparison::new(1, false, "iter2".to_string(), "iter3".to_string()),
        ];

        let result = DynamicCompareResult::new(&our, &system, comparisons);
        assert!(!result.is_success());
        assert_eq!(result.matching_iterations(), 1);
        assert_eq!(result.mismatched_iterations(), vec![1]);
    }

    #[test]
    fn test_dynamic_compare_result_error_message() {
        let our = make_result(vec!["iter1", "iter2"], Some(0));
        let system = make_result(vec!["iter1", "iter3"], Some(1));
        let comparisons = vec![
            IterationComparison::new(0, true, "iter1".to_string(), "iter1".to_string()),
            IterationComparison::new(1, false, "iter2".to_string(), "iter3".to_string()),
        ];

        let result = DynamicCompareResult::new(&our, &system, comparisons);
        let msg = result.error_message("test", &["arg1"]);

        assert!(msg.contains("动态命令测试失败"));
        assert!(msg.contains("test"));
        assert!(msg.contains("退出码不匹配"));
        assert!(msg.contains("迭代输出不匹配"));
    }

    #[test]
    fn test_dynamic_comparator_new() {
        let comparator = DynamicComparator::new("test");
        assert_eq!(comparator.tool_name, "test");
    }

    #[test]
    fn test_do_compare_identical_outputs() {
        let comparator = DynamicComparator::new("test");
        let our = make_result(vec!["iter1", "iter2"], Some(0));
        let system = make_result(vec!["iter1", "iter2"], Some(0));
        let options = ComparisonOptions::default();

        let result = comparator.do_compare(&our, &system, &options);
        assert!(result.is_success());
        assert_eq!(result.matching_iterations(), 2);
    }

    #[test]
    fn test_do_compare_different_outputs() {
        let comparator = DynamicComparator::new("test");
        let our = make_result(vec!["iter1", "iter2"], Some(0));
        let system = make_result(vec!["iter1", "iter3"], Some(0));
        let options = ComparisonOptions::default();

        let result = comparator.do_compare(&our, &system, &options);
        assert!(!result.is_success());
        assert_eq!(result.matching_iterations(), 1);
        assert_eq!(result.mismatched_iterations(), vec![1]);
    }

    #[test]
    fn test_normalize_output_with_whitespace() {
        let comparator = DynamicComparator::new("test");
        let options = ComparisonOptions::default().with_normalize_whitespace(true);

        let output = "  line1  \n  line2  \n";
        let normalized = comparator.normalize_output(output, &options);
        assert_eq!(normalized, "line1\nline2");
    }

    #[test]
    fn test_normalize_output_with_custom_normalizer() {
        let comparator = DynamicComparator::new("test");
        fn custom_norm(s: &str) -> String {
            s.to_uppercase()
        }
        let options = ComparisonOptions::default().with_custom_normalizer(custom_norm);

        let output = "hello world";
        let normalized = comparator.normalize_output(output, &options);
        assert_eq!(normalized, "HELLO WORLD");
    }

    #[test]
    fn test_remove_timestamps() {
        let comparator = DynamicComparator::new("test");

        let output = "Time: 12:34:56\nDate: 2024-01-15\nShort: 09:30";
        let result = comparator.remove_timestamps(output);

        assert!(result.contains("XX:XX:XX"));
        assert!(result.contains("XXXX-XX-XX"));
        assert!(result.contains("XX:XX"));
        assert!(!result.contains("12:34:56"));
        assert!(!result.contains("2024-01-15"));
        assert!(!result.contains("09:30"));
    }

    #[test]
    fn test_do_compare_with_timestamp_normalization() {
        let comparator = DynamicComparator::new("test");
        let our = make_result(vec!["Time: 12:34:56"], Some(0));
        let system = make_result(vec!["Time: 12:34:57"], Some(0));
        let options = ComparisonOptions::default().with_ignore_timestamps(true);

        let result = comparator.do_compare(&our, &system, &options);
        assert!(result.is_success());
    }

    #[test]
    fn test_do_compare_different_iteration_counts() {
        let comparator = DynamicComparator::new("test");
        let our = make_result(vec!["iter1", "iter2", "iter3"], Some(0));
        let system = make_result(vec!["iter1", "iter2"], Some(0));
        let options = ComparisonOptions::default();

        let result = comparator.do_compare(&our, &system, &options);
        assert!(!result.is_success());
        assert!(!result.iteration_count_match);
        assert_eq!(result.iteration_comparisons.len(), 2); // 只比较最小数量
    }

    #[test]
    fn test_normalize_environment_data_hostname() {
        let comparator = DynamicComparator::new("test");
        let output = "Connected to myserver.local\nHost: testhost.local";
        let result = comparator.normalize_environment_data(output);
        
        assert!(result.contains("hostname.local"));
        assert!(!result.contains("myserver.local"));
        assert!(!result.contains("testhost.local"));
    }

    #[test]
    fn test_normalize_environment_data_username() {
        let comparator = DynamicComparator::new("test");
        let output = "user: john_doe\nUSER=alice123";
        let result = comparator.normalize_environment_data(output);
        
        assert!(result.contains("user: USERNAME"));
        assert!(result.contains("USER=USERNAME"));
        assert!(!result.contains("john_doe"));
        assert!(!result.contains("alice123"));
    }

    #[test]
    fn test_normalize_environment_data_pid() {
        let comparator = DynamicComparator::new("test");
        let output = "PID: 12345\npid=67890";
        let result = comparator.normalize_environment_data(output);
        
        assert!(result.contains("PID: XXXXX"));
        assert!(result.contains("pid=XXXXX"));
        assert!(!result.contains("12345"));
        assert!(!result.contains("67890"));
    }

    #[test]
    fn test_normalize_environment_data_memory_address() {
        let comparator = DynamicComparator::new("test");
        let output = "Address: 0x7fff5fbff8a0\nPointer: 0xdeadbeef";
        let result = comparator.normalize_environment_data(output);
        
        assert!(result.contains("0xADDRESS"));
        assert!(!result.contains("0x7fff5fbff8a0"));
        assert!(!result.contains("0xdeadbeef"));
    }

    #[test]
    fn test_normalize_environment_data_temp_paths() {
        let comparator = DynamicComparator::new("test");
        let output = "File: /tmp/test123.txt\nPath: /tmp/temp_file.log";
        let result = comparator.normalize_environment_data(output);
        
        assert!(result.contains("/tmp/TEMPFILE"));
        assert!(!result.contains("/tmp/test123.txt"));
        assert!(!result.contains("/tmp/temp_file.log"));
    }

    #[test]
    fn test_do_compare_with_environment_normalization() {
        let comparator = DynamicComparator::new("test");
        let our = make_result(vec!["user: alice\nPID: 12345"], Some(0));
        let system = make_result(vec!["user: bob\nPID: 67890"], Some(0));
        let options = ComparisonOptions::default().with_normalize_environment_data(true);

        let result = comparator.do_compare(&our, &system, &options);
        assert!(result.is_success());
    }

    #[test]
    fn test_comparison_options_with_environment_normalization() {
        let options = ComparisonOptions::new()
            .with_normalize_environment_data(true);
        
        assert!(options.normalize_environment_data);
    }
}
