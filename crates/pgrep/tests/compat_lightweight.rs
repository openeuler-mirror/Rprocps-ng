//! pgrep -w/--lightweight 选项兼容性测试
//!
//! 测试 -w 和 --lightweight 选项
//!
//! _Requirements: 5_

use compat_test::Comparator;

/// 测试 -w 短选项
#[test]
fn test_lightweight_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_lightweight_short", &["-w", "init"]);
}

/// 测试 --lightweight 长选项
#[test]
fn test_lightweight_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_lightweight_long", &["--lightweight", "init"]);
}
