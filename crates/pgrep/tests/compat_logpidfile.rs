//! pgrep -L/--logpidfile 选项兼容性测试
//!
//! 测试 -L 和 --logpidfile 选项
//! -L 选项要求 PID 文件必须被锁定，否则失败
//!
//! _Requirements: 11_

use compat_test::Comparator;
use std::fs;
use std::io::Write;
use std::process;

/// 创建临时 PID 文件
fn create_temp_pidfile(content: &str) -> String {
    let path = format!("/tmp/pgrep_logpidfile_test_{}.pid", process::id());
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
#[test]
fn test_logpidfile_short() {
    // 创建一个未锁定的 PID 文件
    let pidfile = create_temp_pidfile("1\n");

    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header("test_logpidfile_short", &["-F", &pidfile, "-L", "."]);

    remove_temp_pidfile(&pidfile);
}

/// 测试 --logpidfile 长选项（与 --pidfile 组合）
#[test]
fn test_logpidfile_long() {
    let pidfile = create_temp_pidfile("1\n");

    let mut comparator = Comparator::new("pgrep");
    comparator.compare_header(
        "test_logpidfile_long",
        &["--pidfile", &pidfile, "--logpidfile", "."],
    );

    remove_temp_pidfile(&pidfile);
}
