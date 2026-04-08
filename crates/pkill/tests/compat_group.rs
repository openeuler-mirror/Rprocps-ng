//! pkill 真实组 ID 过滤选项 -G/--group 兼容性测试
//!
//! 测试 -G 和 --group 选项，按真实组 ID 过滤进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 7.1, 7.2_

use compat_test::Comparator;

/// 测试 -G 短选项（数字 ID）
#[test]
fn test_group_short_numeric() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_group_short_numeric", &["-c", "-G", "0", "xyznoexist"]);
}

/// 测试 --group 长选项（数字 ID）
#[test]
fn test_group_long_numeric() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_group_long_numeric",
        &["-c", "--group", "0", "xyznoexist"],
    );
}

/// 测试 -G 短选项（组名）
#[test]
fn test_group_short_groupname() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_group_short_groupname",
        &["-c", "-G", "root", "xyznoexist"],
    );
}

/// 测试 --group 长选项（组名）
#[test]
fn test_group_long_groupname() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_group_long_groupname",
        &["-c", "--group", "root", "xyznoexist"],
    );
}

/// 测试 -G 匹配存在的进程（root 组的 init/systemd）
#[test]
fn test_group_match_root_process() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_group_match_root_process",
        &["-c", "-G", "root", "^(init|systemd)$"],
    );
}

/// 测试 --group 匹配存在的进程
#[test]
fn test_group_long_match_root_process() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_group_long_match_root_process",
        &["-c", "--group", "0", "^(init|systemd)$"],
    );
}

/// 测试 -G 配合多个组 ID（逗号分隔）
#[test]
fn test_group_multiple_groups() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_group_multiple_groups",
        &["-c", "-G", "0,1", "xyznoexist"],
    );
}

/// 测试 --group 配合多个组名（逗号分隔）
#[test]
fn test_group_long_multiple_groupnames() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_group_long_multiple_groupnames",
        &["-c", "--group", "root,daemon", "xyznoexist"],
    );
}
