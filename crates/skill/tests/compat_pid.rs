//! PID 选择兼容性测试
//!
//! 本测试模块验证 skill 工具的 PID 选择功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖 `-p` 和 `--pid` 选项，以及位置参数指定 PID。
//!
//! 为了安全测试，所有测试都使用当前进程 PID、模拟模式（`-n`）或信号 0。

use compat_test::Comparator;

/// 测试 `-p <pid>` 短选项指定当前进程
#[test]
fn test_pid_short_current() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_short_current", &["-p", &pid, "-n"]);
}

/// 测试 `-p <pid>` 短选项指定 PID 1
#[test]
fn test_pid_short_init() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_short_init", &["-p", "1", "-n"]);
}

/// 测试 `--pid <pid>` 长选项指定当前进程
#[test]
fn test_pid_long_current() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_long_current", &["--pid", &pid, "-n"]);
}

/// 测试 `--pid <pid>` 长选项指定 PID 1
#[test]
fn test_pid_long_init() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_long_init", &["--pid", "1", "-n"]);
}

/// 测试多个 `-p` 选项
#[test]
fn test_pid_multiple() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_multiple", &["-p", &pid, "-p", "1", "-n"]);
}

/// 测试位置参数指定 PID（当前进程）
#[test]
fn test_pid_positional_current() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_positional_current", &["-n", &pid]);
}

/// 测试位置参数指定 PID 1
#[test]
fn test_pid_positional_init() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_positional_init", &["-n", "1"]);
}

/// 测试位置参数指定多个 PID
#[test]
fn test_pid_positional_multiple() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_positional_multiple", &["-n", &pid, "1"]);
}

/// 测试 PID 选择与信号 0 组合
#[test]
fn test_pid_with_signal_zero() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_with_signal_zero", &["-s", "0", "-p", &pid]);
}

/// 测试 PID 选择与信号名称组合
#[test]
fn test_pid_with_signal_name() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_pid_with_signal_name",
        &["-s", "TERM", "-p", &pid, "-n"],
    );
}

/// 测试 PID 选择与传统信号格式组合
#[test]
fn test_pid_with_traditional_signal() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_pid_with_traditional_signal",
        &["-9", "-p", &pid, "-n"],
    );
}

/// 测试 PID 选择与详细输出组合
#[test]
fn test_pid_with_verbose() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_with_verbose", &["-v", "-p", &pid, "-n"]);
}

/// 测试不存在的 PID
#[test]
fn test_pid_nonexistent() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_nonexistent", &["-p", "999999", "-n"]);
}

/// 测试无效的 PID 格式（非数字）
#[test]
fn test_pid_invalid_format() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_invalid_format", &["-p", "invalid"]);
}

/// 测试 PID 选择与用户选择组合
#[test]
fn test_pid_with_user() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_pid_with_user",
        &["-p", &pid, "-u", &current_user, "-n"],
    );
}

/// 测试 PID 选择与命令选择组合
#[test]
fn test_pid_with_command() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_pid_with_command", &["-p", &pid, "-c", "bash", "-n"]);
}
