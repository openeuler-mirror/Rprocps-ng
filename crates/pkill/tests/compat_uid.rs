//! pkill 真实用户 ID 过滤选项 -U/--uid 兼容性测试
//!
//! 测试 -U 和 --uid 选项，按真实用户 ID 过滤进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 6.3, 6.4_

use compat_test::Comparator;

/// 测试 -U 短选项（数字 ID）
#[test]
fn test_uid_short_numeric() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_uid_short_numeric", &["-c", "-U", "0", "xyznoexist"]);
}

/// 测试 --uid 长选项（数字 ID）
#[test]
fn test_uid_long_numeric() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_uid_long_numeric", &["-c", "--uid", "0", "xyznoexist"]);
}

/// 测试 -U 短选项（用户名）
#[test]
fn test_uid_short_username() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_uid_short_username",
        &["-c", "-U", "root", "xyznoexist"],
    );
}

/// 测试 --uid 长选项（用户名）
#[test]
fn test_uid_long_username() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_uid_long_username",
        &["-c", "--uid", "root", "xyznoexist"],
    );
}

/// 测试 -U 匹配存在的进程（root 用户的 init/systemd）
#[test]
fn test_uid_match_root_process() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_uid_match_root_process",
        &["-c", "-U", "root", "^(init|systemd)$"],
    );
}

/// 测试 --uid 匹配存在的进程
#[test]
fn test_uid_long_match_root_process() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_uid_long_match_root_process",
        &["-c", "--uid", "0", "^(init|systemd)$"],
    );
}

/// 测试 -U 配合多个用户 ID（逗号分隔）
#[test]
fn test_uid_multiple_users() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_uid_multiple_users",
        &["-c", "-U", "0,1", "xyznoexist"],
    );
}

/// 测试 --uid 配合多个用户名（逗号分隔）
#[test]
fn test_uid_long_multiple_usernames() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_uid_long_multiple_usernames",
        &["-c", "--uid", "root,daemon", "xyznoexist"],
    );
}
