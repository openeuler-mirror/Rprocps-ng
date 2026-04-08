//! pkill 帮助选项兼容性测试
//!
//! 测试 -h 和 --help 选项
//!
//! _Requirements: 1.1, 1.2_

use compat_test::Comparator;

/// 测试 -h 选项
#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_help_short", &["-h"]);
}

/// 测试 --help 选项
#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_help_long", &["--help"]);
}
