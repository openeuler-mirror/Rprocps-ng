//! 测试公共模块
//!
//! 提供 w 兼容性测试所需的共享工具和辅助函数

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Mutex;

/// 日志配置
#[derive(Debug, Clone)]
pub struct LogConfig {
    /// 日志根目录
    pub log_dir: PathBuf,
    /// 工具名称（用于子目录）
    pub tool_name: String,
    /// 最大保留日志文件数量
    pub max_log_files: usize,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            log_dir: PathBuf::from("target/test-logs"),
            tool_name: "w".to_string(),
            max_log_files: 10,
        }
    }
}

impl LogConfig {
    /// 创建新的日志配置
    pub fn new(tool_name: &str) -> Self {
        Self {
            tool_name: tool_name.to_string(),
            ..Default::default()
        }
    }

    /// 获取工具的日志目录路径
    pub fn tool_log_dir(&self) -> PathBuf {
        self.log_dir.join(&self.tool_name)
    }

    /// 创建日志目录（如果不存在）
    pub fn ensure_log_dir(&self) -> std::io::Result<()> {
        fs::create_dir_all(self.tool_log_dir())
    }


    /// 生成带时间戳的日志文件名
    pub fn generate_log_filename(&self) -> String {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        format!("{}_compat_test_{}.log", self.tool_name, timestamp)
    }

    /// 获取日志文件完整路径
    pub fn log_file_path(&self) -> PathBuf {
        self.tool_log_dir().join(self.generate_log_filename())
    }

    /// 清理旧日志文件，保留最新的 max_log_files 个
    pub fn cleanup_old_logs(&self) -> std::io::Result<()> {
        let log_dir = self.tool_log_dir();
        if !log_dir.exists() {
            return Ok(());
        }

        let mut log_files: Vec<_> = fs::read_dir(&log_dir)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().extension().map_or(false, |ext| ext == "log"))
            .collect();

        if log_files.len() <= self.max_log_files {
            return Ok(());
        }

        log_files.sort_by(|a, b| {
            let time_a = a.metadata().and_then(|m| m.modified()).ok();
            let time_b = b.metadata().and_then(|m| m.modified()).ok();
            time_b.cmp(&time_a)
        });

        for entry in log_files.iter().skip(self.max_log_files) {
            let _ = fs::remove_file(entry.path());
        }

        Ok(())
    }
}

/// 日志管理器
pub struct LogManager {
    config: LogConfig,
    file: Option<File>,
}

impl LogManager {
    /// 创建新的日志管理器
    pub fn new(config: LogConfig) -> Self {
        Self { config, file: None }
    }

    /// 初始化日志文件
    pub fn init(&mut self) -> std::io::Result<()> {
        self.config.ensure_log_dir()?;
        self.config.cleanup_old_logs()?;

        let log_path = self.config.log_file_path();
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)?;

        self.file = Some(file);
        self.write_header(&log_path)?;

        eprintln!("兼容性测试日志文件: {}", log_path.display());

        Ok(())
    }

    /// 写入日志头
    fn write_header(&mut self, log_path: &PathBuf) -> std::io::Result<()> {
        if let Some(ref mut file) = self.file {
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            writeln!(file, "{}", "=".repeat(80))?;
            writeln!(file, "{} 兼容性测试日志", self.config.tool_name)?;
            writeln!(file, "时间戳: {}", timestamp)?;
            writeln!(file, "日志文件: {}", log_path.display())?;
            writeln!(
                file,
                "工作目录: {}",
                std::env::current_dir().unwrap().display()
            )?;
            writeln!(file, "{}", "=".repeat(80))?;
            writeln!(file)?;
            file.flush()?;
        }
        Ok(())
    }

    /// 获取日志文件句柄的克隆
    pub fn get_file(&self) -> std::io::Result<File> {
        self.file
            .as_ref()
            .ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::NotFound, "Log file not initialized")
            })?
            .try_clone()
    }
}

/// 全局日志管理器
static LOG_MANAGER: Mutex<Option<LogManager>> = Mutex::new(None);

/// 获取或创建日志文件
fn get_log_file() -> std::io::Result<File> {
    let mut manager = LOG_MANAGER.lock().unwrap();

    if manager.is_none() {
        let project_root = std::env::var("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut current = std::env::current_dir().unwrap();
                while !current.join("Cargo.toml").exists() && current.parent().is_some() {
                    current = current.parent().unwrap().to_path_buf();
                }
                current
            });

        let config = LogConfig {
            log_dir: project_root.join("target").join("test-logs"),
            tool_name: "w".to_string(),
            max_log_files: 10,
        };

        let mut log_manager = LogManager::new(config);
        log_manager.init()?;
        *manager = Some(log_manager);
    }

    manager.as_ref().unwrap().get_file()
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

    /// 检查命令是否成功
    pub fn is_success(&self) -> bool {
        self.exit_code == 0
    }

    /// 检查命令是否失败
    pub fn is_failure(&self) -> bool {
        self.exit_code != 0
    }

    /// 获取合并的输出（stdout + stderr）
    #[allow(dead_code)]
    pub fn combined_output(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

/// 运行 w 命令
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果
#[allow(dead_code)]
pub fn run_w_command(args: &[&str]) -> CommandResult {
    let w_bin = std::env::var("CARGO_BIN_EXE_w").unwrap_or_else(|_| {
        let mut path = std::env::current_exe().expect("Failed to get current executable path");
        path.pop();
        if path.ends_with("deps") {
            path.pop();
        }
        path.push("w");
        path.to_string_lossy().to_string()
    });

    let output = Command::new(&w_bin)
        .args(args)
        .output()
        .expect("Failed to execute w command");

    CommandResult::from_output(output)
}

/// 运行系统原生 w 命令（用于兼容性测试）
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果，如果系统没有 w 命令则返回 None
#[allow(dead_code)]
pub fn run_system_w_command(args: &[&str]) -> Option<CommandResult> {
    let w_paths = [
        "/usr/bin/w",
        "/bin/w",
        "w",
    ];

    for w_path in &w_paths {
        if let Ok(output) = Command::new(w_path)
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

/// 检查是否有系统 w 命令可用
///
/// # 返回值
///
/// 如果系统有 w 命令返回 true，否则返回 false
#[allow(dead_code)]
pub fn has_system_w() -> bool {
    let w_paths = ["/usr/bin/w", "/bin/w"];

    for w_path in &w_paths {
        if Command::new(w_path)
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


/// 比较两个字符串的差异
#[allow(dead_code)]
pub fn compare_strings(s1: &str, s2: &str) -> Vec<String> {
    let mut differences = Vec::new();

    if s1.len() != s2.len() {
        differences.push(format!("长度不同: {} vs {}", s1.len(), s2.len()));
    }

    let lines1: Vec<&str> = s1.lines().collect();
    let lines2: Vec<&str> = s2.lines().collect();

    if lines1.len() != lines2.len() {
        differences.push(format!("行数不同: {} vs {}", lines1.len(), lines2.len()));
    }

    let max_lines = lines1.len().max(lines2.len());
    for i in 0..max_lines {
        let line1 = lines1.get(i).unwrap_or(&"");
        let line2 = lines2.get(i).unwrap_or(&"");

        if line1 != line2 {
            differences.push(format!("第 {} 行不同:", i + 1));
            differences.push(format!("  重构版本: {:?}", line1));
            differences.push(format!("  原生版本: {:?}", line2));

            if line1.len() != line2.len() {
                differences.push(format!("  长度: {} vs {}", line1.len(), line2.len()));
            }
        }
    }

    differences
}

/// 记录测试命令和结果
#[allow(dead_code)]
pub fn log_test_comparison(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    if let Ok(mut file) = get_log_file() {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let _ = writeln!(file, "--- 测试: {} ---", test_name);
        let _ = writeln!(file, "时间戳: {}", timestamp);
        let _ = writeln!(file);

        let _ = writeln!(file, "命令参数: w {}", args.join(" "));
        let _ = writeln!(file);

        let _ = writeln!(file, "【重构版本】");
        let _ = writeln!(file, "退出码: {}", our_result.exit_code);
        if !our_result.stdout.is_empty() {
            let _ = writeln!(
                file,
                "标准输出 ({} 字节, {} 行):",
                our_result.stdout.len(),
                our_result.stdout.lines().count()
            );
            let _ = writeln!(file, "{}", our_result.stdout);
        } else {
            let _ = writeln!(file, "标准输出: (空)");
        }
        if !our_result.stderr.is_empty() {
            let _ = writeln!(
                file,
                "标准错误 ({} 字节, {} 行):",
                our_result.stderr.len(),
                our_result.stderr.lines().count()
            );
            let _ = writeln!(file, "{}", our_result.stderr);
        } else {
            let _ = writeln!(file, "标准错误: (空)");
        }
        let _ = writeln!(file);

        let _ = writeln!(file, "【原生版本】");
        let _ = writeln!(file, "退出码: {}", system_result.exit_code);
        if !system_result.stdout.is_empty() {
            let _ = writeln!(
                file,
                "标准输出 ({} 字节, {} 行):",
                system_result.stdout.len(),
                system_result.stdout.lines().count()
            );
            let _ = writeln!(file, "{}", system_result.stdout);
        } else {
            let _ = writeln!(file, "标准输出: (空)");
        }
        if !system_result.stderr.is_empty() {
            let _ = writeln!(
                file,
                "标准错误 ({} 字节, {} 行):",
                system_result.stderr.len(),
                system_result.stderr.lines().count()
            );
            let _ = writeln!(file, "{}", system_result.stderr);
        } else {
            let _ = writeln!(file, "标准错误: (空)");
        }
        let _ = writeln!(file);

        let _ = writeln!(file, "【比较结果】");
        let exit_code_match = our_result.exit_code == system_result.exit_code;
        let _ = writeln!(
            file,
            "退出码匹配: {}",
            if exit_code_match { "✓" } else { "✗" }
        );

        let stdout_match = our_result.stdout == system_result.stdout;
        let _ = writeln!(
            file,
            "标准输出匹配: {}",
            if stdout_match { "✓" } else { "✗" }
        );
        if !stdout_match {
            let _ = writeln!(file, "标准输出差异:");
            let diffs = compare_strings(&our_result.stdout, &system_result.stdout);
            for diff in diffs {
                let _ = writeln!(file, "  {}", diff);
            }
        }

        let stderr_match = our_result.stderr == system_result.stderr;
        let _ = writeln!(
            file,
            "标准错误匹配: {}",
            if stderr_match { "✓" } else { "✗" }
        );
        if !stderr_match {
            let _ = writeln!(file, "标准错误差异:");
            let diffs = compare_strings(&our_result.stderr, &system_result.stderr);
            for diff in diffs {
                let _ = writeln!(file, "  {}", diff);
            }
        }

        let _ = writeln!(file, "{}", "=".repeat(80));
        let _ = writeln!(file);

        let _ = file.flush();
    }
}


/// 断言输出包含指定字符串
#[track_caller]
#[allow(dead_code)]
pub fn assert_output_contains(output: &str, expected: &str, message: &str) {
    assert!(
        output.contains(expected),
        "{message}\nExpected output to contain: '{expected}'\nActual output: '{output}'"
    );
}

/// 断言输出不包含指定字符串
#[track_caller]
#[allow(dead_code)]
pub fn assert_output_not_contains(output: &str, unexpected: &str, message: &str) {
    assert!(
        !output.contains(unexpected),
        "{message}\nExpected output NOT to contain: '{unexpected}'\nActual output: '{output}'"
    );
}

/// 断言退出码
#[track_caller]
#[allow(dead_code)]
pub fn assert_exit_code(actual: i32, expected: i32, message: &str) {
    assert_eq!(
        actual, expected,
        "{message}\nExpected exit code: {expected}\nActual exit code: {actual}"
    );
}

/// 断言命令成功
#[track_caller]
#[allow(dead_code)]
pub fn assert_success(result: &CommandResult, message: &str) {
    assert!(
        result.is_success(),
        "{}\nCommand failed with exit code: {}\nStderr: {}",
        message,
        result.exit_code,
        result.stderr
    );
}

/// 断言命令失败
#[track_caller]
#[allow(dead_code)]
pub fn assert_failure(result: &CommandResult, message: &str) {
    assert!(
        result.is_failure(),
        "{}\nCommand succeeded unexpectedly\nStdout: {}",
        message,
        result.stdout
    );
}

/// 兼容性比较结果
#[derive(Debug)]
pub struct CompatibilityResult {
    /// 退出码是否匹配
    pub exit_code_match: bool,
    /// 标准输出是否匹配
    pub stdout_match: bool,
    /// 标准错误是否匹配
    pub stderr_match: bool,
    /// 退出码差异描述
    pub exit_code_diff: Option<String>,
    /// 标准输出差异列表
    pub stdout_diffs: Vec<String>,
    /// 标准错误差异列表
    pub stderr_diffs: Vec<String>,
}

impl CompatibilityResult {
    /// 检查是否完全兼容
    pub fn is_compatible(&self) -> bool {
        self.exit_code_match && self.stdout_match && self.stderr_match
    }

    /// 生成详细的错误消息
    pub fn error_message(&self, test_name: &str, args: &[&str]) -> String {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: w {}\n", args.join(" ")));
        msg.push('\n');

        if !self.exit_code_match {
            msg.push_str("【退出码不匹配】\n");
            if let Some(ref diff) = self.exit_code_diff {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        if !self.stdout_match {
            msg.push_str("【标准输出不匹配】\n");
            for diff in &self.stdout_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        if !self.stderr_match {
            msg.push_str("【标准错误不匹配】\n");
            for diff in &self.stderr_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        msg
    }
}

/// 比较两个命令结果的兼容性
#[allow(dead_code)]
pub fn compare_results(
    our_result: &CommandResult,
    system_result: &CommandResult,
) -> CompatibilityResult {
    let exit_code_match = our_result.exit_code == system_result.exit_code;
    let exit_code_diff = if !exit_code_match {
        Some(format!(
            "重构版本: {}, 原生版本: {}",
            our_result.exit_code, system_result.exit_code
        ))
    } else {
        None
    };

    let stdout_match = our_result.stdout == system_result.stdout;
    let stdout_diffs = if !stdout_match {
        compare_strings(&our_result.stdout, &system_result.stdout)
    } else {
        Vec::new()
    };

    let stderr_match = our_result.stderr == system_result.stderr;
    let stderr_diffs = if !stderr_match {
        compare_strings(&our_result.stderr, &system_result.stderr)
    } else {
        Vec::new()
    };

    CompatibilityResult {
        exit_code_match,
        stdout_match,
        stderr_match,
        exit_code_diff,
        stdout_diffs,
        stderr_diffs,
    }
}


/// 断言两个命令结果兼容，并记录日志
#[track_caller]
#[allow(dead_code)]
pub fn assert_results_compatible_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    log_test_comparison(test_name, args, our_result, system_result);

    let compat_result = compare_results(our_result, system_result);

    if !compat_result.is_compatible() {
        let error_msg = compat_result.error_message(test_name, args);
        panic!("{}", error_msg);
    }
}

/// 断言两个命令结果兼容（仅比较退出码和 stdout），并记录日志
#[track_caller]
#[allow(dead_code)]
pub fn assert_results_compatible_stdout_only_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    log_test_comparison(test_name, args, our_result, system_result);

    let compat_result = compare_results(our_result, system_result);

    if !compat_result.exit_code_match || !compat_result.stdout_match {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: w {}\n", args.join(" ")));
        msg.push('\n');

        if !compat_result.exit_code_match {
            msg.push_str("【退出码不匹配】\n");
            if let Some(ref diff) = compat_result.exit_code_diff {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        if !compat_result.stdout_match {
            msg.push_str("【标准输出不匹配】\n");
            for diff in &compat_result.stdout_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push('\n');
        }

        panic!("{}", msg);
    }
}

/// 断言两个命令结果兼容（仅比较退出码），并记录日志
#[track_caller]
#[allow(dead_code)]
pub fn assert_exit_code_compatible_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    log_test_comparison(test_name, args, our_result, system_result);

    if our_result.exit_code != system_result.exit_code {
        panic!(
            "兼容性测试失败: {}\n\
             命令参数: w {}\n\n\
             【退出码不匹配】\n\
             重构版本: {}\n\
             原生版本: {}\n",
            test_name,
            args.join(" "),
            our_result.exit_code,
            system_result.exit_code
        );
    }
}

/// 比较输出格式（忽略动态内容如时间、负载等）
///
/// 用于 w 命令的输出比较，因为某些字段（如当前时间、负载、空闲时间）
/// 在两次执行之间会有变化
#[allow(dead_code)]
pub fn compare_output_format(our_output: &str, system_output: &str) -> bool {
    let our_lines: Vec<&str> = our_output.lines().collect();
    let system_lines: Vec<&str> = system_output.lines().collect();

    // 行数应该相同
    if our_lines.len() != system_lines.len() {
        return false;
    }

    // 跳过第一行（标题行，包含动态时间和负载信息）
    // 比较列标题行和会话行的格式
    for (i, (our_line, system_line)) in our_lines.iter().zip(system_lines.iter()).enumerate() {
        if i == 0 {
            // 标题行：只检查是否包含关键字
            let has_up = our_line.contains("up") && system_line.contains("up");
            let has_users = (our_line.contains("user") || our_line.contains("users"))
                && (system_line.contains("user") || system_line.contains("users"));
            let has_load = our_line.contains("load average") && system_line.contains("load average");
            if !(has_up && has_users && has_load) {
                return false;
            }
        } else if i == 1 {
            // 列标题行：应该完全匹配（或至少包含相同的列名）
            let our_cols: Vec<&str> = our_line.split_whitespace().collect();
            let system_cols: Vec<&str> = system_line.split_whitespace().collect();
            if our_cols != system_cols {
                return false;
            }
        } else {
            // 会话行：比较列数
            let our_cols: Vec<&str> = our_line.split_whitespace().collect();
            let system_cols: Vec<&str> = system_line.split_whitespace().collect();
            if our_cols.len() != system_cols.len() {
                return false;
            }
        }
    }

    true
}

/// 提取输出中的列标题
#[allow(dead_code)]
pub fn extract_column_headers(output: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = output.lines().collect();
    if lines.len() < 2 {
        return None;
    }

    // 列标题通常在第二行（第一行是系统信息标题）
    let header_line = lines[1];
    let headers: Vec<String> = header_line
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    if headers.is_empty() {
        None
    } else {
        Some(headers)
    }
}

/// 提取输出中的用户会话数
///
/// 注意：当 has_header=false 时，输出不包含任何标题行（包括列标题行），
/// 直接输出会话数据。这与系统 w -h 的行为一致。
#[allow(dead_code)]
pub fn count_sessions(output: &str, has_header: bool) -> usize {
    let lines: Vec<&str> = output.lines().collect();
    // 当 has_header=true 时，跳过系统信息行和列标题行（共 2 行）
    // 当 has_header=false 时，不跳过任何行（直接是会话数据）
    let skip_count = if has_header { 2 } else { 0 };

    if lines.len() > skip_count {
        lines.len() - skip_count
    } else {
        0
    }
}

/// 兼容性测试宏
#[macro_export]
macro_rules! compat_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            if !$crate::common::has_system_w() {
                eprintln!("跳过兼容性测试：系统没有 w 命令");
                return;
            }
            $test_fn();
        }
    };
}

/// 基础测试宏
#[macro_export]
macro_rules! basic_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            $test_fn();
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_result_is_success() {
        let result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 0,
        };
        assert!(result.is_success());
        assert!(!result.is_failure());
    }

    #[test]
    fn test_command_result_is_failure() {
        let result = CommandResult {
            stdout: String::new(),
            stderr: String::new(),
            exit_code: 1,
        };
        assert!(!result.is_success());
        assert!(result.is_failure());
    }

    #[test]
    fn test_command_result_combined_output() {
        let result = CommandResult {
            stdout: "stdout content\n".to_string(),
            stderr: "stderr content\n".to_string(),
            exit_code: 0,
        };
        assert_eq!(result.combined_output(), "stdout content\nstderr content\n");
    }

    #[test]
    fn test_compare_strings_identical() {
        let diffs = compare_strings("hello\nworld", "hello\nworld");
        assert!(diffs.is_empty());
    }

    #[test]
    fn test_compare_strings_different_lines() {
        let diffs = compare_strings("hello\nworld", "hello\nearth");
        assert!(!diffs.is_empty());
        assert!(diffs.iter().any(|d| d.contains("第 2 行不同")));
    }

    #[test]
    fn test_compare_strings_different_line_count() {
        let diffs = compare_strings("hello\nworld", "hello");
        assert!(!diffs.is_empty());
        assert!(diffs.iter().any(|d| d.contains("行数不同")));
    }

    #[test]
    fn test_compatibility_result_is_compatible() {
        let result = CompatibilityResult {
            exit_code_match: true,
            stdout_match: true,
            stderr_match: true,
            exit_code_diff: None,
            stdout_diffs: Vec::new(),
            stderr_diffs: Vec::new(),
        };
        assert!(result.is_compatible());
    }

    #[test]
    fn test_compatibility_result_not_compatible() {
        let result = CompatibilityResult {
            exit_code_match: false,
            stdout_match: true,
            stderr_match: true,
            exit_code_diff: Some("0 vs 1".to_string()),
            stdout_diffs: Vec::new(),
            stderr_diffs: Vec::new(),
        };
        assert!(!result.is_compatible());
    }

    #[test]
    fn test_extract_column_headers() {
        let output = " 10:00:00 up 1 day, 2:30, 1 user, load average: 0.00, 0.00, 0.00\n\
                      USER     TTY      FROM             LOGIN@   IDLE   JCPU   PCPU WHAT\n\
                      testuser pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash";
        let headers = extract_column_headers(output);
        assert!(headers.is_some());
        let headers = headers.unwrap();
        assert!(headers.contains(&"USER".to_string()));
        assert!(headers.contains(&"TTY".to_string()));
        assert!(headers.contains(&"WHAT".to_string()));
    }

    #[test]
    fn test_count_sessions() {
        let output = " 10:00:00 up 1 day, 2:30, 2 users, load average: 0.00, 0.00, 0.00\n\
                      USER     TTY      FROM             LOGIN@   IDLE   JCPU   PCPU WHAT\n\
                      user1    pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash\n\
                      user2    pts/1    192.168.1.2      09:30    0:30   0.20s  0.10s vim";
        assert_eq!(count_sessions(output, true), 2);
    }

    #[test]
    fn test_count_sessions_no_header() {
        // 当 has_header=false 时，输出不包含任何标题行（包括列标题行），
        // 直接输出会话数据。这与系统 w -h 的行为一致。
        let output = "user1    pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash";
        assert_eq!(count_sessions(output, false), 1);
    }

    #[test]
    fn test_log_config_default() {
        let config = LogConfig::default();
        assert_eq!(config.tool_name, "w");
        assert_eq!(config.max_log_files, 10);
    }

    #[test]
    fn test_log_config_tool_log_dir() {
        let config = LogConfig {
            log_dir: PathBuf::from("/tmp/logs"),
            tool_name: "w".to_string(),
            max_log_files: 10,
        };
        assert_eq!(config.tool_log_dir(), PathBuf::from("/tmp/logs/w"));
    }
}
