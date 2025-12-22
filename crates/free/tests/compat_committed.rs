//! free -v/--committed 选项兼容性测试
//!
//! 注意：stdout 包含动态变化的 Committed_AS 值，使用 compare_stderr 忽略 stdout

use compat_test::Comparator;

#[test]
fn test_committed_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_stderr("test_committed_short", &["-v"]);
}

#[test]
fn test_committed_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_stderr("test_committed_long", &["--committed"]);
}
