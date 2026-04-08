//! pkill --cgroup 选项兼容性测试
//!
//! 测试 --cgroup 选项
//! --cgroup 选项匹配属于指定 cgroup v2 的进程
//!
//! 注意：使用 -c 计数模式确保安全（不实际发送信号）
//! 进程列表是动态变化的，使用 compare_stderr 忽略 stdout
//!
//! _Requirements: 15.1_

use compat_test::Comparator;
use std::fs;

/// 获取当前进程的 cgroup 路径
/// 支持 cgroup v2 格式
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

/// 测试 --cgroup 选项（使用当前进程的 cgroup）
/// 使用 -c 计数模式确保安全
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_cgroup() {
    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            // 系统不支持 cgroup v2，使用一个测试路径来验证选项解析
            // 仍然执行对比，确保两个实现行为一致
            let mut comparator = Comparator::new("pkill");
            comparator.compare_header(
                "test_cgroup_v1_fallback",
                &["-c", "--cgroup", "/", "xyznoexist"],
            );
            return;
        }
    };

    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr("test_cgroup", &["-c", "--cgroup", &cgroup, "."]);
}

/// 测试 --cgroup 选项（匹配不存在的 cgroup）
#[test]
fn test_cgroup_no_match() {
    let mut comparator = Comparator::new("pkill");
    comparator.compare_header(
        "test_cgroup_no_match",
        &["-c", "--cgroup", "/nonexistent/cgroup/path", "xyznoexist"],
    );
}

/// 测试 --cgroup 选项配合 -e 显示模式
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_cgroup_with_echo() {
    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            // 系统不支持 cgroup v2，使用一个测试路径来验证选项解析
            let mut comparator = Comparator::new("pkill");
            comparator.compare_header(
                "test_cgroup_with_echo_v1_fallback",
                &["-c", "-e", "--cgroup", "/", "xyznoexist"],
            );
            return;
        }
    };

    let mut comparator = Comparator::new("pkill");
    comparator.compare_stderr(
        "test_cgroup_with_echo",
        &["-c", "-e", "--cgroup", &cgroup, "."],
    );
}
