//! pkill 祖先进程排除选项 -A/--ignore-ancestors 兼容性测试
//!
//! 测试 -A 和 --ignore-ancestors 选项，排除祖先进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 12.1, 12.2_

use compat_test::Comparator;

/// 测试 -A 短选项（匹配不存在的进程）
#[test]
fn test_ignore_ancestors_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_ancestors_short_no_match",
        &["-c", "-A", "xyznoexist"],
    );
}

/// 测试 --ignore-ancestors 长选项（匹配不存在的进程）
#[test]
fn test_ignore_ancestors_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_ancestors_long_no_match",
        &["-c", "--ignore-ancestors", "xyznoexist"],
    );
}

/// 测试 -A 短选项匹配存在的进程
/// 使用 bash 作为匹配模式，-A 应排除当前进程的祖先
#[test]
fn test_ignore_ancestors_short_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_ignore_ancestors_short_match", &["-c", "-A", "bash"]);
}

/// 测试 --ignore-ancestors 长选项匹配存在的进程
#[test]
fn test_ignore_ancestors_long_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_ancestors_long_match",
        &["-c", "--ignore-ancestors", "bash"],
    );
}

/// 测试 -A 配合 -e 显示选项
#[test]
fn test_ignore_ancestors_with_echo() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_ancestors_with_echo",
        &["-e", "-A", "xyznoexist"],
    );
}

/// 测试 --ignore-ancestors 配合 --echo 长选项
#[test]
fn test_ignore_ancestors_long_with_echo_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_ancestors_long_with_echo_long",
        &["--echo", "--ignore-ancestors", "xyznoexist"],
    );
}

/// 测试 -A 配合 -f 完整命令行匹配
#[test]
fn test_ignore_ancestors_with_full() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_ancestors_with_full",
        &["-c", "-A", "-f", "xyznoexist"],
    );
}

/// 测试 --ignore-ancestors 配合 --full 长选项
#[test]
fn test_ignore_ancestors_long_with_full_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ignore_ancestors_long_with_full_long",
        &["-c", "--ignore-ancestors", "--full", "xyznoexist"],
    );
}
