//! uptime 默认输出兼容性测试

use compat_test::Comparator;

#[test]
fn test_default_output() {
    let mut comparator = Comparator::new("uptime");
    // uptime 输出只有一行，使用 compare_header 比较该行
    // 注意：由于包含当前时间和负载，可能会因为运行时间差导致微小不一致
    comparator.compare_header("test_default_output", &[]);
}
