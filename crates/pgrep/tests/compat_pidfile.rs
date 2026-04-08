//! pgrep -F/--pidfile 选项兼容性测试
//!
//! 测试 -F 和 --pidfile 选项
//!
//! _Requirements: 11_

use compat_test::Comparator;
use std::fs;
use std::io::Write;
use std::process;

/// 创建临时 PID 文件
fn create_temp_pidfile(content: &str, suffix: &str) -> String {
    let path = format!("/tmp/pgrep_test_{}_{}.pid", process::id(), suffix);
    let mut file = fs::File::create(&path).expect("无法创建临时 PID 文件");
    file.write_all(content.as_bytes())
        .expect("无法写入 PID 文件");
    path
}

/// 删除临时 PID 文件
fn remove_temp_pidfile(path: &str) {
    let _ = fs::remove_file(path);
}

/// 测试 -F 短选项
#[test]
fn test_pidfile_short() {
    // 使用 PID 1（init/systemd）作为测试目标
    let pidfile = create_temp_pidfile("1\n", "short");

    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_pidfile_short", &["-F", &pidfile, "."]);

    remove_temp_pidfile(&pidfile);
}

/// 测试 --pidfile 长选项
#[test]
fn test_pidfile_long() {
    // 使用 PID 1（init/systemd）作为测试目标
    let pidfile = create_temp_pidfile("1\n", "long");

    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_pidfile_long", &["--pidfile", &pidfile, "."]);

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项（PID 文件不存在）
#[test]
fn test_pidfile_not_exist() {
    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header(
        "test_pidfile_not_exist",
        &["-F", "/nonexistent/path/to/pidfile.pid", "."],
    );
}
