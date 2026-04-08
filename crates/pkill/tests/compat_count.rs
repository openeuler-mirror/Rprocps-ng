//! pkill 计数选项 -c/--count 兼容性测试
//!
//! 测试 -c 和 --count 选项，输出匹配进程数量
//! 使用不存在的进程名确保安全（不实际发送信号）
//!
//! _Requirements: 3.3, 3.4_

use compat_test::Comparator;

/// 测试 -c 短选项（匹配不存在的进程）
#[test]
fn test_count_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_count_short_no_match", &["-c", "xyznoexist"]);
}

/// 测试 --count 长选项（匹配不存在的进程）
#[test]
fn test_count_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_count_long_no_match", &["--count", "xyznoexist"]);
}

/// 测试 -c 匹配存在的进程（init/systemd）
#[test]
fn test_count_short_match() {
    let mut comparator = Comparator::new("pkill");
    // 使用正则表达式匹配 init 或 systemd
    comparator.compare_header("test_count_short_match", &["-c", "^(init|systemd)$"]);
}

/// 测试 --count 匹配存在的进程
#[test]
fn test_count_long_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_count_long_match", &["--count", "^(init|systemd)$"]);
}

/// 测试 -c 配合信号选项
#[test]
fn test_count_with_signal() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_count_with_signal",
        &["-c", "--signal", "TERM", "xyznoexist"],
    );
}

/// 测试 --count 配合 -0 信号（不发送信号，只检查进程）
#[test]
fn test_count_with_signal_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_count_with_signal_zero", &["--count", "-0", "bash"]);
}
