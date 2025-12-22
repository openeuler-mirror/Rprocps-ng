//! pgrep -r/--runstates 选项兼容性测试
//!
//! 测试 -r 和 --runstates 选项的退出码、标准输出和标准错误
//! -r 选项按进程运行状态过滤进程
//!
//! 进程状态说明：
//! - S: 可中断睡眠 (Sleeping)
//! - D: 不可中断睡眠 (Disk sleep)
//! - Z: 僵尸进程 (Zombie)
//!
//! 注意：不测试 R 状态，因为进程状态太短暂，结果不稳定
//! 进程状态是高度动态的，stdout 包含动态进程列表，使用 compare_stderr 忽略 stdout
//!
//! _Requirements: 10_

use compat_test::Comparator;

/// 测试 -r 选项（按运行状态 S 过滤）
/// S 状态表示可中断睡眠，是最常见的进程状态
/// 使用 compare_stderr 忽略动态的进程列表
#[test]
fn test_runstates_s() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_runstates_s", &["-r", "S", "."]);
}

/// 测试 -r 选项（按运行状态 D 过滤）
/// D 状态表示不可中断睡眠（通常是等待 I/O）
/// 使用 compare_stderr 忽略动态的进程列表
#[test]
fn test_runstates_d() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_runstates_d", &["-r", "D", "."]);
}

/// 测试 -r 选项（按运行状态 Z 过滤）
/// Z 状态表示僵尸进程
/// 使用 compare_stderr 忽略动态的进程列表
#[test]
fn test_runstates_z() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_runstates_z", &["-r", "Z", "."]);
}
