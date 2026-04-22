//! top 内存单位显示兼容性测试
//!
//! 测试摘要区和任务区的内存单位切换。
//! 使用结构比较验证头部输出与退出码。

mod common;
use common::compare_top_structure;

/// 测试摘要区内存单位为 KiB `-E k`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -E k 参数
#[test]
fn test_memory_unit_summary_k() {
    compare_top_structure("test_memory_unit_summary_k", &["-b", "-n", "1", "-E", "k"]);
}

/// 测试摘要区内存单位为 MiB `-E m`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -E m 参数
#[test]
fn test_memory_unit_summary_m() {
    compare_top_structure("test_memory_unit_summary_m", &["-b", "-n", "1", "-E", "m"]);
}

/// 测试摘要区内存单位为 GiB `-E g`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -E g 参数
#[test]
fn test_memory_unit_summary_g() {
    compare_top_structure("test_memory_unit_summary_g", &["-b", "-n", "1", "-E", "g"]);
}

/// 测试任务区内存单位为 KiB `-e k`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -e k 参数
#[test]
fn test_memory_unit_task_k() {
    compare_top_structure("test_memory_unit_task_k", &["-b", "-n", "1", "-e", "k"]);
}

/// 测试任务区内存单位为 MiB `-e m`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -e m 参数
#[test]
fn test_memory_unit_task_m() {
    compare_top_structure("test_memory_unit_task_m", &["-b", "-n", "1", "-e", "m"]);
}

/// 测试任务区内存单位为 GiB `-e g`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -e g 参数
#[test]
fn test_memory_unit_task_g() {
    compare_top_structure("test_memory_unit_task_g", &["-b", "-n", "1", "-e", "g"]);
}

/// 测试同时设置摘要区和任务区内存单位 `-E g -e m`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持组合使用 -E 和 -e 参数
#[test]
fn test_memory_unit_both() {
    compare_top_structure("test_memory_unit_both", &["-b", "-n", "1", "-E", "g", "-e", "m"]);
}
