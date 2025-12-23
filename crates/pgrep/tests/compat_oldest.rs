//! pgrep -o/--oldest 选项兼容性测试
//!
//! 测试 -o 和 --oldest 选项的退出码、标准输出和标准错误
//! -o 选项只选择最早启动的进程
//!
//! _Requirements: 6_

use compat_test::Comparator;

// ============================================================================
// 需求 6: -o/--oldest 选项测试
// ============================================================================

/// 测试 -o 短选项（选择最早进程）
#[test]
fn test_oldest_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_oldest_short", &["-o", "init"]);
}

/// 测试 --oldest 长选项（选择最早进程）
#[test]
fn test_oldest_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_oldest_long", &["--oldest", "init"]);
}
