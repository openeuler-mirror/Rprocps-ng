//! pgrep -t/--terminal 选项兼容性测试
//!
//! 测试 -t 和 --terminal 选项的退出码、标准输出和标准错误
//! -t 选项按控制终端 (TTY) 过滤进程
//!
//! _Requirements: 9_

use compat_test::Comparator;

/// 测试 -t 短选项（按终端过滤）
/// 使用 ? 匹配没有控制终端的进程
#[test]
fn test_terminal_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_terminal_short", &["-t", "?", "."]);
}

/// 测试 --terminal 长选项（按终端过滤）
/// 使用 ? 匹配没有控制终端的进程
#[test]
fn test_terminal_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_terminal_long", &["--terminal", "?", "."]);
}
