//! 详细输出兼容性测试
//!
//! 本测试模块验证 skill 工具的详细输出功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖 `-v` 和 `--verbose` 选项，以及详细输出与其他选项的组合。
//!
//! 为了安全测试，所有测试都使用当前进程 PID、模拟模式（`-n`）或信号 0。

use compat_test::Comparator;

/// 测试 `-v` 短选项详细输出
#[test]
fn test_verbose_short() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_short", &["-v", "-p", &pid, "-n"]);
}

/// 测试 `--verbose` 长选项详细输出
#[test]
fn test_verbose_long() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_long", &["--verbose", "-p", &pid, "-n"]);
}

/// 测试详细输出与用户选择组合
#[test]
fn test_verbose_with_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_user", &["-v", "-u", &current_user, "-n"]);
}

/// 测试详细输出与终端选择组合
#[test]
fn test_verbose_with_tty() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_tty", &["-v", "-t", "pts/0", "-n"]);
}

/// 测试详细输出与命令选择组合
#[test]
fn test_verbose_with_command() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_command", &["-v", "-c", "bash", "-n"]);
}

/// 测试详细输出与 PID 选择组合
#[test]
fn test_verbose_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_pid", &["-v", "-p", &pid, "-n"]);
}

/// 测试详细输出与信号指定组合（信号编号）
#[test]
fn test_verbose_with_signal_number() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_signal_number",
        &["-v", "-s", "15", "-p", &pid, "-n"],
    );
}

/// 测试详细输出与信号指定组合（信号名称）
#[test]
fn test_verbose_with_signal_name() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_signal_name",
        &["-v", "-s", "TERM", "-p", &pid, "-n"],
    );
}

/// 测试详细输出与传统信号格式组合
#[test]
fn test_verbose_with_traditional_signal() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_traditional_signal",
        &["-v", "-9", "-p", &pid, "-n"],
    );
}

/// 测试详细输出与多个选择条件组合
#[test]
fn test_verbose_with_multiple_criteria() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_multiple_criteria",
        &["-v", "-p", &pid, "-u", &current_user, "-n"],
    );
}

/// 测试详细输出与信号 0 组合（测试权限）
#[test]
fn test_verbose_with_signal_zero() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_signal_zero",
        &["-v", "-s", "0", "-p", &pid],
    );
}

/// 测试详细输出与位置参数 PID 组合
#[test]
fn test_verbose_with_positional_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_positional_pid", &["-v", "-n", &pid]);
}

/// 测试详细输出与多个 PID 组合
#[test]
fn test_verbose_with_multiple_pids() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_multiple_pids",
        &["-v", "-p", &pid, "-p", "1", "-n"],
    );
}

/// 测试详细输出与不存在的 PID
#[test]
fn test_verbose_with_nonexistent_pid() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_nonexistent_pid",
        &["-v", "-p", "999999", "-n"],
    );
}
