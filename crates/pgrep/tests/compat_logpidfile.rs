//! pgrep -L/--logpidfile 选项兼容性测试
//!
//! 测试 -L 和 --logpidfile 选项的退出码、标准输出和标准错误
//! -L 选项要求 PID 文件必须被锁定，否则失败
//!
//! 注意：-L 选项通常与 -F 选项一起使用
//! 当 PID 文件未被锁定时，pgrep 应该失败
//!
//! **Validates: Requirements 10.2**

use compat_test::tools::pgrep::{has_system_pgrep, run_pgrep_compat_test_with_log};
use compat_test::CompareMode;
use std::fs;
use std::io::Write;
use std::process;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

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

// ============================================================================
// 需求 10.2: -L/--logpidfile 选项测试
// ============================================================================

/// 测试 -L 短选项（与 -F 组合，PID 文件未锁定）
/// PID 文件未锁定时应该失败
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_logpidfile_short() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    // 创建一个未锁定的 PID 文件
    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_logpidfile",
        "test_logpidfile_short",
        &["-F", &pidfile, "-L", "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 --logpidfile 长选项（与 --pidfile 组合）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_logpidfile_long() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_logpidfile",
        "test_logpidfile_long",
        &["--pidfile", &pidfile, "--logpidfile", "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -L 选项（不带 -F，单独使用）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_logpidfile_without_pidfile() {
    run_pgrep_compat_test_with_log(
        "pgrep_logpidfile",
        "test_logpidfile_without_pidfile",
        &["-L", "."],
        STRICT_MODES,
    );
}

/// 测试 -L 选项（PID 文件不存在）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_logpidfile_file_not_exist() {
    run_pgrep_compat_test_with_log(
        "pgrep_logpidfile",
        "test_logpidfile_file_not_exist",
        &["-F", "/nonexistent/path/to/pidfile.pid", "-L", "."],
        STRICT_MODES,
    );
}

/// 测试 -L 选项与 -l 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_logpidfile_with_list_name() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_logpidfile",
        "test_logpidfile_with_list_name",
        &["-F", &pidfile, "-L", "-l", "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -L 选项与 -c 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_logpidfile_with_count() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_logpidfile",
        "test_logpidfile_with_count",
        &["-F", &pidfile, "-L", "-c", "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -L 选项（PID 文件为空）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_logpidfile_empty_file() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("");

    run_pgrep_compat_test_with_log(
        "pgrep_logpidfile",
        "test_logpidfile_empty_file",
        &["-F", &pidfile, "-L", "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}
