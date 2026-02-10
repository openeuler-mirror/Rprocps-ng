//! 测试日志记录器
//!
//! 为每个工具创建单独的日志文件，记录兼容性测试的详细信息。
//! 同一个日志文件中可以保存多个测试的结果，每个测试只保留最新一次的结果。

use crate::{CommandResult, CompareResult, DynamicCommandResult, DynamicCompareResult};
use chrono::Local;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

/// 测试日志分隔符
const TEST_SEPARATOR: &str =
    "================================================================================";
/// 测试开始标记
const TEST_START_MARKER: &str = ">>> TEST_START: ";
/// 测试结束标记
const TEST_END_MARKER: &str = "<<< TEST_END: ";

/// 测试日志记录器
///
/// 为每个工具创建单独的日志文件，记录兼容性测试的详细信息。
/// 日志文件路径: `target/compat-logs/{tool_name}_compat.log`
///
/// 同一个日志文件中可以保存多个测试的结果，每个测试只保留最新一次的结果。
///
/// # 示例
///
/// ```rust,no_run
/// use compat_test::TestLogger;
///
/// let mut logger = TestLogger::new("w").unwrap();
/// // 使用 logger 记录测试结果...
/// ```
pub struct TestLogger {
    /// 日志文件路径
    path: PathBuf,
    /// 工具名称
    tool_name: String,
    /// 已有的测试结果（测试名称 -> 日志内容）
    existing_tests: HashMap<String, String>,
    /// 当前测试名称
    current_test: Option<String>,
    /// 当前测试的日志内容
    current_content: String,
}

impl TestLogger {
    /// 创建新的日志记录器
    ///
    /// 日志文件路径: `target/compat-logs/{tool_name}_compat.log`
    /// 如果日志文件已存在，会读取并解析已有的测试结果。
    ///
    /// # 参数
    ///
    /// * `tool_name` - 工具名称（如 "w"、"kill"、"ps"）
    ///
    /// # 返回
    ///
    /// 返回 `io::Result<Self>`，如果创建目录或文件失败则返回错误。
    pub fn new(tool_name: &str) -> io::Result<Self> {
        // 创建日志目录
        let log_dir = PathBuf::from("target/compat-logs");
        fs::create_dir_all(&log_dir)?;

        // 创建日志文件路径
        let path = log_dir.join(format!("{}_compat.log", tool_name));

        // 读取已有的测试结果
        let existing_tests = if path.exists() {
            Self::parse_existing_log(&path)?
        } else {
            HashMap::new()
        };

        Ok(Self {
            path,
            tool_name: tool_name.to_string(),
            existing_tests,
            current_test: None,
            current_content: String::new(),
        })
    }

    /// 解析已有的日志文件，提取各个测试的结果
    fn parse_existing_log(path: &PathBuf) -> io::Result<HashMap<String, String>> {
        let content = fs::read_to_string(path)?;
        let mut tests = HashMap::new();
        let mut current_test_name: Option<String> = None;
        let mut current_content = String::new();

        for line in content.lines() {
            if let Some(name) = line.strip_prefix(TEST_START_MARKER) {
                // 开始新的测试
                current_test_name = Some(name.to_string());
                current_content.clear();
                current_content.push_str(line);
                current_content.push('\n');
            } else if let Some(name) = line.strip_prefix(TEST_END_MARKER) {
                // 结束当前测试
                current_content.push_str(line);
                current_content.push('\n');
                if let Some(ref test_name) = current_test_name {
                    if test_name == name {
                        tests.insert(test_name.clone(), current_content.clone());
                    }
                }
                current_test_name = None;
                current_content.clear();
            } else if current_test_name.is_some() {
                // 在测试内容中
                current_content.push_str(line);
                current_content.push('\n');
            }
        }

        Ok(tests)
    }

    /// 保存所有测试结果到日志文件
    fn save_all(&self) -> io::Result<()> {
        let mut file = File::create(&self.path)?;

        // 按测试名称排序输出
        let mut test_names: Vec<&String> = self.existing_tests.keys().collect();
        test_names.sort();

        for test_name in test_names {
            if let Some(content) = self.existing_tests.get(test_name) {
                write!(file, "{}", content)?;
            }
        }

        file.flush()?;
        Ok(())
    }

    /// 获取日志文件路径
    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    /// 获取工具名称
    pub fn tool_name(&self) -> &str {
        &self.tool_name
    }

    /// 记录对比结果
    ///
    /// 记录测试名称、参数、时间、重构版本输出、原生版本输出和对比结果。
    /// 如果同名测试已存在，会替换为最新的结果。
    ///
    /// # 参数
    ///
    /// * `test_name` - 测试名称
    /// * `args` - 命令参数
    /// * `our_result` - 重构版本的执行结果
    /// * `system_result` - 原生版本的执行结果
    /// * `compare_result` - 对比结果
    pub fn log_comparison(
        &mut self,
        test_name: &str,
        args: &[&str],
        our_result: &CommandResult,
        system_result: &CommandResult,
        compare_result: &CompareResult,
    ) -> io::Result<()> {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");

        // 构建测试日志内容
        let mut content = String::new();
        content.push_str(&format!("{}{}\n", TEST_START_MARKER, test_name));
        content.push_str(&format!("{}\n", TEST_SEPARATOR));
        content.push_str(&format!("测试: {}\n", test_name));
        content.push_str(&format!("参数: {:?}\n", args));
        content.push_str(&format!("时间: {}\n", timestamp));
        content.push_str(&format!("{}\n", TEST_SEPARATOR));
        content.push('\n');

        // 记录重构版本输出
        content.push_str("--- 重构版本输出 ---\n");
        content.push_str(&format!("退出码: {}\n", our_result.exit_code));
        content.push_str("标准输出:\n");
        content.push_str(&our_result.stdout);
        if !our_result.stdout.ends_with('\n') {
            content.push('\n');
        }
        content.push_str("标准错误:\n");
        content.push_str(&our_result.stderr);
        if !our_result.stderr.ends_with('\n') {
            content.push('\n');
        }
        content.push('\n');

        // 记录原生版本输出
        content.push_str("--- 原生版本输出 ---\n");
        content.push_str(&format!("退出码: {}\n", system_result.exit_code));
        content.push_str("标准输出:\n");
        content.push_str(&system_result.stdout);
        if !system_result.stdout.ends_with('\n') {
            content.push('\n');
        }
        content.push_str("标准错误:\n");
        content.push_str(&system_result.stderr);
        if !system_result.stderr.ends_with('\n') {
            content.push('\n');
        }
        content.push('\n');

        // 记录对比结果
        content.push_str("--- 对比结果 ---\n");
        // 退出码
        let exit_status = if compare_result.exit_code_match {
            "✓ 匹配"
        } else {
            "✗ 不匹配"
        };
        content.push_str(&format!("退出码: {}\n", exit_status));

        // 标准输出
        if let Some(matched) = compare_result.stdout_match {
            let status = if matched {
                "✓ 匹配"
            } else {
                "✗ 不匹配"
            };
            let label = compare_result.stdout_label.as_deref().unwrap_or("标准输出");
            content.push_str(&format!("{}: {}\n", label, status));
        }

        // 标准错误
        if let Some(matched) = compare_result.stderr_match {
            let status = if matched {
                "✓ 匹配"
            } else {
                "✗ 不匹配"
            };
            content.push_str(&format!("标准错误: {}\n", status));
        }
        content.push('\n');

        // 设置当前测试
        self.current_test = Some(test_name.to_string());
        self.current_content = content;

        Ok(())
    }

    /// 记录过滤后的输出
    ///
    /// 同时记录过滤前和过滤后的输出，便于调试过滤规则。
    ///
    /// # 参数
    ///
    /// * `label` - 标签（如 "重构版本" 或 "原生版本"）
    /// * `original` - 过滤前的输出
    /// * `filtered` - 过滤后的输出
    pub fn log_filtered_output(
        &mut self,
        label: &str,
        original: &str,
        filtered: &str,
    ) -> io::Result<()> {
        self.current_content
            .push_str(&format!("--- 过滤前输出（{}）---\n", label));
        self.current_content.push_str(original);
        if !original.ends_with('\n') {
            self.current_content.push('\n');
        }
        self.current_content.push('\n');
        self.current_content
            .push_str(&format!("--- 过滤后输出（{}）---\n", label));
        self.current_content.push_str(filtered);
        if !filtered.ends_with('\n') {
            self.current_content.push('\n');
        }
        self.current_content.push('\n');

        Ok(())
    }

    /// 生成并记录 diff 格式的差异报告
    ///
    /// 使用类似 unified diff 的格式显示两个输出之间的差异。
    ///
    /// # 参数
    ///
    /// * `our_output` - 重构版本的输出
    /// * `system_output` - 原生版本的输出
    pub fn log_diff(&mut self, our_output: &str, system_output: &str) -> io::Result<()> {
        self.current_content.push_str("--- 差异报告 ---\n");
        self.current_content.push_str("--- 重构版本\n");
        self.current_content.push_str("+++ 原生版本\n");
        self.current_content.push('\n');

        let our_lines: Vec<&str> = our_output.lines().collect();
        let system_lines: Vec<&str> = system_output.lines().collect();

        let max_lines = our_lines.len().max(system_lines.len());

        for i in 0..max_lines {
            let our_line = our_lines.get(i).copied().unwrap_or("");
            let system_line = system_lines.get(i).copied().unwrap_or("");

            if our_line != system_line {
                if i < our_lines.len() {
                    self.current_content.push_str(&format!("-{}\n", our_line));
                }
                if i < system_lines.len() {
                    self.current_content
                        .push_str(&format!("+{}\n", system_line));
                }
            } else {
                self.current_content.push_str(&format!(" {}\n", our_line));
            }
        }

        self.current_content.push('\n');
        Ok(())
    }

    /// 完成当前测试的日志记录并保存
    ///
    /// 将当前测试的日志内容添加到已有测试结果中，并保存到文件。
    /// 如果同名测试已存在，会替换为最新的结果。
    pub fn finish(&mut self) -> io::Result<()> {
        if let Some(ref test_name) = self.current_test {
            // 添加测试结束标记
            self.current_content
                .push_str(&format!("{}{}\n", TEST_END_MARKER, test_name));

            // 更新或添加测试结果
            self.existing_tests
                .insert(test_name.clone(), self.current_content.clone());

            // 保存所有测试结果
            self.save_all()?;

            // 清理当前状态
            self.current_test = None;
            self.current_content.clear();
        }
        Ok(())
    }

    /// 写入原始内容到当前测试日志
    pub fn write(&mut self, content: &str) -> io::Result<()> {
        self.current_content.push_str(content);
        Ok(())
    }

    /// 写入一行内容到当前测试日志
    pub fn writeln(&mut self, content: &str) -> io::Result<()> {
        self.current_content.push_str(content);
        self.current_content.push('\n');
        Ok(())
    }

    /// 记录动态命令对比结果
    ///
    /// 记录动态命令测试的详细信息，包括每次迭代的输出和比较结果。
    ///
    /// # 参数
    ///
    /// * `test_name` - 测试名称
    /// * `args` - 命令参数
    /// * `our_result` - 重构版本的执行结果
    /// * `system_result` - 原生版本的执行结果
    /// * `compare_result` - 对比结果
    pub fn log_dynamic_comparison(
        &mut self,
        test_name: &str,
        args: &[&str],
        our_result: &DynamicCommandResult,
        system_result: &DynamicCommandResult,
        compare_result: &DynamicCompareResult,
    ) -> io::Result<()> {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");

        // 构建测试日志内容
        let mut content = String::new();
        content.push_str(&format!("{}{}\n", TEST_START_MARKER, test_name));
        content.push_str(&format!("{}\n", TEST_SEPARATOR));
        content.push_str(&format!("动态命令测试: {}\n", test_name));
        content.push_str(&format!("参数: {:?}\n", args));
        content.push_str(&format!("时间: {}\n", timestamp));
        content.push_str(&format!("{}\n", TEST_SEPARATOR));
        content.push('\n');

        // 记录重构版本输出
        content.push_str("--- 重构版本输出 ---\n");
        content.push_str(&format!("迭代次数: {}\n", our_result.iteration_count()));
        content.push_str(&format!("退出码: {:?}\n", our_result.exit_code));
        content.push_str(&format!("超时终止: {}\n", our_result.timed_out));
        content.push_str(&format!(
            "达到最大迭代: {}\n",
            our_result.max_iterations_reached
        ));
        content.push_str(&format!(
            "总时长: {:.2}秒\n",
            our_result.total_duration.as_secs_f64()
        ));
        content.push('\n');

        // 记录每次迭代的输出
        for iteration in &our_result.iterations {
            content.push_str(&format!("  迭代 {}:\n", iteration.index));
            content.push_str("  解析后输出:\n");
            for line in iteration.parsed_output.lines() {
                content.push_str(&format!("    {}\n", line));
            }
            content.push('\n');
        }

        // 记录原生版本输出
        content.push_str("--- 原生版本输出 ---\n");
        content.push_str(&format!(
            "迭代次数: {}\n",
            system_result.iteration_count()
        ));
        content.push_str(&format!("退出码: {:?}\n", system_result.exit_code));
        content.push_str(&format!("超时终止: {}\n", system_result.timed_out));
        content.push_str(&format!(
            "达到最大迭代: {}\n",
            system_result.max_iterations_reached
        ));
        content.push_str(&format!(
            "总时长: {:.2}秒\n",
            system_result.total_duration.as_secs_f64()
        ));
        content.push('\n');

        // 记录每次迭代的输出
        for iteration in &system_result.iterations {
            content.push_str(&format!("  迭代 {}:\n", iteration.index));
            content.push_str("  解析后输出:\n");
            for line in iteration.parsed_output.lines() {
                content.push_str(&format!("    {}\n", line));
            }
            content.push('\n');
        }

        // 记录对比结果
        content.push_str("--- 对比结果 ---\n");

        // 迭代次数
        let iteration_status = if compare_result.iteration_count_match {
            "✓ 匹配"
        } else {
            "✗ 不匹配"
        };
        content.push_str(&format!(
            "迭代次数: {} (我们={}, 系统={})\n",
            iteration_status,
            compare_result.our_iteration_count,
            compare_result.system_iteration_count
        ));

        // 退出码
        let exit_status = if compare_result.exit_code_match {
            "✓ 匹配"
        } else {
            "✗ 不匹配"
        };
        content.push_str(&format!(
            "退出码: {} (我们={:?}, 系统={:?})\n",
            exit_status, compare_result.our_exit_code, compare_result.system_exit_code
        ));

        // 迭代比较统计
        let matching = compare_result.matching_iterations();
        let total = compare_result.iteration_comparisons.len();
        content.push_str(&format!("匹配的迭代: {}/{}\n", matching, total));
        content.push('\n');

        // 记录每次迭代的差异
        self.log_iteration_differences(&mut content, compare_result)?;

        // 设置当前测试
        self.current_test = Some(test_name.to_string());
        self.current_content = content;

        Ok(())
    }

    /// 记录迭代级别的差异
    ///
    /// 详细记录每次不匹配迭代的输出差异。
    ///
    /// # 参数
    ///
    /// * `content` - 日志内容缓冲区
    /// * `compare_result` - 对比结果
    fn log_iteration_differences(
        &self,
        content: &mut String,
        compare_result: &DynamicCompareResult,
    ) -> io::Result<()> {
        let mismatched: Vec<_> = compare_result
            .iteration_comparisons
            .iter()
            .filter(|c| !c.matches)
            .collect();

        if mismatched.is_empty() {
            content.push_str("所有迭代输出匹配 ✓\n");
            return Ok(());
        }

        content.push_str(&format!("--- 不匹配的迭代 ({} 个) ---\n", mismatched.len()));
        content.push('\n');

        for comp in &mismatched {
            content.push_str(&format!("迭代 {} 不匹配:\n", comp.index));
            content.push('\n');

            content.push_str("  重构版本输出:\n");
            for line in comp.our_output.lines() {
                content.push_str(&format!("    {}\n", line));
            }
            content.push('\n');

            content.push_str("  原生版本输出:\n");
            for line in comp.system_output.lines() {
                content.push_str(&format!("    {}\n", line));
            }
            content.push('\n');

            // 生成差异报告
            self.log_iteration_diff(content, &comp.our_output, &comp.system_output)?;
            content.push('\n');
        }

        Ok(())
    }

    /// 生成迭代级别的 diff 格式差异报告
    ///
    /// # 参数
    ///
    /// * `content` - 日志内容缓冲区
    /// * `our_output` - 重构版本的输出
    /// * `system_output` - 原生版本的输出
    fn log_iteration_diff(
        &self,
        content: &mut String,
        our_output: &str,
        system_output: &str,
    ) -> io::Result<()> {
        content.push_str("  差异报告:\n");
        content.push_str("  --- 重构版本\n");
        content.push_str("  +++ 原生版本\n");

        let our_lines: Vec<&str> = our_output.lines().collect();
        let system_lines: Vec<&str> = system_output.lines().collect();

        let max_lines = our_lines.len().max(system_lines.len());

        for i in 0..max_lines {
            let our_line = our_lines.get(i).copied().unwrap_or("");
            let system_line = system_lines.get(i).copied().unwrap_or("");

            if our_line != system_line {
                if i < our_lines.len() {
                    content.push_str(&format!("  -{}\n", our_line));
                }
                if i < system_lines.len() {
                    content.push_str(&format!("  +{}\n", system_line));
                }
            } else {
                content.push_str(&format!("   {}\n", our_line));
            }
        }

        Ok(())
    }
}

impl Drop for TestLogger {
    fn drop(&mut self) {
        // 如果有未完成的测试，自动完成并保存
        if self.current_test.is_some() {
            let _ = self.finish();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn cleanup_test_log(tool_name: &str) {
        let path = PathBuf::from(format!("target/compat-logs/{}_compat.log", tool_name));
        let _ = fs::remove_file(path);
    }

    /// 创建对比结果（用于测试）
    fn make_compare_result(our: &CommandResult, system: &CommandResult) -> CompareResult {
        CompareResult {
            exit_code_match: our.exit_code == system.exit_code,
            stdout_match: Some(our.stdout == system.stdout),
            stderr_match: Some(our.stderr == system.stderr),
            stdout_label: None,
            our_exit_code: our.exit_code,
            system_exit_code: system.exit_code,
            our_stdout: our.stdout.clone(),
            system_stdout: system.stdout.clone(),
            our_stderr: our.stderr.clone(),
            system_stderr: system.stderr.clone(),
        }
    }

    #[test]
    fn test_logger_new() {
        let tool_name = "test_logger_new";
        cleanup_test_log(tool_name);

        let logger = TestLogger::new(tool_name).unwrap();
        assert_eq!(logger.tool_name(), tool_name);

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_logger_preserves_other_tests() {
        let tool_name = "test_logger_preserve";
        cleanup_test_log(tool_name);

        // 创建第一个测试
        {
            let mut logger = TestLogger::new(tool_name).unwrap();
            let our_result = CommandResult::new("first stdout".to_string(), "".to_string(), 0);
            let system_result =
                CommandResult::new("first system stdout".to_string(), "".to_string(), 0);
            let compare_result = make_compare_result(&our_result, &system_result);
            logger
                .log_comparison(
                    "test_first",
                    &["-a"],
                    &our_result,
                    &system_result,
                    &compare_result,
                )
                .unwrap();
            logger.finish().unwrap();
        }

        // 创建第二个测试
        {
            let mut logger = TestLogger::new(tool_name).unwrap();
            let our_result = CommandResult::new("second stdout".to_string(), "".to_string(), 0);
            let system_result =
                CommandResult::new("second system stdout".to_string(), "".to_string(), 0);
            let compare_result = make_compare_result(&our_result, &system_result);
            logger
                .log_comparison(
                    "test_second",
                    &["-b"],
                    &our_result,
                    &system_result,
                    &compare_result,
                )
                .unwrap();
            logger.finish().unwrap();
        }

        // 读取文件内容，应该包含两个测试的内容
        let content =
            fs::read_to_string(format!("target/compat-logs/{}_compat.log", tool_name)).unwrap();
        assert!(content.contains("test_first"), "应该包含第一个测试");
        assert!(content.contains("test_second"), "应该包含第二个测试");
        assert!(content.contains("first stdout"), "应该包含第一个测试的输出");
        assert!(
            content.contains("second stdout"),
            "应该包含第二个测试的输出"
        );

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_logger_updates_same_test() {
        let tool_name = "test_logger_update";
        cleanup_test_log(tool_name);

        // 创建第一次测试
        {
            let mut logger = TestLogger::new(tool_name).unwrap();
            let our_result = CommandResult::new("old stdout".to_string(), "".to_string(), 0);
            let system_result =
                CommandResult::new("old system stdout".to_string(), "".to_string(), 0);
            let compare_result = make_compare_result(&our_result, &system_result);
            logger
                .log_comparison(
                    "test_same",
                    &["-a"],
                    &our_result,
                    &system_result,
                    &compare_result,
                )
                .unwrap();
            logger.finish().unwrap();
        }

        // 更新同一个测试
        {
            let mut logger = TestLogger::new(tool_name).unwrap();
            let our_result = CommandResult::new("new stdout".to_string(), "".to_string(), 0);
            let system_result =
                CommandResult::new("new system stdout".to_string(), "".to_string(), 0);
            let compare_result = make_compare_result(&our_result, &system_result);
            logger
                .log_comparison(
                    "test_same",
                    &["-a"],
                    &our_result,
                    &system_result,
                    &compare_result,
                )
                .unwrap();
            logger.finish().unwrap();
        }

        // 读取文件内容，应该只有最新的内容
        let content =
            fs::read_to_string(format!("target/compat-logs/{}_compat.log", tool_name)).unwrap();
        assert!(content.contains("new stdout"), "应该包含新的输出");
        assert!(!content.contains("old stdout"), "不应该包含旧的输出");

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_log_comparison() {
        let tool_name = "test_log_comparison";
        cleanup_test_log(tool_name);

        let mut logger = TestLogger::new(tool_name).unwrap();

        let our_result = CommandResult::new("our stdout".to_string(), "".to_string(), 0);
        let system_result = CommandResult::new("system stdout".to_string(), "".to_string(), 0);
        let compare_result = make_compare_result(&our_result, &system_result);

        logger
            .log_comparison(
                "test_example",
                &["-s", "-h"],
                &our_result,
                &system_result,
                &compare_result,
            )
            .unwrap();
        logger.finish().unwrap();

        let content = fs::read_to_string(logger.path()).unwrap();
        assert!(content.contains("测试: test_example"));
        assert!(content.contains("参数:"));
        assert!(content.contains("重构版本输出"));
        assert!(content.contains("原生版本输出"));
        assert!(content.contains("对比结果"));

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_log_filtered_output() {
        let tool_name = "test_log_filtered";
        cleanup_test_log(tool_name);

        let mut logger = TestLogger::new(tool_name).unwrap();

        // 需要先调用 log_comparison 来设置当前测试
        let our_result = CommandResult::new("our stdout".to_string(), "".to_string(), 0);
        let system_result = CommandResult::new("system stdout".to_string(), "".to_string(), 0);
        let compare_result = make_compare_result(&our_result, &system_result);
        logger
            .log_comparison(
                "test_filtered",
                &[],
                &our_result,
                &system_result,
                &compare_result,
            )
            .unwrap();

        logger
            .log_filtered_output("重构版本", "original 123", "original <NUM>")
            .unwrap();
        logger.finish().unwrap();

        let content = fs::read_to_string(logger.path()).unwrap();
        assert!(content.contains("过滤前输出"));
        assert!(content.contains("过滤后输出"));
        assert!(content.contains("original 123"));
        assert!(content.contains("original <NUM>"));

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_log_diff() {
        let tool_name = "test_log_diff";
        cleanup_test_log(tool_name);

        let mut logger = TestLogger::new(tool_name).unwrap();

        // 需要先调用 log_comparison 来设置当前测试
        let our_result = CommandResult::new("our stdout".to_string(), "".to_string(), 0);
        let system_result = CommandResult::new("system stdout".to_string(), "".to_string(), 0);
        let compare_result = make_compare_result(&our_result, &system_result);
        logger
            .log_comparison(
                "test_diff",
                &[],
                &our_result,
                &system_result,
                &compare_result,
            )
            .unwrap();

        logger
            .log_diff("line1\nline2\nline3", "line1\nmodified\nline3")
            .unwrap();
        logger.finish().unwrap();

        let content = fs::read_to_string(logger.path()).unwrap();
        assert!(content.contains("差异报告"));
        assert!(content.contains("-line2"));
        assert!(content.contains("+modified"));

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_drop_auto_finish() {
        let tool_name = "test_drop_finish";
        cleanup_test_log(tool_name);

        // 创建 logger 但不显式调用 finish
        {
            let mut logger = TestLogger::new(tool_name).unwrap();
            let our_result = CommandResult::new("drop test stdout".to_string(), "".to_string(), 0);
            let system_result =
                CommandResult::new("drop test system stdout".to_string(), "".to_string(), 0);
            let compare_result = make_compare_result(&our_result, &system_result);
            logger
                .log_comparison(
                    "test_drop",
                    &[],
                    &our_result,
                    &system_result,
                    &compare_result,
                )
                .unwrap();
            // 不调用 finish，让 Drop 自动处理
        }

        // 读取文件内容，应该包含测试内容（由 Drop 自动保存）
        let content =
            fs::read_to_string(format!("target/compat-logs/{}_compat.log", tool_name)).unwrap();
        assert!(content.contains("test_drop"), "Drop 应该自动保存测试内容");
        assert!(
            content.contains("drop test stdout"),
            "Drop 应该自动保存测试输出"
        );

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_log_dynamic_comparison() {
        use crate::{DynamicCommandResult, DynamicCompareResult, IterationComparison};
        use std::time::Duration;

        let tool_name = "test_log_dynamic";
        cleanup_test_log(tool_name);

        let mut logger = TestLogger::new(tool_name).unwrap();

        // 创建动态命令结果
        let mut our_result = DynamicCommandResult::new();
        our_result.add_iteration("raw1".to_string(), "parsed1".to_string());
        our_result.add_iteration("raw2".to_string(), "parsed2".to_string());
        our_result.exit_code = Some(0);
        our_result.total_duration = Duration::from_secs(2);

        let mut system_result = DynamicCommandResult::new();
        system_result.add_iteration("raw1".to_string(), "parsed1".to_string());
        system_result.add_iteration("raw2".to_string(), "parsed2".to_string());
        system_result.exit_code = Some(0);
        system_result.total_duration = Duration::from_secs(2);

        // 创建比较结果
        let comparisons = vec![
            IterationComparison::new(0, true, "parsed1".to_string(), "parsed1".to_string()),
            IterationComparison::new(1, true, "parsed2".to_string(), "parsed2".to_string()),
        ];
        let compare_result = DynamicCompareResult::new(&our_result, &system_result, comparisons);

        logger
            .log_dynamic_comparison(
                "test_dynamic",
                &["-n", "2"],
                &our_result,
                &system_result,
                &compare_result,
            )
            .unwrap();
        logger.finish().unwrap();

        let content = fs::read_to_string(logger.path()).unwrap();
        assert!(content.contains("动态命令测试: test_dynamic"));
        assert!(content.contains("参数:"));
        assert!(content.contains("重构版本输出"));
        assert!(content.contains("原生版本输出"));
        assert!(content.contains("对比结果"));
        assert!(content.contains("迭代次数:"));
        assert!(content.contains("退出码:"));
        assert!(content.contains("匹配的迭代:"));

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_log_dynamic_comparison_with_mismatches() {
        use crate::{DynamicCommandResult, DynamicCompareResult, IterationComparison};
        use std::time::Duration;

        let tool_name = "test_log_dynamic_mismatch";
        cleanup_test_log(tool_name);

        let mut logger = TestLogger::new(tool_name).unwrap();

        // 创建动态命令结果
        let mut our_result = DynamicCommandResult::new();
        our_result.add_iteration("raw1".to_string(), "parsed1".to_string());
        our_result.add_iteration("raw2".to_string(), "parsed2_different".to_string());
        our_result.exit_code = Some(0);
        our_result.total_duration = Duration::from_secs(2);

        let mut system_result = DynamicCommandResult::new();
        system_result.add_iteration("raw1".to_string(), "parsed1".to_string());
        system_result.add_iteration("raw2".to_string(), "parsed2".to_string());
        system_result.exit_code = Some(0);
        system_result.total_duration = Duration::from_secs(2);

        // 创建比较结果（第二次迭代不匹配）
        let comparisons = vec![
            IterationComparison::new(0, true, "parsed1".to_string(), "parsed1".to_string()),
            IterationComparison::new(
                1,
                false,
                "parsed2_different".to_string(),
                "parsed2".to_string(),
            ),
        ];
        let compare_result = DynamicCompareResult::new(&our_result, &system_result, comparisons);

        logger
            .log_dynamic_comparison(
                "test_dynamic_mismatch",
                &["-n", "2"],
                &our_result,
                &system_result,
                &compare_result,
            )
            .unwrap();
        logger.finish().unwrap();

        let content = fs::read_to_string(logger.path()).unwrap();
        assert!(content.contains("不匹配的迭代"));
        assert!(content.contains("迭代 1 不匹配"));
        assert!(content.contains("parsed2_different"));
        assert!(content.contains("parsed2"));
        assert!(content.contains("差异报告"));

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_log_dynamic_comparison_iteration_count_mismatch() {
        use crate::{DynamicCommandResult, DynamicCompareResult, IterationComparison};
        use std::time::Duration;

        let tool_name = "test_log_dynamic_count";
        cleanup_test_log(tool_name);

        let mut logger = TestLogger::new(tool_name).unwrap();

        // 创建动态命令结果（不同的迭代次数）
        let mut our_result = DynamicCommandResult::new();
        our_result.add_iteration("raw1".to_string(), "parsed1".to_string());
        our_result.add_iteration("raw2".to_string(), "parsed2".to_string());
        our_result.add_iteration("raw3".to_string(), "parsed3".to_string());
        our_result.exit_code = Some(0);
        our_result.total_duration = Duration::from_secs(3);

        let mut system_result = DynamicCommandResult::new();
        system_result.add_iteration("raw1".to_string(), "parsed1".to_string());
        system_result.add_iteration("raw2".to_string(), "parsed2".to_string());
        system_result.exit_code = Some(0);
        system_result.total_duration = Duration::from_secs(2);

        // 创建比较结果
        let comparisons = vec![
            IterationComparison::new(0, true, "parsed1".to_string(), "parsed1".to_string()),
            IterationComparison::new(1, true, "parsed2".to_string(), "parsed2".to_string()),
        ];
        let compare_result = DynamicCompareResult::new(&our_result, &system_result, comparisons);

        logger
            .log_dynamic_comparison(
                "test_dynamic_count",
                &["-n", "3"],
                &our_result,
                &system_result,
                &compare_result,
            )
            .unwrap();
        logger.finish().unwrap();

        let content = fs::read_to_string(logger.path()).unwrap();
        assert!(content.contains("迭代次数:"));
        assert!(content.contains("我们=3"));
        assert!(content.contains("系统=2"));
        assert!(content.contains("✗ 不匹配") || content.contains("不匹配"));

        cleanup_test_log(tool_name);
    }
}
