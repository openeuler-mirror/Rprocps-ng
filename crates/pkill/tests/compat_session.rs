//! pkill 会话 ID 过滤选项 -s/--session 兼容性测试
//!
//! 测试 -s 和 --session 选项，按会话 ID 过滤进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 8.3, 8.4_

use compat_test::Comparator;

/// 测试 -s 短选项（会话 ID 0 表示当前会话）
#[test]
fn test_session_short_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_session_short_zero", &["-c", "-s", "0", "xyznoexist"]);
}

/// 测试 --session 长选项（会话 ID 0）
#[test]
fn test_session_long_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_session_long_zero",
        &["-c", "--session", "0", "xyznoexist"],
    );
}

/// 测试 -s 短选项（会话 ID 1）
#[test]
fn test_session_short_one() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_session_short_one", &["-c", "-s", "1", "xyznoexist"]);
}

/// 测试 --session 长选项（会话 ID 1）
#[test]
fn test_session_long_one() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_session_long_one",
        &["-c", "--session", "1", "xyznoexist"],
    );
}

/// 测试 -s 匹配存在的进程（会话 1 的进程）
#[test]
fn test_session_match_session_one() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_session_match_session_one",
        &["-c", "-s", "1", "^(init|systemd)$"],
    );
}

/// 测试 --session 匹配存在的进程
#[test]
fn test_session_long_match_session_one() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_session_long_match_session_one",
        &["-c", "--session", "1", "^(init|systemd)$"],
    );
}

/// 测试 -s 配合多个会话 ID（逗号分隔）
#[test]
fn test_session_multiple_sids() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_session_multiple_sids",
        &["-c", "-s", "0,1", "xyznoexist"],
    );
}

/// 测试 --session 配合多个会话 ID（逗号分隔）
#[test]
fn test_session_long_multiple_sids() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_session_long_multiple_sids",
        &["-c", "--session", "0,1", "xyznoexist"],
    );
}
