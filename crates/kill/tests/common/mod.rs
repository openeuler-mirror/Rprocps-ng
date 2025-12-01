//! 测试公共模块
//!
//! 提供测试所需的共享工具和辅助函数

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Output};
use std::sync::Mutex;
use std::time::Duration;

/// 全局日志文件锁
static LOG_FILE: Mutex<Option<File>> = Mutex::new(None);

/// 获取或创建日志文件
fn get_log_file() -> std::io::Result<File> {
    let mut log_file = LOG_FILE.lock().unwrap();
    
    if log_file.is_none() {
        // 获取项目根目录（从 CARGO_MANIFEST_DIR 或当前目录）
        let project_root = std::env::var("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                // 如果没有 CARGO_MANIFEST_DIR，尝试从当前目录向上查找
                let mut current = std::env::current_dir().unwrap();
                while !current.join("Cargo.toml").exists() && current.parent().is_some() {
                    current = current.parent().unwrap().to_path_buf();
                }
                current
            });
        
        // 创建日志目录
        let log_dir = project_root.join("target").join("test-logs");
        std::fs::create_dir_all(&log_dir)?;
        
        // 生成带时间戳的日志文件名
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let log_path = log_dir.join(format!("kill_compat_test_{}.log", timestamp));
        
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)?;
        
        *log_file = Some(file);
        
        // 写入日志头
        if let Some(ref mut f) = *log_file {
            writeln!(f, "{}", "=".repeat(80))?;
            writeln!(f, "Kill 兼容性测试日志")?;
            writeln!(f, "时间戳: {}", timestamp)?;
            writeln!(f, "日志文件: {}", log_path.display())?;
            writeln!(f, "工作目录: {}", std::env::current_dir().unwrap().display())?;
            writeln!(f, "{}", "=".repeat(80))?;
            writeln!(f)?;
            f.flush()?;
        }
        
        // 打印日志文件位置到标准错误输出
        eprintln!("兼容性测试日志文件: {}", log_path.display());
    }
    
    // 克隆文件句柄
    let file = log_file.as_ref().unwrap();
    file.try_clone()
}

/// 比较两个字符串的差异
fn compare_strings(s1: &str, s2: &str) -> Vec<String> {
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
        let _ = writeln!(file, "命令参数: kill {}", args.join(" "));
        let _ = writeln!(file);
        
        // 记录重构版本结果
        let _ = writeln!(file, "【重构版本】");
        let _ = writeln!(file, "退出码: {}", our_result.exit_code);
        if !our_result.stdout.is_empty() {
            let _ = writeln!(file, "标准输出 ({} 字节, {} 行):",
                our_result.stdout.len(),
                our_result.stdout.lines().count());
            let _ = writeln!(file, "{}", our_result.stdout);
        } else {
            let _ = writeln!(file, "标准输出: (空)");
        }
        if !our_result.stderr.is_empty() {
            let _ = writeln!(file, "标准错误 ({} 字节, {} 行):",
                our_result.stderr.len(),
                our_result.stderr.lines().count());
            let _ = writeln!(file, "{}", our_result.stderr);
        } else {
            let _ = writeln!(file, "标准错误: (空)");
        }
        let _ = writeln!(file);
        
        // 记录原生版本结果
        let _ = writeln!(file, "【原生版本】");
        let _ = writeln!(file, "退出码: {}", system_result.exit_code);
        if !system_result.stdout.is_empty() {
            let _ = writeln!(file, "标准输出 ({} 字节, {} 行):",
                system_result.stdout.len(),
                system_result.stdout.lines().count());
            let _ = writeln!(file, "{}", system_result.stdout);
        } else {
            let _ = writeln!(file, "标准输出: (空)");
        }
        if !system_result.stderr.is_empty() {
            let _ = writeln!(file, "标准错误 ({} 字节, {} 行):",
                system_result.stderr.len(),
                system_result.stderr.lines().count());
            let _ = writeln!(file, "{}", system_result.stderr);
        } else {
            let _ = writeln!(file, "标准错误: (空)");
        }
        let _ = writeln!(file);
        
        // 记录比较结果
        let _ = writeln!(file, "【比较结果】");
        let exit_code_match = our_result.exit_code == system_result.exit_code;
        let _ = writeln!(file, "退出码匹配: {}", if exit_code_match { "✓" } else { "✗" });
        
        // 比较标准输出
        let stdout_match = our_result.stdout == system_result.stdout;
        let _ = writeln!(file, "标准输出匹配: {}", if stdout_match { "✓" } else { "✗" });
        if !stdout_match {
            let _ = writeln!(file, "标准输出差异:");
            let diffs = compare_strings(&our_result.stdout, &system_result.stdout);
            for diff in diffs {
                let _ = writeln!(file, "  {}", diff);
            }
        }
        
        // 比较标准错误
        let stderr_match = our_result.stderr == system_result.stderr;
        let _ = writeln!(file, "标准错误匹配: {}", if stderr_match { "✓" } else { "✗" });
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

/// 运行 kill 命令
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果
pub fn run_kill_command(args: &[&str]) -> CommandResult {
    // 获取 kill 二进制文件路径
    let kill_bin = std::env::var("CARGO_BIN_EXE_kill").unwrap_or_else(|_| {
        // 如果环境变量不存在，尝试使用相对路径
        let mut path = std::env::current_exe().expect("Failed to get current executable path");
        path.pop(); // 移除测试可执行文件名
        if path.ends_with("deps") {
            path.pop(); // 移除 deps 目录
        }
        path.push("kill");
        path.to_string_lossy().to_string()
    });

    let output = Command::new(&kill_bin)
        .args(args)
        .output()
        .expect("Failed to execute kill command");

    CommandResult::from_output(output)
}

/// 运行系统原生 kill 命令（用于兼容性测试）
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果，如果系统没有 kill 命令则返回 None
pub fn run_system_kill_command(args: &[&str]) -> Option<CommandResult> {
    // 尝试多个路径查找真正的 kill 命令（避免 shell 内置）
    let kill_paths = [
        "/usr/bin/kill",  // 大多数 Linux 发行版
        "/bin/kill",      // 备选路径
        "kill",           // PATH 中查找
    ];
    
    for kill_path in &kill_paths {
        if let Ok(output) = Command::new(kill_path)
            .args(args)
            .env("LANG", "C")  // 强制使用英文输出
            .env("LC_ALL", "C")
            .output()
        {
            return Some(CommandResult::from_output(output));
        }
    }
    
    None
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

/// 断言两个命令结果兼容并记录日志
/// 要求退出码、标准输出、标准错误都完全一致
#[track_caller]
pub fn assert_results_compatible_with_log(
    test_name: &str,
    args: &[&str],
    our_result: &CommandResult,
    system_result: &CommandResult,
    message: &str,
) {
    // 记录到日志文件
    log_test_comparison(test_name, args, our_result, system_result);
    
    // 检查退出码
    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "{}\n退出码不匹配:\n  重构版本: {}\n  原生版本: {}",
        message, our_result.exit_code, system_result.exit_code
    );
    
    // 检查标准输出
    assert_eq!(
        our_result.stdout, system_result.stdout,
        "{}\n标准输出不匹配:\n  重构版本 ({} 字节):\n{}\n  原生版本 ({} 字节):\n{}",
        message,
        our_result.stdout.len(),
        our_result.stdout,
        system_result.stdout.len(),
        system_result.stdout
    );
    
    // 检查标准错误
    assert_eq!(
        our_result.stderr, system_result.stderr,
        "{}\n标准错误不匹配:\n  重构版本 ({} 字节):\n{}\n  原生版本 ({} 字节):\n{}",
        message,
        our_result.stderr.len(),
        our_result.stderr,
        system_result.stderr.len(),
        system_result.stderr
    );
}

/// 断言命令成功
#[track_caller]
#[allow(dead_code)]
pub fn assert_success(result: &CommandResult, message: &str) {
    assert!(
        result.is_success(),
        "{}\nCommand failed with exit code: {}\nStderr: {}",
        message, result.exit_code, result.stderr
    );
}

/// 断言命令失败
#[track_caller]
#[allow(dead_code)]
pub fn assert_failure(result: &CommandResult, message: &str) {
    assert!(
        result.is_failure(),
        "{}\nCommand succeeded unexpectedly\nStdout: {}",
        message, result.stdout
    );
}

/// 测试进程管理器
#[allow(dead_code)]
pub struct TestProcess {
    child: Child,
    pid: u32,
}

#[allow(dead_code)]
impl TestProcess {
    /// 启动一个新的测试进程
    pub fn spawn() -> Self {
        let child = Command::new("sleep")
            .arg("300")
            .spawn()
            .expect("Failed to spawn test process");
        
        let pid = child.id();
        
        // 等待进程启动
        std::thread::sleep(Duration::from_millis(100));
        
        // 验证进程存在
        #[cfg(target_os = "linux")]
        {
            let proc_path = format!("/proc/{}", pid);
            if !std::path::Path::new(&proc_path).exists() {
                panic!("Test process {} failed to start", pid);
            }
        }
        
        Self { child, pid }
    }

    /// 获取进程 ID
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// 检查进程是否仍在运行
    pub fn is_running(&mut self) -> bool {
        self.child.try_wait().ok().flatten().is_none()
    }

    /// 清理进程
    pub fn cleanup(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for TestProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 批量启动测试进程
#[allow(dead_code)]
pub struct TestProcessBatch {
    processes: Vec<TestProcess>,
}

#[allow(dead_code)]
impl TestProcessBatch {
    /// 创建指定数量的测试进程
    pub fn spawn(count: usize) -> Self {
        let processes = (0..count)
            .map(|_| TestProcess::spawn())
            .collect();
        
        Self { processes }
    }

    /// 获取所有进程的 PID
    pub fn pids(&self) -> Vec<u32> {
        self.processes.iter().map(|p| p.pid()).collect()
    }

    /// 获取 PID 字符串列表
    pub fn pid_strings(&self) -> Vec<String> {
        self.pids().iter().map(|p| p.to_string()).collect()
    }

    /// 清理所有进程
    pub fn cleanup(self) {
        for process in self.processes {
            process.cleanup();
        }
    }
}

/// 启动一个测试进程（已废弃，请使用 TestProcess::spawn()）
#[allow(dead_code)]
#[deprecated(note = "Use TestProcess::spawn() instead")]
pub fn spawn_test_process() -> Child {
    Command::new("sleep")
        .arg("300")
        .spawn()
        .expect("Failed to spawn test process")
}

/// 等待进程启动（已废弃，TestProcess 会自动等待）
#[allow(dead_code)]
#[deprecated(note = "TestProcess handles this automatically")]
pub fn wait_for_process_start(pid: u32) {
    std::thread::sleep(Duration::from_millis(100));
    
    #[cfg(target_os = "linux")]
    {
        let proc_path = format!("/proc/{}", pid);
        if !std::path::Path::new(&proc_path).exists() {
            panic!("Test process {} should be running", pid);
        }
    }
}

/// 清理测试进程（已废弃，TestProcess 会自动清理）
#[allow(dead_code)]
#[deprecated(note = "TestProcess handles cleanup automatically")]
pub fn cleanup_test_process(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// 检查是否有系统 kill 命令可用
///
/// # 返回值
///
/// 如果系统有 kill 命令返回 true，否则返回 false
#[allow(dead_code)]
pub fn has_system_kill() -> bool {
    let kill_paths = ["/usr/bin/kill", "/bin/kill"];
    
    for kill_path in &kill_paths {
        if Command::new(kill_path)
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

/// 兼容性测试宏
#[macro_export]
macro_rules! compat_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            if !$crate::common::has_system_kill() {
                eprintln!("跳过兼容性测试：系统没有 /bin/kill 命令");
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
    fn test_run_kill_command_basic() {
        let result = run_kill_command(&["--version"]);
        assert!(result.is_success());
        assert!(result.stdout.contains("kill"));
    }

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
}