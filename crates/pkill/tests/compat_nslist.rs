//! pkill --nslist 选项兼容性测试
//!
//! 测试 --nslist 选项
//! --nslist 选项指定要匹配的命名空间类型列表
//! 必须与 --ns 选项一起使用
//!
//! 支持的命名空间类型: ipc, mnt, net, pid, user, uts
//!
//! 注意：使用 --signal 0 确保安全（信号0不会杀死进程，只检查进程是否存在）
//! 进程列表是动态变化的，使用 compare_stderr 忽略 stdout
//!
//! _Requirements: 16.2_

use compat_test::Comparator;

/// 测试 --nslist 选项（单个命名空间类型 - ipc）
/// 使用 --signal 0 确保安全（不实际杀死进程）
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_nslist_ipc() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_ipc",
        &["--signal", "0", "-c", "--nslist", "ipc", "--ns", &pid, "."],
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - mnt）
#[test]
fn test_nslist_mnt() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_mnt",
        &["--signal", "0", "-c", "--nslist", "mnt", "--ns", &pid, "."],
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - net）
#[test]
fn test_nslist_net() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_net",
        &["--signal", "0", "-c", "--nslist", "net", "--ns", &pid, "."],
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - pid）
#[test]
fn test_nslist_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_pid",
        &["--signal", "0", "-c", "--nslist", "pid", "--ns", &pid, "."],
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - user）
#[test]
fn test_nslist_user() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_user",
        &["--signal", "0", "-c", "--nslist", "user", "--ns", &pid, "."],
    );
}

/// 测试 --nslist 选项（单个命名空间类型 - uts）
#[test]
fn test_nslist_uts() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_uts",
        &["--signal", "0", "-c", "--nslist", "uts", "--ns", &pid, "."],
    );
}

/// 测试 --nslist 选项（多个命名空间类型）
#[test]
fn test_nslist_multiple() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_multiple",
        &[
            "--signal",
            "0",
            "-c",
            "--nslist",
            "ipc,net,pid",
            "--ns",
            &pid,
            ".",
        ],
    );
}

/// 测试 --nslist 选项（所有命名空间类型）
#[test]
fn test_nslist_all() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_all",
        &[
            "--signal",
            "0",
            "-c",
            "--nslist",
            "ipc,mnt,net,pid,user,uts",
            "--ns",
            &pid,
            ".",
        ],
    );
}

/// 测试 --nslist 选项（匹配不存在的进程）
#[test]
fn test_nslist_no_match() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_nslist_no_match",
        &[
            "--signal",
            "0",
            "-c",
            "--nslist",
            "pid",
            "--ns",
            &pid,
            "xyznoexist",
        ],
    );
}

/// 测试 --nslist 选项配合 -e 显示模式
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_nslist_with_echo() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_nslist_with_echo",
        &[
            "--signal", "0", "-c", "-e", "--nslist", "pid", "--ns", &pid, ".",
        ],
    );
}
