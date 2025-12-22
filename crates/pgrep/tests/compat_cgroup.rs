//! pgrep --cgroup 选项兼容性测试
//!
//! 测试 --cgroup 选项的退出码、标准输出和标准错误
//! --cgroup 选项匹配属于指定 cgroup v2 的进程
//!
//! 测试场景：
//! - 单个 cgroup 路径
//! - 多个 cgroup 路径
//! - 不存在的 cgroup 路径
//! - 与其他选项组合使用
//!
//! **Validates: Requirements 11.3**

use compat_test::tools::pgrep::{has_system_pgrep, run_pgrep_compat_test_with_log};
use compat_test::CompareMode;
use std::fs;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

/// 获取当前进程的 cgroup 路径
fn get_current_cgroup() -> Option<String> {
    // 读取 /proc/self/cgroup 获取当前进程的 cgroup
    let content = fs::read_to_string("/proc/self/cgroup").ok()?;
    // cgroup v2 格式: 0::/path
    for line in content.lines() {
        if let Some(path) = line.strip_prefix("0::") {
            return Some(path.to_string());
        }
    }
    None
}

// ============================================================================
// 需求 11.3: --cgroup 选项测试
// ============================================================================

/// 测试 --cgroup 选项（使用当前进程的 cgroup）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            eprintln!("跳过测试: 无法获取当前进程的 cgroup");
            return;
        }
    };

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup",
        &["--cgroup", &cgroup, "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项（使用 /user.slice）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_user_slice() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_user_slice",
        &["--cgroup", "/user.slice", "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项（使用 /system.slice）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_system_slice() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_system_slice",
        &["--cgroup", "/system.slice", "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项（不存在的 cgroup 路径）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_nonexistent",
        &["--cgroup", "/nonexistent/cgroup/path", "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项（多个 cgroup 路径）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_multiple() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_multiple",
        &["--cgroup", "/user.slice,/system.slice", "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项与 -l 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_with_list_name() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            eprintln!("跳过测试: 无法获取当前进程的 cgroup");
            return;
        }
    };

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_with_list_name",
        &["--cgroup", &cgroup, "-l", "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项与 -c 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_with_count() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            eprintln!("跳过测试: 无法获取当前进程的 cgroup");
            return;
        }
    };

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_with_count",
        &["--cgroup", &cgroup, "-c", "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项与 -u 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_with_euid() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            eprintln!("跳过测试: 无法获取当前进程的 cgroup");
            return;
        }
    };

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_with_euid",
        &["--cgroup", &cgroup, "-u", "root", "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项与 --ns 组合
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_with_ns() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            eprintln!("跳过测试: 无法获取当前进程的 cgroup");
            return;
        }
    };

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_with_ns",
        &["--cgroup", &cgroup, "--ns", "1", "."],
        STRICT_MODES,
    );
}

/// 测试 --cgroup 选项与特定进程名模式
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_cgroup_with_pattern() {
    if !has_system_pgrep() {
        eprintln!("跳过测试: 系统没有 pgrep 命令");
        return;
    }

    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            eprintln!("跳过测试: 无法获取当前进程的 cgroup");
            return;
        }
    };

    run_pgrep_compat_test_with_log(
        "pgrep_cgroup",
        "test_cgroup_with_pattern",
        &["--cgroup", &cgroup, "bash|sh"],
        STRICT_MODES,
    );
}
