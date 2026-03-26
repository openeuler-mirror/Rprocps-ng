//! uptime -p/--pretty 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_pretty_short() {
    let mut comparator = Comparator::new("uptime");
    comparator.compare_header("test_pretty_short", &["-p"]);
}

#[test]
fn test_pretty_long() {
    let mut comparator = Comparator::new("uptime");
    comparator.compare_header("test_pretty_long", &["--pretty"]);
}
