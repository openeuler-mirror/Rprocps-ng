//! top 批处理模式兼容性测试
//!
//! 测试批处理模式的基本功能和参数。
//! 使用 compare_exit_code() 因为输出包含动态数据（包括header中的时间和用户数）。

use compat_test::Comparator;

/// 测试基本批处理模式 `-b -n 1`
///
/// 验证：
/// - 命令成功执行（退出码 0）
#[test]
fn test_batch_mode_basic() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_batch_mode_basic", &["-b", "-n", "1"]);
}

/// 测试批处理模式多次迭代 `-b -n 2`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持多次迭代参数
#[test]
fn test_batch_mode_iterations() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_batch_mode_iterations", &["-b", "-n", "2"]);
}

/// 测试带延迟的批处理模式 `-b -d 1 -n 1`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持延迟参数
#[test]
fn test_batch_mode_with_delay() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_batch_mode_with_delay", &["-b", "-d", "1", "-n", "1"]);
}

/// 测试指定宽度的批处理模式 `-b -w 120 -n 1`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持宽度参数
#[test]
fn test_batch_mode_width() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_batch_mode_width", &["-b", "-w", "120", "-n", "1"]);
}
