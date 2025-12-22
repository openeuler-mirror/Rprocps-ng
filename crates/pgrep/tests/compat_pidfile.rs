//! pgrep -F/--pidfile 选项兼容性测试
//!
//! 测试 -F 和 --pidfile 选项的退出码、标准输出和标准错误
//! -F 选项从文件读取 PID，仅匹配该 PID 对应的进程
//!
//! 测试场景：
//! - PID 文件存在且包含有效 PID
//! - PID 文件不存在
//! - PID 文件为空
//! - PID 文件包含无效内容
//!
//! **Validates: Requirements 10.1**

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
    let path = format!("/tmp/pgrep_test_{}.pid", process::id());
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
// 需求 10.1: -F/--pidfile 选项测试
// ============================================================================

/// 测试 -F 短选项（使用当前进程 PID）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_short() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    // 使用 PID 1（init/systemd）作为测试目标，因为它总是存在
    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_short",
        &["-F", &pidfile, "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 --pidfile 长选项
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_long() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    // 使用 PID 1（init/systemd）作为测试目标
    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_long",
        &["--pidfile", &pidfile, "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项（PID 文件不存在）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_not_exist() {
    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_not_exist",
        &["-F", "/nonexistent/path/to/pidfile.pid", "."],
        STRICT_MODES,
    );
}

/// 测试 -F 选项（PID 文件为空）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_empty() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("");

    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_empty",
        &["-F", &pidfile, "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项（PID 文件包含无效内容）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_invalid_content() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("not_a_pid\n");

    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_invalid_content",
        &["-F", &pidfile, "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项（PID 不存在的进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_nonexistent_pid() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    // 使用一个很大的 PID，几乎不可能存在
    let pidfile = create_temp_pidfile("999999999\n");

    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_nonexistent_pid",
        &["-F", &pidfile, "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_with_list_name() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_with_list_name",
        &["-F", &pidfile, "-l", "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项与 -a 组合（显示完整命令行）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_with_list_full() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_with_list_full",
        &["-F", &pidfile, "-a", "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项与 -c 组合（计数）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_with_count() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("1\n");

    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_with_count",
        &["-F", &pidfile, "-c", "."],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}

/// 测试 -F 选项与模式不匹配
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_pidfile_pattern_no_match() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let pidfile = create_temp_pidfile("1\n");

    // 使用一个不太可能匹配 init/systemd 的短模式（不超过 15 个字符）
    run_pgrep_compat_test_with_log(
        "pgrep_pidfile",
        "test_pidfile_pattern_no_match",
        &["-F", &pidfile, "xyz_no_match"],
        STRICT_MODES,
    );

    remove_temp_pidfile(&pidfile);
}
