//! pgrep -O/--older 选项兼容性测试
//!
//! 测试 -O 和 --older 选项的退出码、标准输出和标准错误
//! -O 选项只选择启动时间超过指定秒数的进程
//!
//! _Requirements: 6_

use compat_test::Comparator;

// ============================================================================
// 需求 6: -O/--older 选项测试
// ============================================================================

/// 测试 -O 短选项（选择启动超过指定秒数的进程）
#[test]
fn test_older_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_older_short", &["-O", "1", "init"]);
}

/// 测试 --older 长选项（选择启动超过指定秒数的进程）
#[test]
fn test_older_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_all("test_older_long", &["--older", "1", "init"]);
}
