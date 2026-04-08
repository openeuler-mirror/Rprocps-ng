//! pgrep -U/--uid 选项兼容性测试
//!
//! 测试 -U 和 --uid 选项的退出码、标准输出和标准错误
//! -U 选项按真实用户 ID (UID) 过滤进程
//!
//! _Requirements: 7_

use compat_test::Comparator;

/// 测试 -U 短选项（按 UID 过滤）
#[test]
fn test_uid_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_uid_short", &["-U", "0", "init"]);
}

/// 测试 --uid 长选项（按 UID 过滤）
#[test]
fn test_uid_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_uid_long", &["--uid", "0", "init"]);
}

/// 测试 -U 选项使用用户名（root）
#[test]
fn test_uid_name() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_uid_name", &["-U", "root", "init"]);
}
