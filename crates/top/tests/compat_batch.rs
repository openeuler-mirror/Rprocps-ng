//! top 批处理模式兼容性测试
//!
//! 测试批处理模式的基本功能和参数。
//! 由于输出包含大量动态数据（时间、负载、内存、CPU、进程列表），
//! 我们提取结构和关键表头进行验证，而不仅仅是比较退出码。

mod common;
use common::compare_top_structure;

/// 测试基本批处理模式 `-b -n 1`
///
/// 验证：
/// - 命令成功执行（退出码 0）
#[test]
fn test_batch_mode_basic() {
    compare_top_structure("test_batch_mode_basic", &["-b", "-n", "1"]);
}

/// 测试批处理模式多次迭代 `-b -n 2`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持多次迭代参数
#[test]
fn test_batch_mode_iterations() {
    compare_top_structure("test_batch_mode_iterations", &["-b", "-n", "2"]);
}

/// 测试带延迟的批处理模式 `-b -d 1 -n 1`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持延迟参数
#[test]
fn test_batch_mode_with_delay() {
    compare_top_structure("test_batch_mode_with_delay", &["-b", "-d", "1", "-n", "1"]);
}

/// 测试指定宽度的批处理模式 `-b -w 120 -n 1`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持宽度参数
#[test]
fn test_batch_mode_width() {
    compare_top_structure("test_batch_mode_width", &["-b", "-w", "120", "-n", "1"]);
}
