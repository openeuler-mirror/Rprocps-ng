//! free --peta 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_peta_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_peta_long", &["--peta"]);
}
