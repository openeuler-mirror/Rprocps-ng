//! pgrep -c/--count 选项兼容性测试
//!
//! 测试 -c 和 --count 选项
//!
//! _Requirements: 5_

use compat_test::Comparator;

/// 测试 -c 短选项
#[test]
fn test_count_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_count_short", &["-c", "init"]);
}

/// 测试 --count 长选项
#[test]
fn test_count_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_count_long", &["--count", "init"]);
}
