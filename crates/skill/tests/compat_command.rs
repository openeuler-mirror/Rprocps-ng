//! 命令选择兼容性测试
//!
//! 本测试模块验证 skill 工具的命令选择功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖 `-c` 和 `--command` 选项，用于按命令名选择进程。
//!
//! 为了安全测试，所有测试都使用模拟模式（`-n`）。

use compat_test::Comparator;

/// 测试 `-c <command>` 短选项指定 bash
#[test]
fn test_command_short_bash() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_command_short_bash", &["-c", "bash", "-n"]);
}

/// 测试 `-c <command>` 短选项指定 systemd
#[test]
fn test_command_short_systemd() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_command_short_systemd", &["-c", "systemd", "-n"]);
}

/// 测试 `--command <command>` 长选项指定 bash
#[test]
fn test_command_long_bash() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_command_long_bash", &["--command", "bash", "-n"]);
}

/// 测试 `--command <command>` 长选项指定 systemd
#[test]
fn test_command_long_systemd() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_command_long_systemd", &["--command", "systemd", "-n"]);
}

/// 测试多个 `-c` 选项
#[test]
fn test_command_multiple() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_command_multiple",
        &["-c", "bash", "-c", "systemd", "-n"],
    );
}

/// 测试命令选择与信号 0 组合
#[test]
fn test_command_with_signal_zero() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_command_with_signal_zero",
        &["-s", "0", "-c", "bash", "-n"],
    );
}

/// 测试命令选择与详细输出组合
#[test]
fn test_command_with_verbose() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_command_with_verbose", &["-v", "-c", "bash", "-n"]);
}

/// 测试命令选择与信号名称组合
#[test]
fn test_command_with_signal_name() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_command_with_signal_name",
        &["-s", "TERM", "-c", "bash", "-n"],
    );
}

/// 测试命令选择与传统信号格式组合
#[test]
fn test_command_with_traditional_signal() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_command_with_traditional_signal",
        &["-9", "-c", "bash", "-n"],
    );
}

/// 测试命令选择与用户选择组合
#[test]
fn test_command_with_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_command_with_user",
        &["-c", "bash", "-u", &current_user, "-n"],
    );
}

/// 测试不存在的命令名
#[test]
fn test_command_nonexistent() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_command_nonexistent",
        &["-c", "nonexistent_command_12345", "-n"],
    );
}
