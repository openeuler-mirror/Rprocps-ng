//! free 默认输出兼容性测试

use compat_test::Comparator;

#[test]
fn test_default_output() {
    let mut comparator = Comparator::new("free");
    comparator.compare_all("test_default_output", &[]);
}
