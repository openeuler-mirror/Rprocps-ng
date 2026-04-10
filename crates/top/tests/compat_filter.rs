//! top 过滤功能兼容性测试
//!
//! 测试进程过滤功能（PID、用户）。
//! 使用 compare_exit_code() 因为输出包含动态进程数据。

use compat_test::Comparator;
use std::env;
use std::process;

/// 测试单个 PID 过滤 `-p $PID`（使用当前进程 PID）
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持单个 PID 过滤参数
#[test]
fn test_filter_pid_self() {
    let mut comparator = Comparator::new("top");
    let pid = process::id().to_string();
    comparator.compare_exit_code("test_filter_pid_self", &["-b", "-n", "1", "-p", &pid]);
}

/// 测试多个 PID 过滤 `-p PID1,PID2`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持多个 PID 过滤（逗号分隔）
#[test]
fn test_filter_pid_multiple() {
    let mut comparator = Comparator::new("top");
    let pid1 = process::id().to_string();
    let pid2 = "1".to_string(); // init/systemd process
    let pids = format!("{},{}", pid1, pid2);
    comparator.compare_exit_code("test_filter_pid_multiple", &["-b", "-n", "1", "-p", &pids]);
}

/// 测试有效用户过滤 `-u USER`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持有效用户过滤参数
#[test]
fn test_filter_euser() {
    let mut comparator = Comparator::new("top");
    let user = env::var("USER").unwrap_or_else(|_| "root".to_string());
    comparator.compare_exit_code("test_filter_euser", &["-b", "-n", "1", "-u", &user]);
}

/// 测试任意用户过滤 `-U USER`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持任意用户过滤参数
#[test]
fn test_filter_any_user() {
    let mut comparator = Comparator::new("top");
    let user = env::var("USER").unwrap_or_else(|_| "root".to_string());
    comparator.compare_exit_code("test_filter_any_user", &["-b", "-n", "1", "-U", &user]);
}

/// 测试使用当前用户过滤 `-u $USER`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持使用环境变量指定的当前用户
#[test]
fn test_filter_euser_current() {
    let mut comparator = Comparator::new("top");
    let user = env::var("USER").unwrap_or_else(|_| "root".to_string());
    comparator.compare_exit_code(
        "test_filter_euser_current",
        &["-b", "-n", "1", "-u", &user],
    );
}

/// 测试不存在的 PID 过滤
///
/// 验证：
/// - 命令执行行为与原版一致
/// - 使用 compare_exit_code() 因为输出可能包含动态数据
#[test]
fn test_filter_pid_nonexistent() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code(
        "test_filter_pid_nonexistent",
        &["-b", "-n", "1", "-p", "999999"],
    );
}
