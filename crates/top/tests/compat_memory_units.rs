//! top 内存单位兼容性测试
//!
//! 测试内存单位参数的功能。
//! 使用 compare_exit_code() 因为输出包含动态内存数据。

use compat_test::Comparator;

/// 测试摘要区千字节单位 `-E k`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持摘要区千字节单位参数
#[test]
fn test_memory_unit_summary_k() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_memory_unit_summary_k", &["-b", "-n", "1", "-E", "k"]);
}

/// 测试摘要区兆字节单位 `-E m`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持摘要区兆字节单位参数
#[test]
fn test_memory_unit_summary_m() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_memory_unit_summary_m", &["-b", "-n", "1", "-E", "m"]);
}

/// 测试摘要区吉字节单位 `-E g`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持摘要区吉字节单位参数
#[test]
fn test_memory_unit_summary_g() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_memory_unit_summary_g", &["-b", "-n", "1", "-E", "g"]);
}

/// 测试任务区千字节单位 `-e k`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持任务区千字节单位参数
#[test]
fn test_memory_unit_task_k() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_memory_unit_task_k", &["-b", "-n", "1", "-e", "k"]);
}

/// 测试任务区兆字节单位 `-e m`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持任务区兆字节单位参数
#[test]
fn test_memory_unit_task_m() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_memory_unit_task_m", &["-b", "-n", "1", "-e", "m"]);
}

/// 测试任务区吉字节单位 `-e g`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持任务区吉字节单位参数
#[test]
fn test_memory_unit_task_g() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_memory_unit_task_g", &["-b", "-n", "1", "-e", "g"]);
}

/// 测试同时指定摘要区和任务区内存单位 `-E g -e m`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持同时指定两个内存单位参数
#[test]
fn test_memory_unit_both() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_memory_unit_both", &["-b", "-n", "1", "-E", "g", "-e", "m"]);
}
