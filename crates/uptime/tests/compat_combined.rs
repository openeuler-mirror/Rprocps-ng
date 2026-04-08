//! uptime 组合选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_pretty_and_since() {
    let mut comparator = Comparator::new("uptime");
    // 同时提供 -p 和 -s，观察优先级是否与原生一致
    comparator.compare_header("test_pretty_and_since", &["-p", "-s"]);
}

#[test]
fn test_since_and_pretty() {
    let mut comparator = Comparator::new("uptime");
    comparator.compare_header("test_since_and_pretty", &["-s", "-p"]);
}
