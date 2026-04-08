//! kill -q/--queue 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_queue_short_option() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_queue_short_option", &["-q", "42"]);
}

#[test]
fn test_queue_long_option() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_queue_long_option", &["--queue", "100"]);
}
