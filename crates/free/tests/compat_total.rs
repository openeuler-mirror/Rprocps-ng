//! free -t/--total 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_total_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_total_short", &["-t"]);
}

#[test]
fn test_total_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_total_long", &["--total"]);
}
