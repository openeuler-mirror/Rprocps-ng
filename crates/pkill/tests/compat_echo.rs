//! pkill 显示选项 -e/--echo 兼容性测试
//!
//! 测试 -e 和 --echo 选项，显示被信号影响的进程
//! 配合 -c 计数模式或不存在的进程名确保安全
//!
//! _Requirements: 3.1, 3.2_

use compat_test::Comparator;

/// 测试 -e 短选项（匹配不存在的进程）
#[test]
fn test_echo_short_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_echo_short_no_match", &["-e", "xyznoexist"]);
}

/// 测试 --echo 长选项（匹配不存在的进程）
#[test]
fn test_echo_long_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_echo_long_no_match", &["--echo", "xyznoexist"]);
}

/// 测试 -e 配合 -c 计数模式
#[test]
fn test_echo_with_count() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_echo_with_count", &["-e", "-c", "xyznoexist"]);
}

/// 测试 --echo 配合 --count 长选项
#[test]
fn test_echo_long_with_count_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_echo_long_with_count_long",
        &["--echo", "--count", "xyznoexist"],
    );
}
