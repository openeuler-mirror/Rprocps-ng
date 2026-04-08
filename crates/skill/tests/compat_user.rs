//! 用户选择兼容性测试
//!
//! 本测试模块验证 skill 工具的用户选择功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖 `-u` 和 `--user` 选项，以及位置参数指定用户名。
//!
//! 为了安全测试，所有测试都使用模拟模式（`-n`）。

use compat_test::Comparator;

/// 测试 `-u <user>` 短选项指定当前用户
#[test]
fn test_user_short_current() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_user_short_current", &["-u", &current_user, "-n"]);
}

/// 测试 `-u <user>` 短选项指定 root 用户
#[test]
fn test_user_short_root() {
    let mut comparator = Comparator::new("skill");
    // Ignore stdout because root processes change constantly, causing flaky tests
    comparator.compare_stderr("test_user_short_root", &["-u", "root", "-n"]);
}

/// 测试 `--user <user>` 长选项指定当前用户
#[test]
fn test_user_long_current() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_user_long_current", &["--user", &current_user, "-n"]);
}

/// 测试 `--user <user>` 长选项指定 root 用户
#[test]
fn test_user_long_root() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_user_long_root", &["--user", "root", "-n"]);
}

/// 测试多个 `-u` 选项
#[test]
fn test_user_multiple() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_multiple",
        &["-u", &current_user, "-u", "root", "-n"],
    );
}

/// 测试位置参数指定用户名
#[test]
fn test_user_positional() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_user_positional", &["-n", &current_user]);
}

/// 测试位置参数指定 root 用户
#[test]
fn test_user_positional_root() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_user_positional_root", &["-n", "root"]);
}

/// 测试使用信号 0 和用户选择（模拟模式）
#[test]
fn test_user_with_signal_zero() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_with_signal_zero",
        &["-s", "0", "-u", &current_user, "-n"],
    );
}

/// 测试用户选择与详细输出组合
#[test]
fn test_user_with_verbose() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_user_with_verbose", &["-v", "-u", &current_user, "-n"]);
}

/// 测试用户选择与信号名称组合
#[test]
fn test_user_with_signal_name() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_with_signal_name",
        &["-s", "TERM", "-u", &current_user, "-n"],
    );
}

/// 测试用户选择与传统信号格式组合
#[test]
fn test_user_with_traditional_signal() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_with_traditional_signal",
        &["-9", "-u", &current_user, "-n"],
    );
}
