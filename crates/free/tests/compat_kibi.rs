//! free -k/--kibi 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_kibi_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_kibi_short", &["-k"]);
}

#[test]
fn test_kibi_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_kibi_long", &["--kibi"]);
}
