//! pkill 最旧进程选项 -o/--oldest 兼容性测试
//!
//! 测试 -o 和 --oldest 选项，仅选择最早启动的匹配进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 5.3, 5.4_

use compat_test::Comparator;

/// 测试 -o 短选项（匹配不存在的进程）
#[test]
fn test_oldest_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_oldest_short_no_match", &["-o", "-c", "xyznoexist"]);
}

/// 测试 --oldest 长选项（匹配不存在的进程）
#[test]
fn test_oldest_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_oldest_long_no_match",
        &["--oldest", "-c", "xyznoexist"],
    );
}

/// 测试 -o 匹配存在的进程（bash）
#[test]
fn test_oldest_short_match() {
    let mut comparator = Comparator::new("pkill");
    // 使用 -c 计数模式，-o 应该只返回 1（最旧的一个）
    comparator.compare_header("test_oldest_short_match", &["-o", "-c", "bash"]);
}

/// 测试 --oldest 匹配存在的进程
#[test]
fn test_oldest_long_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_oldest_long_match", &["--oldest", "-c", "bash"]);
}

/// 测试 -o 配合 -0 信号（不发送信号，只检查进程）
#[test]
fn test_oldest_with_signal_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_oldest_with_signal_zero", &["-o", "-0", "-c", "bash"]);
}

/// 测试 --oldest 配合 -e 显示模式
#[test]
fn test_oldest_with_echo() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_oldest_with_echo",
        &["--oldest", "-e", "-c", "xyznoexist"],
    );
}
