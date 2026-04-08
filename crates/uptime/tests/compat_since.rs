//! uptime -s/--since 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_since_short() {
    let mut comparator = Comparator::new("uptime");
    comparator.compare_header("test_since_short", &["-s"]);
}

#[test]
fn test_since_long() {
    let mut comparator = Comparator::new("uptime");
    comparator.compare_header("test_since_long", &["--since"]);
}
