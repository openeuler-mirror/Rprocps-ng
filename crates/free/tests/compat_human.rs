//! free -h/--human 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_human_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_human_short", &["-h"]);
}

#[test]
fn test_human_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_human_long", &["--human"]);
}
