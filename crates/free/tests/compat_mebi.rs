//! free -m/--mebi 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_mebi_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_mebi_short", &["-m"]);
}

#[test]
fn test_mebi_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_mebi_long", &["--mebi"]);
}
