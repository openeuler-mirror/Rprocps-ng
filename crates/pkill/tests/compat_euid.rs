//! pkill 有效用户 ID 过滤选项 -u/--euid 兼容性测试
//!
//! 测试 -u 和 --euid 选项，按有效用户 ID 过滤进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 6.1, 6.2, 6.5_

use compat_test::Comparator;

/// 测试 -u 短选项（数字 ID）
#[test]
fn test_euid_short_numeric() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_euid_short_numeric", &["-c", "-u", "0", "xyznoexist"]);
}

/// 测试 --euid 长选项（数字 ID）
#[test]
fn test_euid_long_numeric() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_euid_long_numeric",
        &["-c", "--euid", "0", "xyznoexist"],
    );
}

/// 测试 -u 短选项（用户名）
#[test]
fn test_euid_short_username() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_euid_short_username",
        &["-c", "-u", "root", "xyznoexist"],
    );
}

/// 测试 --euid 长选项（用户名）
#[test]
fn test_euid_long_username() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_euid_long_username",
        &["-c", "--euid", "root", "xyznoexist"],
    );
}

/// 测试 -u 匹配存在的进程（root 用户的 init/systemd）
#[test]
fn test_euid_match_root_process() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_euid_match_root_process",
        &["-c", "-u", "root", "^(init|systemd)$"],
    );
}

/// 测试 --euid 匹配存在的进程
#[test]
fn test_euid_long_match_root_process() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_euid_long_match_root_process",
        &["-c", "--euid", "0", "^(init|systemd)$"],
    );
}

/// 测试 -u 配合多个用户 ID（逗号分隔）
#[test]
fn test_euid_multiple_users() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_euid_multiple_users",
        &["-c", "-u", "0,1", "xyznoexist"],
    );
}

/// 测试 --euid 配合多个用户名（逗号分隔）
#[test]
fn test_euid_long_multiple_usernames() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_euid_long_multiple_usernames",
        &["-c", "--euid", "root,daemon", "xyznoexist"],
    );
}
