//! pgrep -a/--list-full 选项兼容性测试
//!
//! 测试 -a 和 --list-full 选项
//!
//! _Requirements: 5_

use compat_test::Comparator;

/// 测试 -a 短选项
#[test]
fn test_list_full_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_full_short", &["-a", "init"]);
}

/// 测试 --list-full 长选项
#[test]
fn test_list_full_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_full_long", &["--list-full", "init"]);
}
