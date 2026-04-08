//! pgrep -f/--full 选项兼容性测试
//!
//! 测试 -f 和 --full 选项的退出码、标准输出和标准错误
//! -f 选项使用完整命令行进行匹配，而不仅仅是进程名
//!
//! _Requirements: 6_

use compat_test::Comparator;

// ============================================================================
// ============================================================================

/// 测试 -f 短选项（使用完整命令行匹配）
#[test]
fn test_full_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_full_short", &["-f", "init"]);
}

/// 测试 --full 长选项（使用完整命令行匹配）
#[test]
fn test_full_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_full_long", &["--full", "init"]);
}
