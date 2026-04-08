//! pkill -L/--logpidfile 选项兼容性测试
//!
//! 测试 -L 和 --logpidfile 选项
//! -L 选项要求 PID 文件必须被锁定，否则失败
//!
//! 注意：使用 -c 计数模式确保安全，避免误杀系统进程
//!
//! _Requirements: 11.3, 11.4_

use compat_test::Comparator;
use std::fs;
use std::io::Write;
use std::process;

// 使用一个不存在的进程名，长度不超过 15 个字符
const SAFE_PATTERN: &str = "xyznoexist";

/// 创建临时 PID 文件
fn create_temp_pidfile(content: &str) -> String {
    let path = format!("/tmp/pkill_logpidfile_test_{}.pid", process::id());
    let mut file = fs::File::create(&path).expect("无法创建临时 PID 文件");
    file.write_all(content.as_bytes())
        .expect("无法写入 PID 文件");
    path
}

/// 删除临时 PID 文件
fn remove_temp_pidfile(path: &str) {
    let _ = fs::remove_file(path);
}

/// 测试 -L 短选项（与 -F 组合，PID 文件未锁定）
/// 使用 compare_header 忽略 stderr 路径差异
#[test]
fn test_logpidfile_short() {
    // 创建一个未锁定的 PID 文件
    let pidfile = create_temp_pidfile("1\n");

    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_logpidfile_short",
        &["-c", "-F", &pidfile, "-L", SAFE_PATTERN],
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 --logpidfile 长选项（与 --pidfile 组合）
/// 使用 compare_header 忽略 stderr 路径差异
#[test]
fn test_logpidfile_long() {
    let pidfile = create_temp_pidfile("1\n");

    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_logpidfile_long",
        &["-c", "--pidfile", &pidfile, "--logpidfile", SAFE_PATTERN],
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -L 选项（不带 -F，应该报错）
/// 使用 compare_header 忽略 stderr 路径差异
#[test]
fn test_logpidfile_without_pidfile() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_logpidfile_without_pidfile",
        &["-c", "-L", SAFE_PATTERN],
    );
}

/// 测试 --logpidfile 选项（不带 --pidfile，应该报错）
/// 使用 compare_header 忽略 stderr 路径差异
#[test]
fn test_logpidfile_long_without_pidfile() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_logpidfile_long_without_pidfile",
        &["-c", "--logpidfile", SAFE_PATTERN],
    );
}

/// 测试 -L -F 组合（PID 文件不存在）
/// 使用 compare_header 忽略 stderr 路径差异
#[test]
fn test_logpidfile_file_not_exist() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_logpidfile_file_not_exist",
        &[
            "-c",
            "-F",
            "/nonexistent/path/to/pidfile.pid",
            "-L",
            SAFE_PATTERN,
        ],
    );
}
