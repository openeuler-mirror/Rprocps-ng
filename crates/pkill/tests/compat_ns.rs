//! pkill --ns 选项兼容性测试
//!
//! 测试 --ns 选项
//! --ns 选项匹配与指定 PID 在同一命名空间的进程
//!
//! 注意：使用 --signal 0 确保安全（信号0不会杀死进程，只检查进程是否存在）
//! 进程列表是动态变化的，使用 compare_stderr 忽略 stdout
//!
//! _Requirements: 16.1_

use compat_test::Comparator;

/// 测试 --ns 选项（使用当前进程的 PID）
/// 使用 --signal 0 确保安全（不实际杀死进程）
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_ns() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr("test_ns", &["--signal", "0", "-c", "--ns", &pid, "."]);
}

/// 测试 --ns 选项（匹配不存在的进程）
#[test]
fn test_ns_no_match() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_ns_no_match",
        &["--signal", "0", "-c", "--ns", &pid, "xyznoexist"],
    );
}

/// 测试 --ns 选项配合 -e 显示模式
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_ns_with_echo() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_ns_with_echo",
        &["--signal", "0", "-c", "-e", "--ns", &pid, "."],
    );
}

/// 测试 --ns 选项（使用无效的 PID）
#[test]
fn test_ns_invalid_pid() {
    let mut comparator = Comparator::new("pkill");
    // 使用一个非常大的 PID，几乎不可能存在
    comparator.compare_header(
        "test_ns_invalid_pid",
        &["--signal", "0", "-c", "--ns", "999999999", "xyznoexist"],
    );
}
