//! 测试公共模块
//!
//! 提供 sysctl 兼容性测试所需的共享工具和辅助函数

use std::process::{Command, Output};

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
        assert_eq!(
            result.combined_output(),
            "stdout content\nstderr content\n"
        );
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
        assert!(result.is_some(), "run_system_sysctl_command should return Some when system sysctl is available");

        let result = result.unwrap();
        assert!(result.is_success(), "Reading kernel.hostname should succeed");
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
        assert!(result.is_some(), "run_system_sysctl_command should return Some even for invalid params");

        let result = result.unwrap();
        assert!(result.is_failure(), "Reading nonexistent parameter should fail");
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
}
