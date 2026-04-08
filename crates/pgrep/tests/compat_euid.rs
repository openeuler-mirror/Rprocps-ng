//! pgrep -u/--euid 选项兼容性测试
//!
//! 测试 -u 和 --euid 选项的退出码、标准输出和标准错误
//! -u 选项按有效用户 ID (EUID) 过滤进程
//!
//! _Requirements: 7_

use compat_test::Comparator;

/// 测试 -u 短选项（按 EUID 过滤）
#[test]
fn test_euid_short() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_euid_short", &["-u", "0", "init"]);
}

/// 测试 --euid 长选项（按 EUID 过滤）
#[test]
fn test_euid_long() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_euid_long", &["--euid", "0", "init"]);
}

/// 测试 -u 选项使用用户名（root）
#[test]
fn test_euid_name() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_euid_name", &["-u", "root", "init"]);
}
