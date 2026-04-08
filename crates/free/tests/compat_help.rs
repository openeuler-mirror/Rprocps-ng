//! free --help 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_help_long", &["--help"]);
}
