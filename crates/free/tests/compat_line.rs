//! free -L/--line 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_line_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_all("test_line_short", &["-L"]);
}

#[test]
fn test_line_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_all("test_line_long", &["--line"]);
}
