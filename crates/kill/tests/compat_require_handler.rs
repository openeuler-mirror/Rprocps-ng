//! kill -r/--require-handler 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_require_handler_short() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_require_handler_short", &["-r"]);
}

#[test]
fn test_require_handler_long() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_require_handler_long", &["--require-handler"]);
}
