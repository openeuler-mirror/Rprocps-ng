//! pkill 进程组 ID 过滤选项 -g/--pgroup 兼容性测试
//!
//! 测试 -g 和 --pgroup 选项，按进程组 ID 过滤进程
//! 配合 -c 计数模式确保安全（不实际发送信号）
//!
//! _Requirements: 7.3, 7.4_

use compat_test::Comparator;

/// 测试 -g 短选项（进程组 ID 0 表示当前进程组）
#[test]
fn test_pgroup_short_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_pgroup_short_zero", &["-c", "-g", "0", "xyznoexist"]);
}

/// 测试 --pgroup 长选项（进程组 ID 0）
#[test]
fn test_pgroup_long_zero() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pgroup_long_zero",
        &["-c", "--pgroup", "0", "xyznoexist"],
    );
}

/// 测试 -g 短选项（进程组 ID 1）
#[test]
fn test_pgroup_short_one() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_pgroup_short_one", &["-c", "-g", "1", "xyznoexist"]);
}

/// 测试 --pgroup 长选项（进程组 ID 1）
#[test]
fn test_pgroup_long_one() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pgroup_long_one",
        &["-c", "--pgroup", "1", "xyznoexist"],
    );
}

/// 测试 -g 匹配存在的进程（进程组 1 的 init/systemd）
#[test]
fn test_pgroup_match_init_process() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pgroup_match_init_process",
        &["-c", "-g", "1", "^(init|systemd)$"],
    );
}

/// 测试 --pgroup 匹配存在的进程
#[test]
fn test_pgroup_long_match_init_process() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pgroup_long_match_init_process",
        &["-c", "--pgroup", "1", "^(init|systemd)$"],
    );
}

/// 测试 -g 配合多个进程组 ID（逗号分隔）
#[test]
fn test_pgroup_multiple_pgroups() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pgroup_multiple_pgroups",
        &["-c", "-g", "0,1", "xyznoexist"],
    );
}

/// 测试 --pgroup 配合多个进程组 ID（逗号分隔）
#[test]
fn test_pgroup_long_multiple_pgroups() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pgroup_long_multiple_pgroups",
        &["-c", "--pgroup", "0,1", "xyznoexist"],
    );
}
