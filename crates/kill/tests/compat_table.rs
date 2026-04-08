//! kill -L/--table 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_table_short() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_table_short", &["-L"]);
}

#[test]
fn test_table_long() {
    let mut comparator = Comparator::new("kill");
    comparator.compare_header("test_table_long", &["--table"]);
}
