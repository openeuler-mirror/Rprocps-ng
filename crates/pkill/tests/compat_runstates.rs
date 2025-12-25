//! pkill 运行状态过滤选项 -r/--runstates 兼容性测试
//!
//! 测试 -r 和 --runstates 选项，按进程运行状态过滤进程
//!
//! 进程状态说明：
//! - S: 可中断睡眠 (Sleeping)
//! - D: 不可中断睡眠 (Disk sleep)
//! - Z: 僵尸进程 (Zombie)
//! - I: 空闲内核线程 (Idle)
//!
//! 警告：pkill 的 -c 选项只是显示计数，仍然会发送信号杀掉进程！
//! 因此所有测试必须使用不存在的进程名，避免误杀系统进程。
//!
//! _Requirements: 10.1, 10.2_

use compat_test::Comparator;

// 使用一个绝对不会存在的进程名，避免误杀任何进程
const SAFE_PATTERN: &str = "xyzpkilltest_nonexistent_process_12345";

/// 测试 -r 短选项（按运行状态 S 过滤）
/// S 状态表示可中断睡眠，是最常见的进程状态
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_short_s() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_short_s", &["-r", "S", SAFE_PATTERN]);
}

/// 测试 --runstates 长选项（按运行状态 S 过滤）
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_long_s() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_long_s", &["--runstates", "S", SAFE_PATTERN]);
}

/// 测试 -r 短选项（按运行状态 D 过滤）
/// D 状态表示不可中断睡眠（通常是等待 I/O）
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_short_d() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_short_d", &["-r", "D", SAFE_PATTERN]);
}

/// 测试 --runstates 长选项（按运行状态 D 过滤）
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_long_d() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_long_d", &["--runstates", "D", SAFE_PATTERN]);
}

/// 测试 -r 短选项（按运行状态 Z 过滤）
/// Z 状态表示僵尸进程
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_short_z() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_short_z", &["-r", "Z", SAFE_PATTERN]);
}

/// 测试 --runstates 长选项（按运行状态 Z 过滤）
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_long_z() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_long_z", &["--runstates", "Z", SAFE_PATTERN]);
}

/// 测试 -r 短选项（按运行状态 I 过滤）
/// I 状态表示空闲内核线程
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_short_i() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_short_i", &["-r", "I", SAFE_PATTERN]);
}

/// 测试 --runstates 长选项（按运行状态 I 过滤）
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_long_i() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_long_i", &["--runstates", "I", SAFE_PATTERN]);
}

/// 测试 -r 配合多个运行状态（逗号分隔）
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_multiple() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all("test_runstates_multiple", &["-r", "S,D", SAFE_PATTERN]);
}

/// 测试 --runstates 配合多个运行状态（逗号分隔）
/// 使用不存在的进程名确保安全
#[test]
fn test_runstates_long_multiple() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_all(
        "test_runstates_long_multiple",
        &["--runstates", "S,D", SAFE_PATTERN],
    );
}
