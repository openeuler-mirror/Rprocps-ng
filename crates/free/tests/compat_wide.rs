//! free -w/--wide 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_wide_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_wide_short", &["-w"]);
}

#[test]
fn test_wide_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_wide_long", &["--wide"]);
}
