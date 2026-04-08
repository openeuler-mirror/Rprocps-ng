//! pkill 最新进程选项 -n/--newest 兼容性测试
//!
//! 测试 -n 和 --newest 选项，仅选择最新启动的匹配进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 5.1, 5.2_

use compat_test::Comparator;

/// 测试 -n 短选项（匹配不存在的进程）
#[test]
fn test_newest_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_newest_short_no_match", &["-n", "-c", "xyznoexist"]);
}

/// 测试 --newest 长选项（匹配不存在的进程）
#[test]
fn test_newest_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_newest_long_no_match",
        &["--newest", "-c", "xyznoexist"],
    );
}

/// 测试 -n 匹配存在的进程（bash）
#[test]
fn test_newest_short_match() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -c 计数模式，-n 应该只返回 1（最新的一个）
    comparator.compare_header("test_newest_short_match", &["-n", "-c", "bash"]);
}

/// 测试 --newest 匹配存在的进程
#[test]
fn test_newest_long_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_newest_long_match", &["--newest", "-c", "bash"]);
}

/// 测试 -n 配合 -0 信号（不发送信号，只检查进程）
#[test]
fn test_newest_with_signal_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_newest_with_signal_zero", &["-n", "-0", "-c", "bash"]);
}

/// 测试 --newest 配合 -e 显示模式
#[test]
fn test_newest_with_echo() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_newest_with_echo",
        &["--newest", "-e", "-c", "xyznoexist"],
    );
}
