//! free -l/--lohi 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_lohi_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_lohi_short", &["-l"]);
}

#[test]
fn test_lohi_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_lohi_long", &["--lohi"]);
}
