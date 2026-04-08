//! pgrep -P/--parent 选项兼容性测试
//!
//! 测试 -P 和 --parent 选项的退出码、标准输出和标准错误
//! -P 选项按父进程 ID (PPID) 过滤进程
//!
//! _Requirements: 9_

use compat_test::Comparator;

/// 测试 -P 短选项（按父进程 ID 过滤）
/// 使用 PPID 1（init/systemd 的子进程）
#[test]
fn test_parent_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_parent_short", &["-P", "1", "."]);
}

/// 测试 --parent 长选项（按父进程 ID 过滤）
/// 使用 PPID 1
#[test]
fn test_parent_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_parent_long", &["--parent", "1", "."]);
}
