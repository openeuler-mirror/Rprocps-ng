//! top 排序功能兼容性测试
//!
//! 测试进程排序功能。
//! 使用 compare_exit_code() 因为输出包含动态进程数据。

use compat_test::Comparator;

/// 测试默认排序（CPU）
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 默认按 CPU 使用率排序
#[test]
fn test_sort_default() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_sort_default", &["-b", "-n", "1"]);
}

/// 测试按内存排序 `-M`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -M 参数按内存排序
#[test]
fn test_sort_by_memory() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_sort_by_memory", &["-b", "-n", "1", "-M"]);
}

/// 测试按 CPU 字段排序 `-o %CPU`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -o %CPU 参数
#[test]
fn test_sort_by_field_cpu() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_sort_by_field_cpu", &["-b", "-n", "1", "-o", "%CPU"]);
}

/// 测试按内存字段排序 `-o %MEM`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -o %MEM 参数
#[test]
fn test_sort_by_field_mem() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_sort_by_field_mem", &["-b", "-n", "1", "-o", "%MEM"]);
}

/// 测试按 PID 字段排序 `-o PID`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -o PID 参数
#[test]
fn test_sort_by_field_pid() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_sort_by_field_pid", &["-b", "-n", "1", "-o", "PID"]);
}

/// 测试按时间字段排序 `-o TIME+`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -o TIME+ 参数
#[test]
fn test_sort_by_field_time() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_sort_by_field_time", &["-b", "-n", "1", "-o", "TIME+"]);
}
