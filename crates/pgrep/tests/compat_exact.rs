//! pgrep -x/--exact 选项兼容性测试
//!
//! 测试 -x 和 --exact 选项的退出码、标准输出和标准错误
//! -x 选项要求模式精确匹配整个进程名
//!
//! _Requirements: 6_

use compat_test::Comparator;

// ============================================================================
// 需求 6: -x/--exact 选项测试
// ============================================================================

/// 测试 -x 短选项（精确匹配进程名）
#[test]
fn test_exact_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_exact_short", &["-x", "init"]);
}

/// 测试 --exact 长选项（精确匹配进程名）
#[test]
fn test_exact_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_exact_long", &["--exact", "init"]);
}
