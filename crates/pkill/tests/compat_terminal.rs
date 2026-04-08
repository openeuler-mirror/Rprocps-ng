//! pkill 终端过滤选项 -t/--terminal 兼容性测试
//!
//! 测试 -t 和 --terminal 选项，按控制终端 (TTY) 过滤进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 9.1, 9.2_

use compat_test::Comparator;

/// 测试 -t 短选项（按终端过滤）
/// 使用 ? 匹配没有控制终端的进程
#[test]
fn test_terminal_short_no_tty() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_short_no_tty",
        &["-c", "-t", "?", "xyznoexist"],
    );
}

/// 测试 --terminal 长选项（按终端过滤）
/// 使用 ? 匹配没有控制终端的进程
#[test]
fn test_terminal_long_no_tty() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_long_no_tty",
        &["-c", "--terminal", "?", "xyznoexist"],
    );
}

/// 测试 -t 短选项匹配存在的进程（无终端的进程）
#[test]
fn test_terminal_short_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_short_match",
        &["-c", "-t", "?", "^(init|systemd)$"],
    );
}

/// 测试 --terminal 长选项匹配存在的进程（无终端的进程）
#[test]
fn test_terminal_long_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_long_match",
        &["-c", "--terminal", "?", "^(init|systemd)$"],
    );
}

/// 测试 -t 短选项（使用 tty0）
#[test]
fn test_terminal_short_tty0() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_short_tty0",
        &["-c", "-t", "tty0", "xyznoexist"],
    );
}

/// 测试 --terminal 长选项（使用 tty0）
#[test]
fn test_terminal_long_tty0() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_long_tty0",
        &["-c", "--terminal", "tty0", "xyznoexist"],
    );
}

/// 测试 -t 短选项（使用 pts/0）
#[test]
fn test_terminal_short_pts0() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_short_pts0",
        &["-c", "-t", "pts/0", "xyznoexist"],
    );
}

/// 测试 --terminal 长选项（使用 pts/0）
#[test]
fn test_terminal_long_pts0() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_long_pts0",
        &["-c", "--terminal", "pts/0", "xyznoexist"],
    );
}

/// 测试 -t 配合多个终端（逗号分隔）
#[test]
fn test_terminal_multiple_ttys() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_multiple_ttys",
        &["-c", "-t", "?,tty0", "xyznoexist"],
    );
}

/// 测试 --terminal 配合多个终端（逗号分隔）
#[test]
fn test_terminal_long_multiple_ttys() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_terminal_long_multiple_ttys",
        &["-c", "--terminal", "?,tty0", "xyznoexist"],
    );
}
