//! pgrep -G/--group 选项兼容性测试
//!
//! 测试 -G 和 --group 选项的退出码、标准输出和标准错误
//! -G 选项按真实组 ID (GID) 过滤进程
//!
//! _Requirements: 8_

use compat_test::Comparator;

/// 测试 -G 短选项（按 GID 过滤）
#[test]
fn test_group_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_group_short", &["-G", "0", "init"]);
}

/// 测试 --group 长选项（按 GID 过滤）
#[test]
fn test_group_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_group_long", &["--group", "0", "init"]);
}

/// 测试 -G 选项使用组名（root）
#[test]
fn test_group_name() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_group_name", &["-G", "root", "init"]);
}
