//! free -c/--count 和 -s/--seconds 选项兼容性测试
//!
//! 注意：-s -c 组合测试的 stdout 包含动态内存值，使用 compare_stderr 忽略 stdout

use compat_test::Comparator;

#[test]
fn test_count_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_count_short", &["-c", "1"]);
}

#[test]
fn test_count_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_count_long", &["--count", "1"]);
}

#[test]
fn test_seconds_count_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_stderr("test_seconds_count_short", &["-s", "1", "-c", "2"]);
}

#[test]
fn test_seconds_count_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_stderr(
        "test_seconds_count_long",
        &["--seconds", "1", "--count", "2"],
    );
}
