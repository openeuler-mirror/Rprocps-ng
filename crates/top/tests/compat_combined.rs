//! top 参数组合兼容性测试
//!
//! 测试常见的参数组合场景。
//! 使用 compare_exit_code() 因为输出包含动态数据。

use compat_test::Comparator;
use std::process;

/// 测试批处理+过滤+排序 `-b -n 1 -p $PID -M`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 批处理模式、PID 过滤、内存排序参数可以组合使用
#[test]
fn test_combined_batch_filter_sort() {
    let mut comparator = Comparator::new("top");
    let pid = process::id().to_string();
    comparator.compare_exit_code(
        "test_combined_batch_filter_sort",
        &["-b", "-n", "1", "-p", &pid, "-M"],
    );
}

/// 测试批处理+显示模式 `-b -n 1 -c -H`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 批处理模式、命令行显示、线程显示参数可以组合使用
#[test]
fn test_combined_batch_display() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code(
        "test_combined_batch_display",
        &["-b", "-n", "1", "-c", "-H"],
    );
}

/// 测试批处理+内存单位 `-b -n 1 -E g -e m`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 批处理模式、摘要区内存单位、任务区内存单位参数可以组合使用
#[test]
fn test_combined_batch_memory() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code(
        "test_combined_batch_memory",
        &["-b", "-n", "1", "-E", "g", "-e", "m"],
    );
}

/// 测试过滤+排序+显示 `-b -n 1 -u $USER -o %MEM -c`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 用户过滤、字段排序、命令行显示参数可以组合使用
#[test]
fn test_combined_filter_sort_display() {
    let mut comparator = Comparator::new("top");
    let user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    comparator.compare_exit_code(
        "test_combined_filter_sort_display",
        &["-b", "-n", "1", "-u", &user, "-o", "%MEM", "-c"],
    );
}

/// 测试所有切换参数 `-b -n 1 -c -H -i -S -1`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 所有切换参数可以同时使用
#[test]
fn test_combined_all_toggles() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code(
        "test_combined_all_toggles",
        &["-b", "-n", "1", "-c", "-H", "-i", "-S", "-1"],
    );
}
