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
//! 注意：使用不存在的进程名确保安全，避免误杀系统进程
//! 进程名必须小于等于 15 个字符，否则系统 pkill 会输出警告
//!
//! _Requirements: 10.1, 10.2_

use compat_test::Comparator;

// 使用一个不存在的进程名，长度不超过 15 个字符
const SAFE_PATTERN: &str = "xyznoexist";

/// 测试 -r 短选项（按运行状态 S 过滤）
/// S 状态表示可中断睡眠，是最常见的进程状态
#[test]
fn test_runstates_short_s() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_short_s", &["-r", "S", SAFE_PATTERN]);
}

/// 测试 --runstates 长选项（按运行状态 S 过滤）
#[test]
fn test_runstates_long_s() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_long_s", &["--runstates", "S", SAFE_PATTERN]);
}

/// 测试 -r 短选项（按运行状态 D 过滤）
/// D 状态表示不可中断睡眠（通常是等待 I/O）
#[test]
fn test_runstates_short_d() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_short_d", &["-r", "D", SAFE_PATTERN]);
}

/// 测试 --runstates 长选项（按运行状态 D 过滤）
#[test]
fn test_runstates_long_d() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_long_d", &["--runstates", "D", SAFE_PATTERN]);
}

/// 测试 -r 短选项（按运行状态 Z 过滤）
/// Z 状态表示僵尸进程
#[test]
fn test_runstates_short_z() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_short_z", &["-r", "Z", SAFE_PATTERN]);
}

/// 测试 --runstates 长选项（按运行状态 Z 过滤）
#[test]
fn test_runstates_long_z() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_long_z", &["--runstates", "Z", SAFE_PATTERN]);
}

/// 测试 -r 短选项（按运行状态 I 过滤）
/// I 状态表示空闲内核线程
#[test]
fn test_runstates_short_i() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_short_i", &["-r", "I", SAFE_PATTERN]);
}

/// 测试 --runstates 长选项（按运行状态 I 过滤）
#[test]
fn test_runstates_long_i() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_long_i", &["--runstates", "I", SAFE_PATTERN]);
}

/// 测试 -r 配合多个运行状态（逗号分隔）
#[test]
fn test_runstates_multiple() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_runstates_multiple", &["-r", "S,D", SAFE_PATTERN]);
}

/// 测试 --runstates 配合多个运行状态（逗号分隔）
#[test]
fn test_runstates_long_multiple() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_runstates_long_multiple",
        &["--runstates", "S,D", SAFE_PATTERN],
    );
}
