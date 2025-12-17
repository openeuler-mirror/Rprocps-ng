//! 测试日志记录器
//!
//! 为每个工具创建单独的日志文件，记录兼容性测试的详细信息。
//! 每次测试运行时覆盖旧日志文件，只保留最新内容。

use crate::{CommandResult, CompareResult};
use chrono::Local;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

/// 测试日志记录器
///
/// 为每个工具创建单独的日志文件，记录兼容性测试的详细信息。
/// 日志文件路径: `target/compat-logs/{tool_name}_compat.log`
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
    /// 日志文件
    file: File,
    /// 日志文件路径
    path: PathBuf,
    /// 工具名称
    tool_name: String,
}

impl TestLogger {
    /// 创建新的日志记录器
    ///
    /// 日志文件路径: `target/compat-logs/{tool_name}_compat.log`
    /// 如果日志文件已存在，将被覆盖。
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

        // 创建或覆盖日志文件
        let file = File::create(&path)?;

        Ok(Self {
            file,
            path,
            tool_name: tool_name.to_string(),
        })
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
        let separator = "=".repeat(80);

        writeln!(self.file, "{}", separator)?;
        writeln!(self.file, "测试: {}", test_name)?;
        writeln!(self.file, "参数: {:?}", args)?;
        writeln!(self.file, "时间: {}", timestamp)?;
        writeln!(self.file, "{}", separator)?;
        writeln!(self.file)?;

        // 记录重构版本输出
        writeln!(self.file, "--- 重构版本输出 ---")?;
        writeln!(self.file, "退出码: {}", our_result.exit_code)?;
        writeln!(self.file, "标准输出:")?;
        writeln!(self.file, "{}", our_result.stdout)?;
        if !our_result.stderr.is_empty() {
            writeln!(self.file, "标准错误:")?;
            writeln!(self.file, "{}", our_result.stderr)?;
        }
        writeln!(self.file)?;

        // 记录原生版本输出
        writeln!(self.file, "--- 原生版本输出 ---")?;
        writeln!(self.file, "退出码: {}", system_result.exit_code)?;
        writeln!(self.file, "标准输出:")?;
        writeln!(self.file, "{}", system_result.stdout)?;
        if !system_result.stderr.is_empty() {
            writeln!(self.file, "标准错误:")?;
            writeln!(self.file, "{}", system_result.stderr)?;
        }
        writeln!(self.file)?;

        // 记录对比结果
        writeln!(self.file, "--- 对比结果 ---")?;
        for result in &compare_result.results {
            let status = if result.matched {
                "✓ 匹配"
            } else {
                "✗ 不匹配"
            };
            writeln!(self.file, "{}: {}", result.mode, status)?;
            if let Some(ref diff) = result.diff {
                writeln!(self.file, "  差异: {}", diff)?;
            }
        }
        writeln!(self.file)?;

        self.file.flush()?;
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
        writeln!(self.file, "--- 过滤前输出（{}）---", label)?;
        writeln!(self.file, "{}", original)?;
        writeln!(self.file)?;
        writeln!(self.file, "--- 过滤后输出（{}）---", label)?;
        writeln!(self.file, "{}", filtered)?;
        writeln!(self.file)?;

        self.file.flush()?;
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
        writeln!(self.file, "--- 差异报告 ---")?;
        writeln!(self.file, "--- 重构版本")?;
        writeln!(self.file, "+++ 原生版本")?;
        writeln!(self.file)?;

        let our_lines: Vec<&str> = our_output.lines().collect();
        let system_lines: Vec<&str> = system_output.lines().collect();

        let max_lines = our_lines.len().max(system_lines.len());

        for i in 0..max_lines {
            let our_line = our_lines.get(i).copied().unwrap_or("");
            let system_line = system_lines.get(i).copied().unwrap_or("");

            if our_line != system_line {
                if i < our_lines.len() {
                    writeln!(self.file, "-{}", our_line)?;
                }
                if i < system_lines.len() {
                    writeln!(self.file, "+{}", system_line)?;
                }
            } else {
                writeln!(self.file, " {}", our_line)?;
            }
        }

        writeln!(self.file)?;
        self.file.flush()?;
        Ok(())
    }

    /// 写入原始内容到日志
    pub fn write(&mut self, content: &str) -> io::Result<()> {
        write!(self.file, "{}", content)?;
        self.file.flush()?;
        Ok(())
    }

    /// 写入一行内容到日志
    pub fn writeln(&mut self, content: &str) -> io::Result<()> {
        writeln!(self.file, "{}", content)?;
        self.file.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CompareMode, SingleCompareResult};
    use std::fs;

    fn cleanup_test_log(tool_name: &str) {
        let path = PathBuf::from(format!("target/compat-logs/{}_compat.log", tool_name));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn test_logger_new() {
        let tool_name = "test_logger_new";
        cleanup_test_log(tool_name);

        let logger = TestLogger::new(tool_name).unwrap();
        assert_eq!(logger.tool_name(), tool_name);
        assert!(logger.path().exists());

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_logger_overwrites_file() {
        let tool_name = "test_logger_overwrite";
        cleanup_test_log(tool_name);

        // 创建第一个 logger 并写入内容
        {
            let mut logger = TestLogger::new(tool_name).unwrap();
            logger.writeln("first content").unwrap();
        }

        // 创建第二个 logger，应该覆盖文件
        {
            let mut logger = TestLogger::new(tool_name).unwrap();
            logger.writeln("second content").unwrap();
        }

        // 读取文件内容，应该只有第二次写入的内容
        let content =
            fs::read_to_string(format!("target/compat-logs/{}_compat.log", tool_name)).unwrap();
        assert!(content.contains("second content"));
        assert!(!content.contains("first content"));

        cleanup_test_log(tool_name);
    }

    #[test]
    fn test_log_comparison() {
        let tool_name = "test_log_comparison";
        cleanup_test_log(tool_name);

        let mut logger = TestLogger::new(tool_name).unwrap();

        let our_result = CommandResult::new("our stdout".to_string(), "".to_string(), 0);
        let system_result = CommandResult::new("system stdout".to_string(), "".to_string(), 0);

        let mut compare_result = CompareResult::new();
        compare_result.add(SingleCompareResult::success(
            CompareMode::ExitCode,
            "0".to_string(),
            "0".to_string(),
        ));

        logger
            .log_comparison(
                "test_example",
                &["-s", "-h"],
                &our_result,
                &system_result,
                &compare_result,
            )
            .unwrap();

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

        logger
            .log_filtered_output("重构版本", "original 123", "original <NUM>")
            .unwrap();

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

        logger
            .log_diff("line1\nline2\nline3", "line1\nmodified\nline3")
            .unwrap();

        let content = fs::read_to_string(logger.path()).unwrap();
        assert!(content.contains("差异报告"));
        assert!(content.contains("-line2"));
        assert!(content.contains("+modified"));

        cleanup_test_log(tool_name);
    }
}
