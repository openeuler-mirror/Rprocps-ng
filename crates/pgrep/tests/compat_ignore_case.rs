//! pgrep -i/--ignore-case 选项兼容性测试
//!
//! 测试 -i 和 --ignore-case 选项的退出码、标准输出和标准错误
//! -i 选项使模式匹配忽略大小写
//!
//! _Requirements: 6_

use compat_test::Comparator;

// ============================================================================
// 需求 6: -i/--ignore-case 选项测试
// ============================================================================

/// 测试 -i 短选项（忽略大小写匹配）
#[test]
fn test_ignore_case_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_ignore_case_short", &["-i", "INIT"]);
}

/// 测试 --ignore-case 长选项（忽略大小写匹配）
#[test]
fn test_ignore_case_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_ignore_case_long", &["--ignore-case", "INIT"]);
}
