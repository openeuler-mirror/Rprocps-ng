//! pkill 父进程 ID 过滤选项 -P/--parent 兼容性测试
//!
//! 测试 -P 和 --parent 选项，按父进程 ID 过滤进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 8.1, 8.2_

use compat_test::Comparator;

/// 测试 -P 短选项（父进程 ID 1，即 init/systemd 的子进程）
#[test]
fn test_parent_short_one() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_parent_short_one", &["-c", "-P", "1", "xyznoexist"]);
}

/// 测试 --parent 长选项（父进程 ID 1）
#[test]
fn test_parent_long_one() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_parent_long_one",
        &["-c", "--parent", "1", "xyznoexist"],
    );
}

/// 测试 -P 短选项（父进程 ID 0，即内核线程的父进程）
#[test]
fn test_parent_short_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_parent_short_zero", &["-c", "-P", "0", "xyznoexist"]);
}

/// 测试 --parent 长选项（父进程 ID 0）
#[test]
fn test_parent_long_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_parent_long_zero",
        &["-c", "--parent", "0", "xyznoexist"],
    );
}

/// 测试 -P 匹配存在的进程（父进程为 1 的进程）
/// 使用 systemd 作为匹配模式，避免匹配过多进程
#[test]
fn test_parent_match_init_children() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_parent_match_init_children",
        &["-c", "-P", "1", "systemd"],
    );
}

/// 测试 --parent 匹配存在的进程
/// 使用 systemd 作为匹配模式，避免匹配过多进程
#[test]
fn test_parent_long_match_init_children() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_parent_long_match_init_children",
        &["-c", "--parent", "1", "systemd"],
    );
}

/// 测试 -P 配合多个父进程 ID（逗号分隔）
#[test]
fn test_parent_multiple_ppids() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_parent_multiple_ppids",
        &["-c", "-P", "0,1", "xyznoexist"],
    );
}

/// 测试 --parent 配合多个父进程 ID（逗号分隔）
#[test]
fn test_parent_long_multiple_ppids() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_parent_long_multiple_ppids",
        &["-c", "--parent", "0,1", "xyznoexist"],
    );
}
