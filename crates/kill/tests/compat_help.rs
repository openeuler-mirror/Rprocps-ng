//! kill -h/--help 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_help_short", &["-h"]);
}

#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_help_long", &["--help"]);
}
