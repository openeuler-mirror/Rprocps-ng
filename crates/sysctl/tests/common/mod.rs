//! 测试公共模块
//!
//! 提供 sysctl 兼容性测试所需的共享工具和辅助函数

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
            tool_name: "sysctl".to_string(),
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

    /// 设置日志根目录
    #[allow(dead_code)]
    pub fn with_log_dir(mut self, dir: PathBuf) -> Self {
        self.log_dir = dir;
        self
    }

    /// 设置最大保留日志文件数量
    #[allow(dead_code)]
    pub fn with_max_log_files(mut self, max: usize) -> Self {
        self.max_log_files = max;
        self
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

        // 收集所有日志文件
        let mut log_files: Vec<_> = fs::read_dir(&log_dir)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().extension().map_or(false, |ext| ext == "log"))
            .collect();

        // 如果文件数量未超过限制，无需清理
        if log_files.len() <= self.max_log_files {
            return Ok(());
        }

        // 按修改时间排序（最新的在前）
        log_files.sort_by(|a, b| {
            let time_a = a.metadata().and_then(|m| m.modified()).ok();
            let time_b = b.metadata().and_then(|m| m.modified()).ok();
            time_b.cmp(&time_a)
        });

        // 删除超出限制的旧文件
        for entry in log_files.iter().skip(self.max_log_files) {
            let _ = fs::remove_file(entry.path());
        }

        Ok(())
    }

    /// 列出所有日志文件
    #[allow(dead_code)]
    pub fn list_log_files(&self) -> std::io::Result<Vec<PathBuf>> {
        let log_dir = self.tool_log_dir();
        if !log_dir.exists() {
            return Ok(Vec::new());
        }

        let mut files: Vec<_> = fs::read_dir(&log_dir)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().extension().map_or(false, |ext| ext == "log"))
            .map(|entry| entry.path())
            .collect();

        // 按修改时间排序（最新的在前）
        files.sort_by(|a, b| {
            let time_a = a.metadata().and_then(|m| m.modified()).ok();
            let time_b = b.metadata().and_then(|m| m.modified()).ok();
            time_b.cmp(&time_a)
        });

        Ok(files)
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
        // 确保日志目录存在
        self.config.ensure_log_dir()?;

        // 清理旧日志
        self.config.cleanup_old_logs()?;

        // 创建新的日志文件
        let log_path = self.config.log_file_path();
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)?;

        self.file = Some(file);

        // 写入日志头
        self.write_header(&log_path)?;

        // 打印日志文件位置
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

    /// 写入日志
    #[allow(dead_code)]
    pub fn write(&mut self, message: &str) -> std::io::Result<()> {
        if let Some(ref mut file) = self.file {
            writeln!(file, "{}", message)?;
            file.flush()?;
        }
        Ok(())
    }
}

/// 全局日志管理器
static LOG_MANAGER: Mutex<Option<LogManager>> = Mutex::new(None);

/// 获取或创建日志文件
fn get_log_file() -> std::io::Result<File> {
    let mut manager = LOG_MANAGER.lock().unwrap();

    if manager.is_none() {
        // 获取项目根目录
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
            tool_name: "sysctl".to_string(),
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

/// 运行 sysctl 命令
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果
#[allow(dead_code)]
pub fn run_sysctl_command(args: &[&str]) -> CommandResult {
    // 获取 sysctl 二进制文件路径
    let sysctl_bin = std::env::var("CARGO_BIN_EXE_sysctl").unwrap_or_else(|_| {
        // 如果环境变量不存在，尝试使用相对路径
        let mut path = std::env::current_exe().expect("Failed to get current executable path");
        path.pop(); // 移除测试可执行文件名
        if path.ends_with("deps") {
            path.pop(); // 移除 deps 目录
        }
        path.push("sysctl");
        path.to_string_lossy().to_string()
    });

    let output = Command::new(&sysctl_bin)
        .args(args)
        .output()
        .expect("Failed to execute sysctl command");

    CommandResult::from_output(output)
}

/// 运行系统原生 sysctl 命令（用于兼容性测试）
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果，如果系统没有 sysctl 命令则返回 None
#[allow(dead_code)]
pub fn run_system_sysctl_command(args: &[&str]) -> Option<CommandResult> {
    // 尝试多个路径查找系统 sysctl 命令
    let sysctl_paths = [
        "/usr/sbin/sysctl", // 大多数 Linux 发行版
        "/sbin/sysctl",     // 备选路径
        "sysctl",           // PATH 中查找
    ];

    for sysctl_path in &sysctl_paths {
        if let Ok(output) = Command::new(sysctl_path)
            .args(args)
            .env("LANG", "C") // 强制使用英文输出
            .env("LC_ALL", "C")
            .output()
        {
            return Some(CommandResult::from_output(output));
        }
    }

    None
}

/// 检查是否有系统 sysctl 命令可用
///
/// # 返回值
///
/// 如果系统有 sysctl 命令返回 true，否则返回 false
#[allow(dead_code)]
pub fn has_system_sysctl() -> bool {
    let sysctl_paths = ["/usr/sbin/sysctl", "/sbin/sysctl"];

    for sysctl_path in &sysctl_paths {
        if Command::new(sysctl_path)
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

    // 比较长度
    if s1.len() != s2.len() {
        differences.push(format!("长度不同: {} vs {}", s1.len(), s2.len()));
    }

    // 逐行比较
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

            // 字符级别的差异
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

        // 记录命令
        let _ = writeln!(file, "命令参数: sysctl {}", args.join(" "));
        let _ = writeln!(file);

        // 记录重构版本结果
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

        // 记录原生版本结果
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

        // 记录比较结果
        let _ = writeln!(file, "【比较结果】");
        let exit_code_match = our_result.exit_code == system_result.exit_code;
        let _ = writeln!(
            file,
            "退出码匹配: {}",
            if exit_code_match { "✓" } else { "✗" }
        );

        // 比较标准输出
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

        // 比较标准错误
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
        msg.push_str(&format!("命令参数: sysctl {}\n", args.join(" ")));
        msg.push_str("\n");

        if !self.exit_code_match {
            msg.push_str("【退出码不匹配】\n");
            if let Some(ref diff) = self.exit_code_diff {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push_str("\n");
        }

        if !self.stdout_match {
            msg.push_str("【标准输出不匹配】\n");
            for diff in &self.stdout_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push_str("\n");
        }

        if !self.stderr_match {
            msg.push_str("【标准错误不匹配】\n");
            for diff in &self.stderr_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push_str("\n");
        }

        msg
    }
}

/// 比较两个命令结果的兼容性
///
/// # 参数
///
/// * `our_result` - 重构版本的执行结果
/// * `system_result` - 系统原生版本的执行结果
///
/// # 返回值
///
/// 返回兼容性比较结果
#[allow(dead_code)]
pub fn compare_results(
    our_result: &CommandResult,
    system_result: &CommandResult,
) -> CompatibilityResult {
    // 比较退出码
    let exit_code_match = our_result.exit_code == system_result.exit_code;
    let exit_code_diff = if !exit_code_match {
        Some(format!(
            "重构版本: {}, 原生版本: {}",
            our_result.exit_code, system_result.exit_code
        ))
    } else {
        None
    };

    // 比较标准输出
    let stdout_match = our_result.stdout == system_result.stdout;
    let stdout_diffs = if !stdout_match {
        compare_strings(&our_result.stdout, &system_result.stdout)
    } else {
        Vec::new()
    };

    // 比较标准错误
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
///
/// 这个函数会：
/// 1. 调用日志记录函数记录测试比较信息
/// 2. 比较退出码
/// 3. 比较标准输出
/// 4. 比较标准错误
/// 5. 如果不兼容，提供详细的错误信息
///
/// # 参数
///
/// * `test_name` - 测试名称
/// * `args` - 命令行参数
/// * `our_result` - 重构版本的执行结果
/// * `system_result` - 系统原生版本的执行结果
///
/// # Panics
///
/// 如果两个结果不兼容，会 panic 并提供详细的错误信息
#[track_caller]
#[allow(dead_code)]
pub fn assert_results_compatible_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    // 1. 调用日志记录
    log_test_comparison(test_name, args, our_result, system_result);

    // 2-4. 比较退出码、stdout、stderr
    let compat_result = compare_results(our_result, system_result);

    // 5. 如果不兼容，提供详细的错误信息
    if !compat_result.is_compatible() {
        let error_msg = compat_result.error_message(test_name, args);
        panic!("{}", error_msg);
    }
}

/// 断言两个命令结果兼容（仅比较退出码和 stdout），并记录日志
///
/// 这个函数用于某些情况下 stderr 可能有细微差异但不影响功能的场景
///
/// # 参数
///
/// * `test_name` - 测试名称
/// * `args` - 命令行参数
/// * `our_result` - 重构版本的执行结果
/// * `system_result` - 系统原生版本的执行结果
///
/// # Panics
///
/// 如果退出码或 stdout 不兼容，会 panic 并提供详细的错误信息
#[track_caller]
#[allow(dead_code)]
pub fn assert_results_compatible_stdout_only_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    // 调用日志记录
    log_test_comparison(test_name, args, our_result, system_result);

    // 比较结果
    let compat_result = compare_results(our_result, system_result);

    // 只检查退出码和 stdout
    if !compat_result.exit_code_match || !compat_result.stdout_match {
        let mut msg = String::new();
        msg.push_str(&format!("兼容性测试失败: {}\n", test_name));
        msg.push_str(&format!("命令参数: sysctl {}\n", args.join(" ")));
        msg.push_str("\n");

        if !compat_result.exit_code_match {
            msg.push_str("【退出码不匹配】\n");
            if let Some(ref diff) = compat_result.exit_code_diff {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push_str("\n");
        }

        if !compat_result.stdout_match {
            msg.push_str("【标准输出不匹配】\n");
            for diff in &compat_result.stdout_diffs {
                msg.push_str(&format!("  {}\n", diff));
            }
            msg.push_str("\n");
        }

        panic!("{}", msg);
    }
}

/// 断言两个命令结果兼容（仅比较退出码），并记录日志
///
/// 这个函数用于某些情况下输出格式可能有差异但退出码应该一致的场景
///
/// # 参数
///
/// * `test_name` - 测试名称
/// * `args` - 命令行参数
/// * `our_result` - 重构版本的执行结果
/// * `system_result` - 系统原生版本的执行结果
///
/// # Panics
///
/// 如果退出码不兼容，会 panic 并提供详细的错误信息
#[track_caller]
#[allow(dead_code)]
pub fn assert_exit_code_compatible_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
) {
    // 调用日志记录
    log_test_comparison(test_name, args, our_result, system_result);

    // 只比较退出码
    if our_result.exit_code != system_result.exit_code {
        panic!(
            "兼容性测试失败: {}\n\
             命令参数: sysctl {}\n\n\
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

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
    fn test_command_result_from_output() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;

        // 创建一个模拟的 Output
        let output = Output {
            status: ExitStatus::from_raw(0),
            stdout: b"test output".to_vec(),
            stderr: b"test error".to_vec(),
        };

        let result = CommandResult::from_output(output);
        assert_eq!(result.stdout, "test output");
        assert_eq!(result.stderr, "test error");
        assert_eq!(result.exit_code, 0);
        assert!(result.is_success());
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
    fn test_run_system_sysctl_command_returns_result() {
        // 测试 run_system_sysctl_command 能够执行系统 sysctl 命令
        // 如果系统没有 sysctl 命令，则跳过测试
        if !has_system_sysctl() {
            eprintln!("Skipping test: system sysctl not available");
            return;
        }

        // 读取 kernel.hostname 参数（几乎所有 Linux 系统都有）
        let result = run_system_sysctl_command(&["kernel.hostname"]);
        assert!(
            result.is_some(),
            "run_system_sysctl_command should return Some when system sysctl is available"
        );

        let result = result.unwrap();
        assert!(
            result.is_success(),
            "Reading kernel.hostname should succeed"
        );
        assert!(
            result.stdout.contains("kernel.hostname"),
            "Output should contain 'kernel.hostname'"
        );
    }

    #[test]
    fn test_run_system_sysctl_command_with_invalid_param() {
        // 测试读取不存在的参数
        if !has_system_sysctl() {
            eprintln!("Skipping test: system sysctl not available");
            return;
        }

        let result = run_system_sysctl_command(&["nonexistent.parameter.xyz"]);
        assert!(
            result.is_some(),
            "run_system_sysctl_command should return Some even for invalid params"
        );

        let result = result.unwrap();
        assert!(
            result.is_failure(),
            "Reading nonexistent parameter should fail"
        );
    }

    #[test]
    fn test_has_system_sysctl() {
        // 测试 has_system_sysctl 函数
        // 这个测试只验证函数能正常执行，不验证具体返回值
        // 因为不同系统可能有或没有 sysctl 命令
        let has_sysctl = has_system_sysctl();
        eprintln!("System sysctl available: {}", has_sysctl);

        // 如果 has_system_sysctl 返回 true，则 run_system_sysctl_command 也应该能工作
        if has_sysctl {
            let result = run_system_sysctl_command(&["--version"]);
            assert!(
                result.is_some(),
                "If has_system_sysctl returns true, run_system_sysctl_command should work"
            );
        }
    }

    // LogConfig 测试

    #[test]
    fn test_log_config_default() {
        let config = LogConfig::default();
        assert_eq!(config.log_dir, PathBuf::from("target/test-logs"));
        assert_eq!(config.tool_name, "sysctl");
        assert_eq!(config.max_log_files, 10);
    }

    #[test]
    fn test_log_config_new() {
        let config = LogConfig::new("test_tool");
        assert_eq!(config.tool_name, "test_tool");
        assert_eq!(config.max_log_files, 10);
    }

    #[test]
    fn test_log_config_with_log_dir() {
        let config = LogConfig::default().with_log_dir(PathBuf::from("/tmp/custom-logs"));
        assert_eq!(config.log_dir, PathBuf::from("/tmp/custom-logs"));
    }

    #[test]
    fn test_log_config_with_max_log_files() {
        let config = LogConfig::default().with_max_log_files(5);
        assert_eq!(config.max_log_files, 5);
    }

    #[test]
    fn test_log_config_tool_log_dir() {
        let config = LogConfig {
            log_dir: PathBuf::from("/tmp/logs"),
            tool_name: "mytool".to_string(),
            max_log_files: 10,
        };
        assert_eq!(config.tool_log_dir(), PathBuf::from("/tmp/logs/mytool"));
    }

    #[test]
    fn test_log_config_generate_log_filename() {
        let config = LogConfig::new("sysctl");
        let filename = config.generate_log_filename();
        assert!(filename.starts_with("sysctl_compat_test_"));
        assert!(filename.ends_with(".log"));
    }

    #[test]
    fn test_log_config_ensure_log_dir() {
        let temp_dir = std::env::temp_dir().join("test_log_config_ensure");
        let config = LogConfig {
            log_dir: temp_dir.clone(),
            tool_name: "test".to_string(),
            max_log_files: 10,
        };

        // 确保目录不存在
        let _ = fs::remove_dir_all(&temp_dir);

        // 创建目录
        config.ensure_log_dir().expect("Failed to create log dir");

        // 验证目录存在
        assert!(config.tool_log_dir().exists());

        // 清理
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_log_config_cleanup_old_logs() {
        let temp_dir = std::env::temp_dir().join("test_log_cleanup");
        let config = LogConfig {
            log_dir: temp_dir.clone(),
            tool_name: "cleanup_test".to_string(),
            max_log_files: 3,
        };

        // 确保目录存在
        config.ensure_log_dir().expect("Failed to create log dir");

        // 创建 5 个日志文件
        for i in 0..5 {
            let filename = format!("cleanup_test_compat_test_{}.log", 1000 + i);
            let path = config.tool_log_dir().join(&filename);
            let mut file = File::create(&path).expect("Failed to create test log file");
            writeln!(file, "Test log {}", i).expect("Failed to write to log file");
            // 添加小延迟以确保文件有不同的修改时间
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        // 验证有 5 个文件
        let files_before = config.list_log_files().expect("Failed to list log files");
        assert_eq!(files_before.len(), 5);

        // 清理旧日志
        config
            .cleanup_old_logs()
            .expect("Failed to cleanup old logs");

        // 验证只剩 3 个文件
        let files_after = config.list_log_files().expect("Failed to list log files");
        assert_eq!(files_after.len(), 3);

        // 清理测试目录
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_log_config_list_log_files() {
        let temp_dir = std::env::temp_dir().join("test_log_list");
        let config = LogConfig {
            log_dir: temp_dir.clone(),
            tool_name: "list_test".to_string(),
            max_log_files: 10,
        };

        // 确保目录存在
        config.ensure_log_dir().expect("Failed to create log dir");

        // 创建一些日志文件
        for i in 0..3 {
            let filename = format!("list_test_compat_test_{}.log", 2000 + i);
            let path = config.tool_log_dir().join(&filename);
            File::create(&path).expect("Failed to create test log file");
        }

        // 创建一个非日志文件
        let non_log_path = config.tool_log_dir().join("not_a_log.txt");
        File::create(&non_log_path).expect("Failed to create non-log file");

        // 列出日志文件
        let files = config.list_log_files().expect("Failed to list log files");
        assert_eq!(files.len(), 3);

        // 验证所有文件都是 .log 文件
        for file in &files {
            assert_eq!(file.extension().unwrap(), "log");
        }

        // 清理测试目录
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_log_config_list_log_files_empty_dir() {
        let temp_dir = std::env::temp_dir().join("test_log_list_empty");
        #[allow(clippy::let_and_return)]
        let config = LogConfig {
            log_dir: temp_dir.clone(),
            tool_name: "empty_test".to_string(),
            max_log_files: 10,
        };

        // 目录不存在时应返回空列表
        let files = config.list_log_files().expect("Failed to list log files");
        assert!(files.is_empty());
    }

    // LogManager 测试

    #[test]
    fn test_log_manager_new() {
        let config = LogConfig::default();
        let manager = LogManager::new(config.clone());
        assert!(manager.file.is_none());
    }

    #[test]
    fn test_log_manager_init() {
        let temp_dir = std::env::temp_dir().join("test_log_manager_init");
        let config = LogConfig {
            log_dir: temp_dir.clone(),
            tool_name: "manager_test".to_string(),
            max_log_files: 10,
        };

        let mut manager = LogManager::new(config.clone());
        manager.init().expect("Failed to init log manager");

        // 验证文件已创建
        assert!(manager.file.is_some());

        // 验证可以获取文件句柄
        let file = manager.get_file();
        assert!(file.is_ok());

        // 清理测试目录
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_log_manager_write() {
        let temp_dir = std::env::temp_dir().join("test_log_manager_write");
        let config = LogConfig {
            log_dir: temp_dir.clone(),
            tool_name: "write_test".to_string(),
            max_log_files: 10,
        };

        let mut manager = LogManager::new(config.clone());
        manager.init().expect("Failed to init log manager");

        // 写入日志
        manager
            .write("Test message 1")
            .expect("Failed to write log");
        manager
            .write("Test message 2")
            .expect("Failed to write log");

        // 验证日志文件存在且包含内容
        let files = config.list_log_files().expect("Failed to list log files");
        assert!(!files.is_empty());

        let content = fs::read_to_string(&files[0]).expect("Failed to read log file");
        assert!(content.contains("Test message 1"));
        assert!(content.contains("Test message 2"));

        // 清理测试目录
        let _ = fs::remove_dir_all(&temp_dir);
    }

    // compare_strings 测试

    #[test]
    fn test_compare_strings_identical() {
        let diffs = compare_strings("hello\nworld", "hello\nworld");
        assert!(diffs.is_empty());
    }

    #[test]
    fn test_compare_strings_different_length() {
        let diffs = compare_strings("hello", "hello world");
        assert!(!diffs.is_empty());
        assert!(diffs.iter().any(|d| d.contains("长度不同")));
    }

    #[test]
    fn test_compare_strings_different_lines() {
        let diffs = compare_strings("line1\nline2", "line1\nline3");
        assert!(!diffs.is_empty());
        assert!(diffs.iter().any(|d| d.contains("第 2 行不同")));
    }

    #[test]
    fn test_compare_strings_different_line_count() {
        let diffs = compare_strings("line1\nline2", "line1");
        assert!(!diffs.is_empty());
        assert!(diffs.iter().any(|d| d.contains("行数不同")));
    }

    // log_test_comparison 测试

    #[test]
    fn test_log_test_comparison_records_all_info() {
        // 创建测试数据
        let test_name = "test_log_comparison_example";
        let args = &["-a", "--values"];
        let our_result = CommandResult {
            stdout: "kernel.hostname = myhost\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "kernel.hostname = myhost\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };

        // 调用 log_test_comparison
        log_test_comparison(test_name, args, &our_result, &system_result);

        // 由于使用全局日志管理器，我们无法直接验证日志内容
        // 但我们可以验证函数不会 panic
        // 实际的日志内容验证需要通过集成测试或手动检查日志文件
    }

    #[test]
    fn test_log_test_comparison_with_differences() {
        // 创建有差异的测试数据
        let test_name = "test_log_comparison_with_diff";
        let args = &["kernel.hostname"];
        let our_result = CommandResult {
            stdout: "kernel.hostname = host1\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "kernel.hostname = host2\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };

        // 调用 log_test_comparison - 应该记录差异信息
        log_test_comparison(test_name, args, &our_result, &system_result);

        // 验证函数不会 panic
    }

    #[test]
    fn test_log_test_comparison_with_exit_code_diff() {
        // 创建退出码不同的测试数据
        let test_name = "test_log_comparison_exit_code_diff";
        let args = &["nonexistent.param"];
        let our_result = CommandResult {
            stdout: "".to_string(),
            stderr: "sysctl: cannot stat /proc/sys/nonexistent/param: No such file or directory\n"
                .to_string(),
            exit_code: 1,
        };
        let system_result = CommandResult {
            stdout: "".to_string(),
            stderr: "sysctl: cannot stat /proc/sys/nonexistent/param: No such file or directory\n"
                .to_string(),
            exit_code: 255,
        };

        // 调用 log_test_comparison - 应该记录退出码差异
        log_test_comparison(test_name, args, &our_result, &system_result);

        // 验证函数不会 panic
    }

    #[test]
    fn test_log_test_comparison_with_empty_output() {
        // 创建空输出的测试数据
        let test_name = "test_log_comparison_empty_output";
        let args = &["-q", "-w", "kernel.hostname=test"];
        let our_result = CommandResult {
            stdout: "".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };

        // 调用 log_test_comparison - 应该正确处理空输出
        log_test_comparison(test_name, args, &our_result, &system_result);

        // 验证函数不会 panic
    }

    #[test]
    fn test_log_test_comparison_with_stderr() {
        // 创建有 stderr 输出的测试数据
        let test_name = "test_log_comparison_with_stderr";
        let args = &["invalid.param"];
        let our_result = CommandResult {
            stdout: "".to_string(),
            stderr: "sysctl: error reading key 'invalid.param'\n".to_string(),
            exit_code: 1,
        };
        let system_result = CommandResult {
            stdout: "".to_string(),
            stderr: "sysctl: error reading key 'invalid.param'\n".to_string(),
            exit_code: 1,
        };

        // 调用 log_test_comparison - 应该记录 stderr 内容
        log_test_comparison(test_name, args, &our_result, &system_result);

        // 验证函数不会 panic
    }

    // CompatibilityResult 测试

    #[test]
    fn test_compatibility_result_is_compatible_all_match() {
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
    fn test_compatibility_result_is_compatible_exit_code_mismatch() {
        let result = CompatibilityResult {
            exit_code_match: false,
            stdout_match: true,
            stderr_match: true,
            exit_code_diff: Some("重构版本: 0, 原生版本: 1".to_string()),
            stdout_diffs: Vec::new(),
            stderr_diffs: Vec::new(),
        };
        assert!(!result.is_compatible());
    }

    #[test]
    fn test_compatibility_result_is_compatible_stdout_mismatch() {
        let result = CompatibilityResult {
            exit_code_match: true,
            stdout_match: false,
            stderr_match: true,
            exit_code_diff: None,
            stdout_diffs: vec!["第 1 行不同".to_string()],
            stderr_diffs: Vec::new(),
        };
        assert!(!result.is_compatible());
    }

    #[test]
    fn test_compatibility_result_is_compatible_stderr_mismatch() {
        let result = CompatibilityResult {
            exit_code_match: true,
            stdout_match: true,
            stderr_match: false,
            exit_code_diff: None,
            stdout_diffs: Vec::new(),
            stderr_diffs: vec!["第 1 行不同".to_string()],
        };
        assert!(!result.is_compatible());
    }

    #[test]
    fn test_compatibility_result_error_message() {
        let result = CompatibilityResult {
            exit_code_match: false,
            stdout_match: false,
            stderr_match: true,
            exit_code_diff: Some("重构版本: 0, 原生版本: 1".to_string()),
            stdout_diffs: vec!["长度不同: 10 vs 20".to_string(), "第 1 行不同:".to_string()],
            stderr_diffs: Vec::new(),
        };

        let msg = result.error_message("test_example", &["-a", "--values"]);
        assert!(msg.contains("兼容性测试失败: test_example"));
        assert!(msg.contains("sysctl -a --values"));
        assert!(msg.contains("【退出码不匹配】"));
        assert!(msg.contains("重构版本: 0, 原生版本: 1"));
        assert!(msg.contains("【标准输出不匹配】"));
        assert!(msg.contains("长度不同: 10 vs 20"));
    }

    // compare_results 测试

    #[test]
    fn test_compare_results_identical() {
        let our_result = CommandResult {
            stdout: "kernel.hostname = myhost\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "kernel.hostname = myhost\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };

        let compat = compare_results(&our_result, &system_result);
        assert!(compat.is_compatible());
        assert!(compat.exit_code_match);
        assert!(compat.stdout_match);
        assert!(compat.stderr_match);
        assert!(compat.exit_code_diff.is_none());
        assert!(compat.stdout_diffs.is_empty());
        assert!(compat.stderr_diffs.is_empty());
    }

    #[test]
    fn test_compare_results_exit_code_diff() {
        let our_result = CommandResult {
            stdout: "".to_string(),
            stderr: "error\n".to_string(),
            exit_code: 1,
        };
        let system_result = CommandResult {
            stdout: "".to_string(),
            stderr: "error\n".to_string(),
            exit_code: 255,
        };

        let compat = compare_results(&our_result, &system_result);
        assert!(!compat.is_compatible());
        assert!(!compat.exit_code_match);
        assert!(compat.stdout_match);
        assert!(compat.stderr_match);
        assert!(compat.exit_code_diff.is_some());
        assert!(compat.exit_code_diff.unwrap().contains("1"));
    }

    #[test]
    fn test_compare_results_stdout_diff() {
        let our_result = CommandResult {
            stdout: "value1\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "value2\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };

        let compat = compare_results(&our_result, &system_result);
        assert!(!compat.is_compatible());
        assert!(compat.exit_code_match);
        assert!(!compat.stdout_match);
        assert!(compat.stderr_match);
        assert!(!compat.stdout_diffs.is_empty());
    }

    #[test]
    fn test_compare_results_stderr_diff() {
        let our_result = CommandResult {
            stdout: "".to_string(),
            stderr: "error1\n".to_string(),
            exit_code: 1,
        };
        let system_result = CommandResult {
            stdout: "".to_string(),
            stderr: "error2\n".to_string(),
            exit_code: 1,
        };

        let compat = compare_results(&our_result, &system_result);
        assert!(!compat.is_compatible());
        assert!(compat.exit_code_match);
        assert!(compat.stdout_match);
        assert!(!compat.stderr_match);
        assert!(!compat.stderr_diffs.is_empty());
    }

    // assert_results_compatible_with_log 测试

    #[test]
    fn test_assert_results_compatible_with_log_success() {
        let our_result = CommandResult {
            stdout: "kernel.hostname = myhost\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "kernel.hostname = myhost\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };

        // 应该不会 panic
        assert_results_compatible_with_log(
            "test_compatible_success",
            &["kernel.hostname"],
            &our_result,
            &system_result,
        );
    }

    #[test]
    #[should_panic(expected = "兼容性测试失败")]
    fn test_assert_results_compatible_with_log_exit_code_failure() {
        let our_result = CommandResult {
            stdout: "".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "".to_string(),
            stderr: "".to_string(),
            exit_code: 1,
        };

        // 应该 panic
        assert_results_compatible_with_log(
            "test_exit_code_failure",
            &["--help"],
            &our_result,
            &system_result,
        );
    }

    #[test]
    #[should_panic(expected = "【标准输出不匹配】")]
    fn test_assert_results_compatible_with_log_stdout_failure() {
        let our_result = CommandResult {
            stdout: "output1\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "output2\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };

        // 应该 panic
        assert_results_compatible_with_log(
            "test_stdout_failure",
            &["-a"],
            &our_result,
            &system_result,
        );
    }

    #[test]
    #[should_panic(expected = "【标准错误不匹配】")]
    fn test_assert_results_compatible_with_log_stderr_failure() {
        let our_result = CommandResult {
            stdout: "".to_string(),
            stderr: "error1\n".to_string(),
            exit_code: 1,
        };
        let system_result = CommandResult {
            stdout: "".to_string(),
            stderr: "error2\n".to_string(),
            exit_code: 1,
        };

        // 应该 panic
        assert_results_compatible_with_log(
            "test_stderr_failure",
            &["invalid.param"],
            &our_result,
            &system_result,
        );
    }

    // assert_output_contains 测试

    #[test]
    fn test_assert_output_contains_success() {
        let output = "kernel.hostname = myhost\nkernel.ostype = Linux\n";
        // 应该不会 panic
        assert_output_contains(output, "kernel.hostname", "Should contain kernel.hostname");
        assert_output_contains(output, "myhost", "Should contain myhost");
        assert_output_contains(output, "Linux", "Should contain Linux");
    }

    #[test]
    #[should_panic(expected = "Expected output to contain")]
    fn test_assert_output_contains_failure() {
        let output = "kernel.hostname = myhost\n";
        // 应该 panic
        assert_output_contains(output, "nonexistent", "Should fail");
    }

    // assert_output_not_contains 测试

    #[test]
    fn test_assert_output_not_contains_success() {
        let output = "kernel.hostname = myhost\n";
        // 应该不会 panic
        assert_output_not_contains(output, "nonexistent", "Should not contain nonexistent");
        assert_output_not_contains(output, "error", "Should not contain error");
    }

    #[test]
    #[should_panic(expected = "Expected output NOT to contain")]
    fn test_assert_output_not_contains_failure() {
        let output = "kernel.hostname = myhost\n";
        // 应该 panic
        assert_output_not_contains(output, "hostname", "Should fail");
    }

    // assert_exit_code 测试

    #[test]
    fn test_assert_exit_code_success() {
        // 应该不会 panic
        assert_exit_code(0, 0, "Exit code should be 0");
        assert_exit_code(1, 1, "Exit code should be 1");
        assert_exit_code(255, 255, "Exit code should be 255");
    }

    #[test]
    #[should_panic(expected = "Expected exit code")]
    fn test_assert_exit_code_failure() {
        // 应该 panic
        assert_exit_code(0, 1, "Exit codes should match");
    }

    // assert_success 测试

    #[test]
    fn test_assert_success_success() {
        let result = CommandResult {
            stdout: "output\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        // 应该不会 panic
        assert_success(&result, "Command should succeed");
    }

    #[test]
    #[should_panic(expected = "Command failed with exit code")]
    fn test_assert_success_failure() {
        let result = CommandResult {
            stdout: "".to_string(),
            stderr: "error\n".to_string(),
            exit_code: 1,
        };
        // 应该 panic
        assert_success(&result, "Command should succeed");
    }

    // assert_failure 测试

    #[test]
    fn test_assert_failure_success() {
        let result = CommandResult {
            stdout: "".to_string(),
            stderr: "error\n".to_string(),
            exit_code: 1,
        };
        // 应该不会 panic
        assert_failure(&result, "Command should fail");
    }

    #[test]
    #[should_panic(expected = "Command succeeded unexpectedly")]
    fn test_assert_failure_failure() {
        let result = CommandResult {
            stdout: "output\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        // 应该 panic
        assert_failure(&result, "Command should fail");
    }

    // assert_results_compatible_stdout_only_with_log 测试

    #[test]
    fn test_assert_results_compatible_stdout_only_success() {
        let our_result = CommandResult {
            stdout: "output\n".to_string(),
            stderr: "warning1\n".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "output\n".to_string(),
            stderr: "warning2\n".to_string(), // stderr 不同但应该通过
            exit_code: 0,
        };

        // 应该不会 panic（忽略 stderr 差异）
        assert_results_compatible_stdout_only_with_log(
            "test_stdout_only_success",
            &["-a"],
            &our_result,
            &system_result,
        );
    }

    #[test]
    #[should_panic(expected = "【标准输出不匹配】")]
    fn test_assert_results_compatible_stdout_only_failure() {
        let our_result = CommandResult {
            stdout: "output1\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "output2\n".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };

        // 应该 panic
        assert_results_compatible_stdout_only_with_log(
            "test_stdout_only_failure",
            &["-a"],
            &our_result,
            &system_result,
        );
    }

    // assert_exit_code_compatible_with_log 测试

    #[test]
    fn test_assert_exit_code_compatible_success() {
        let our_result = CommandResult {
            stdout: "output1\n".to_string(),
            stderr: "error1\n".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "output2\n".to_string(), // stdout 不同但应该通过
            stderr: "error2\n".to_string(),  // stderr 不同但应该通过
            exit_code: 0,
        };

        // 应该不会 panic（只检查退出码）
        assert_exit_code_compatible_with_log(
            "test_exit_code_only_success",
            &["-a"],
            &our_result,
            &system_result,
        );
    }

    #[test]
    #[should_panic(expected = "【退出码不匹配】")]
    fn test_assert_exit_code_compatible_failure() {
        let our_result = CommandResult {
            stdout: "".to_string(),
            stderr: "".to_string(),
            exit_code: 0,
        };
        let system_result = CommandResult {
            stdout: "".to_string(),
            stderr: "".to_string(),
            exit_code: 1,
        };

        // 应该 panic
        assert_exit_code_compatible_with_log(
            "test_exit_code_only_failure",
            &["--help"],
            &our_result,
            &system_result,
        );
    }
}

/// 兼容性测试宏
///
/// 自动检查系统 sysctl 命令可用性，如果不可用则跳过测试。
///
/// # 用法
///
/// ```ignore
/// compat_test!(test_help_option, {
///     let our_result = run_sysctl_command(&["--help"]);
///     let system_result = run_system_sysctl_command(&["--help"]).unwrap();
///     assert_results_compatible_with_log(
///         "test_help_option",
///         &["--help"],
///         &our_result,
///         &system_result,
///     );
/// });
/// ```
///
/// # 参数
///
/// * `$test_name` - 测试函数名称
/// * `$test_fn` - 测试函数体
#[macro_export]
macro_rules! compat_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            if !$crate::common::has_system_sysctl() {
                eprintln!("跳过兼容性测试：系统没有 sysctl 命令");
                return;
            }
            $test_fn();
        }
    };
}

/// 基础测试宏
///
/// 用于不需要系统命令的基础功能测试。
///
/// # 用法
///
/// ```ignore
/// basic_test!(test_our_help_output, {
///     let result = run_sysctl_command(&["--help"]);
///     assert!(result.is_success());
/// });
/// ```
///
/// # 参数
///
/// * `$test_name` - 测试函数名称
/// * `$test_fn` - 测试函数体
#[macro_export]
macro_rules! basic_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            $test_fn();
        }
    };
}
