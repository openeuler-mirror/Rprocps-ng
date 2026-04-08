//! pkill -F/--pidfile 选项兼容性测试
//!
//! 测试 -F 和 --pidfile 选项，从 PID 文件读取进程 ID
//!
//! 注意：使用 -c 计数模式确保安全，避免误杀系统进程
//!
//! _Requirements: 11.1, 11.2_

use compat_test::Comparator;
use std::fs;
use std::io::Write;
use std::process;

// 使用一个不存在的进程名，长度不超过 15 个字符
const SAFE_PATTERN: &str = "xyznoexist";

/// 创建临时 PID 文件
fn create_temp_pidfile(content: &str) -> String {
    let path = format!("/tmp/pkill_pidfile_test_{}.pid", process::id());
    let mut file = fs::File::create(&path).expect("无法创建临时 PID 文件");
    file.write_all(content.as_bytes())
        .expect("无法写入 PID 文件");
    path
}

/// 删除临时 PID 文件
fn remove_temp_pidfile(path: &str) {
    let _ = fs::remove_file(path);
}

/// 测试 -F 短选项（使用 -c 计数模式确保安全）
#[test]
fn test_pidfile_short() {
    // 使用 PID 1（init/systemd）作为测试目标
    let pidfile = create_temp_pidfile("1\n");

    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_pidfile_short", &["-c", "-F", &pidfile, SAFE_PATTERN]);

    remove_temp_pidfile(&pidfile);
}

/// 测试 --pidfile 长选项（使用 -c 计数模式确保安全）
#[test]
fn test_pidfile_long() {
    // 使用 PID 1（init/systemd）作为测试目标
    let pidfile = create_temp_pidfile("1\n");

    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pidfile_long",
        &["-c", "--pidfile", &pidfile, SAFE_PATTERN],
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项（PID 文件不存在）
/// 使用 compare_stdout 忽略 stderr 路径差异
#[test]
fn test_pidfile_not_exist() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pidfile_not_exist",
        &["-c", "-F", "/nonexistent/path/to/pidfile.pid", SAFE_PATTERN],
    );
}

/// 测试 -F 选项（PID 文件为空）
/// 使用 compare_stdout 忽略 stderr 路径差异
#[test]
fn test_pidfile_empty() {
    let pidfile = create_temp_pidfile("");

    let mut comparator = Comparator::new("pkill");
    comparator.compare_header("test_pidfile_empty", &["-c", "-F", &pidfile, SAFE_PATTERN]);

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项（PID 文件包含无效内容）
/// 使用 compare_stdout 忽略 stderr 路径差异
#[test]
fn test_pidfile_invalid_content() {
    let pidfile = create_temp_pidfile("invalid\n");

    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pidfile_invalid_content",
        &["-c", "-F", &pidfile, SAFE_PATTERN],
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项（PID 文件包含多个 PID）
/// 只有第一行的 PID 会被读取
#[test]
fn test_pidfile_multiple_pids() {
    let pidfile = create_temp_pidfile("1\n2\n");

    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pidfile_multiple_pids",
        &["-c", "-F", &pidfile, SAFE_PATTERN],
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项配合 -e 显示模式
#[test]
fn test_pidfile_with_echo() {
    let pidfile = create_temp_pidfile("1\n");

    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_pidfile_with_echo",
        &["-e", "-c", "-F", &pidfile, SAFE_PATTERN],
    );

    remove_temp_pidfile(&pidfile);
}
