//! pgrep -v/--inverse 选项兼容性测试
//!
//! 测试 -v 和 --inverse 选项的退出码、标准输出和标准错误
//! -v 选项反转匹配结果，选择不匹配模式的进程
//!
//! _Requirements: 6_

use compat_test::Comparator;

// ============================================================================
// 需求 6: -v/--inverse 选项测试
// ============================================================================

/// 测试 -v 短选项（反转匹配）
/// 使用 -A 选项排除祖先进程
#[test]
fn test_inverse_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_inverse_short", &["-v", "-A", "init"]);
}

/// 测试 --inverse 长选项（反转匹配）
/// 使用 -A 选项排除祖先进程
#[test]
fn test_inverse_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_inverse_long", &["--inverse", "-A", "init"]);
}
