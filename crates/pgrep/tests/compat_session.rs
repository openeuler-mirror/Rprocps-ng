//! pgrep -s/--session 选项兼容性测试
//!
//! 测试 -s 和 --session 选项的退出码、标准输出和标准错误
//! -s 选项按会话 ID (SID) 过滤进程
//!
//! _Requirements: 9_

use compat_test::Comparator;

/// 测试 -s 短选项（按会话 ID 过滤）
/// 使用会话 ID 0（匹配当前会话的进程）
#[test]
fn test_session_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_session_short", &["-s", "0", "."]);
}

/// 测试 --session 长选项（按会话 ID 过滤）
/// 使用会话 ID 0
#[test]
fn test_session_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_session_long", &["--session", "0", "."]);
}
