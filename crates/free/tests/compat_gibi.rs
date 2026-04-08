//! free -g/--gibi 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_gibi_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_gibi_short", &["-g"]);
}

#[test]
fn test_gibi_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_gibi_long", &["--gibi"]);
}
