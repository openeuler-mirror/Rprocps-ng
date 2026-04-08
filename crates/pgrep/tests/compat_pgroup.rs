//! pgrep -g/--pgroup 选项兼容性测试
//!
//! 测试 -g 和 --pgroup 选项的退出码、标准输出和标准错误
//! -g 选项按进程组 ID (PGID) 过滤进程
//!
//! _Requirements: 8_

use compat_test::Comparator;

/// 测试 -g 短选项（按进程组 ID 过滤）
#[test]
fn test_pgroup_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_pgroup_short", &["-g", "0", "init"]);
}

/// 测试 --pgroup 长选项（按进程组 ID 过滤）
#[test]
fn test_pgroup_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_pgroup_long", &["--pgroup", "0", "init"]);
}
