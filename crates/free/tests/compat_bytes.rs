//! free -b/--bytes 选项兼容性测试

use compat_test::Comparator;

#[test]
fn test_bytes_short() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_bytes_short", &["-b"]);
}

#[test]
fn test_bytes_long() {
    let mut comparator = Comparator::new("free");
    comparator.compare_header("test_bytes_long", &["--bytes"]);
}
