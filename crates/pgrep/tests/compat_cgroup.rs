//! pgrep --cgroup 选项兼容性测试
//!
//! 测试 --cgroup 选项
//! --cgroup 选项匹配属于指定 cgroup v2 的进程
//!
//! 注意：进程列表是动态变化的，使用 compare_stderr 忽略 stdout
//!
//! _Requirements: 12_

use compat_test::Comparator;
use std::fs;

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

/// 测试 --cgroup 选项（使用当前进程的 cgroup）
/// 注意：进程列表动态变化，使用 compare_stderr 忽略 stdout
#[test]
fn test_cgroup() {
    let cgroup = match get_current_cgroup() {
        Some(cg) => cg,
        None => {
            eprintln!("跳过测试: 无法获取当前进程的 cgroup");
            return;
        }
    };

    let mut comparator = Comparator::new("pgrep");
    comparator.compare_stderr("test_cgroup", &["--cgroup", &cgroup, "."]);
}
