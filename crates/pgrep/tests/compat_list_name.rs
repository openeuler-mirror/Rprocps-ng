//! pgrep -l/--list-name 选项兼容性测试
//!
//! 测试 -l 和 --list-name 选项
//!
//! _Requirements: 5_

use compat_test::Comparator;

/// 测试 -l 短选项
#[test]
fn test_list_name_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_name_short", &["-l", "init"]);
}

/// 测试 --list-name 长选项
#[test]
fn test_list_name_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_list_name_long", &["--list-name", "init"]);
}
