//! pgrep -A/--ignore-ancestors 选项兼容性测试
//!
//! 测试 -A 和 --ignore-ancestors 选项的退出码、标准输出和标准错误
//! -A 选项排除 pgrep 自身及其祖先进程（父进程、祖父进程等）
//!
//! _Requirements: 10_

use compat_test::Comparator;

/// 测试 -A 短选项（排除祖先进程）
#[test]
fn test_ignore_ancestors_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_ignore_ancestors_short", &["-A", "."]);
}

/// 测试 --ignore-ancestors 长选项（排除祖先进程）
#[test]
fn test_ignore_ancestors_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_ignore_ancestors_long", &["--ignore-ancestors", "."]);
}
