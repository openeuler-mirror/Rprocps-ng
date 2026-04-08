//! free --tera 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_tera_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_tera_long", &["--tera"]);
}
