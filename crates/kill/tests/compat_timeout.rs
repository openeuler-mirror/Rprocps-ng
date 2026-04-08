//! kill --timeout 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_timeout_option() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_timeout_option", &["--timeout", "5000", "KILL"]);
}

#[test]
fn test_timeout_missing_arguments() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_timeout_missing_arguments", &["--timeout"]);
}
