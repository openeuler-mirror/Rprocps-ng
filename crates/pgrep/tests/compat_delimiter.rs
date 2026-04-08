//! pgrep -d/--delimiter 选项兼容性测试
//!
//! 测试 -d 和 --delimiter 选项
//!
//! _Requirements: 5_

use compat_test::Comparator;

/// 测试 -d 短选项
#[test]
fn test_delimiter_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_delimiter_short", &["-d", ",", "init"]);
}

/// 测试 --delimiter 长选项
#[test]
fn test_delimiter_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_delimiter_long", &["--delimiter", ",", "init"]);
}
