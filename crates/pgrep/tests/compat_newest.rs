//! pgrep -n/--newest 选项兼容性测试
//!
//! 测试 -n 和 --newest 选项的退出码、标准输出和标准错误
//! -n 选项只选择最新启动的进程
//!
//! _Requirements: 6_

use compat_test::Comparator;

// ============================================================================
// 需求 6: -n/--newest 选项测试
// ============================================================================

/// 测试 -n 短选项（选择最新进程）
#[test]
fn test_newest_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_newest_short", &["-n", "init"]);
}

/// 测试 --newest 长选项（选择最新进程）
#[test]
fn test_newest_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_newest_long", &["--newest", "init"]);
}
