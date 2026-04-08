//! kill -a/--all 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_all_short() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_all_short", &["-a"]);
}

#[test]
fn test_all_long() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_all_long", &["--all"]);
}
