//! pkill 信号选项兼容性测试
//!
//! 测试 --signal、-9、-TERM、-SIGKILL 等信号选项
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

use compat_test::Comparator;

/// 测试 --signal TERM 信号名称
#[test]
fn test_signal_term_name() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_signal_term_name",
        &["--signal", "TERM", "-c", "xyznoexist"],
    );
}

/// 测试 --signal 15 信号编号
#[test]
fn test_signal_number() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_signal_number",
        &["--signal", "15", "-c", "xyznoexist"],
    );
}

/// 测试 -9 传统短格式 (SIGKILL)
#[test]
fn test_signal_9_short() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_signal_9_short", &["-9", "-c", "xyznoexist"]);
}

/// 测试 -TERM 信号名称短格式
#[test]
fn test_signal_term_short() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_signal_term_short", &["-TERM", "-c", "xyznoexist"]);
}

/// 测试 -SIGKILL 带 SIG 前缀格式
#[test]
fn test_signal_sigkill_prefix() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_signal_sigkill_prefix",
        &["-SIGKILL", "-c", "xyznoexist"],
    );
}

/// 测试 --signal KILL 信号名称
#[test]
fn test_signal_kill_name() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_signal_kill_name",
        &["--signal", "KILL", "-c", "xyznoexist"],
    );
}

/// 测试 --signal 9 信号编号 (SIGKILL)
#[test]
fn test_signal_9_number() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_signal_9_number",
        &["--signal", "9", "-c", "xyznoexist"],
    );
}

/// 测试 -HUP 信号名称短格式
#[test]
fn test_signal_hup_short() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_signal_hup_short", &["-HUP", "-c", "xyznoexist"]);
}

/// 测试 --signal SIGHUP 带 SIG 前缀
#[test]
fn test_signal_sighup_prefix() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_signal_sighup_prefix",
        &["--signal", "SIGHUP", "-c", "xyznoexist"],
    );
}

/// 测试 -1 信号编号短格式 (SIGHUP)
#[test]
fn test_signal_1_short() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_signal_1_short", &["-1", "-c", "xyznoexist"]);
}
