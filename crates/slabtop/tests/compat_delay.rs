//! slabtop 延迟选项兼容性测试
//!
//! 验证 -d 和 --delay 选项的参数解析与原生工具一致
//!
//! 测试覆盖：
//! - 短选项 -d：指定刷新延迟时间（秒）
//! - 长选项 --delay：指定刷新延迟时间（秒）
//! - 整数延迟值：如 5 秒
//! - 小数延迟值：如 1.5 秒、0.1 秒
//!
//! 注意：延迟选项在一次性模式（-o/--once）下不影响行为，因为一次性模式
//! 只显示一次后就退出。但参数解析应该正确接受延迟值。
//!
//! 由于 slab 缓存信息是动态的（随系统状态变化），测试使用 `compare_header`
//! 接口仅对比表头格式，而不对比具体的 slab 数据内容。

use compat_test::Comparator;

// ============================================================================
// 短选项延迟测试
// ============================================================================

/// 测试短选项 -d 配合一次性模式（小数延迟值）
///
/// 验证使用 -d 1.5 选项配合 -o 时，slabtop 正确解析延迟参数，
/// 且表头格式与原生 slabtop 一致
///
/// 虽然在一次性模式下延迟值不影响实际行为（只显示一次就退出），
/// 但参数解析应该正确接受该值而不报错
#[test]
fn test_delay_short_with_once() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_delay_short_with_once", &["-o", "-d", "1.5"]);
}

/// 测试短选项 -d 配合一次性模式（整数延迟值）
///
/// 验证使用 -d 5 选项配合 -o 时，slabtop 正确解析整数延迟参数，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_delay_integer() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_delay_integer", &["-o", "-d", "5"]);
}

/// 测试短选项 -d 配合一次性模式（小数延迟值）
///
/// 验证使用 -d 0.1 选项配合 -o 时，slabtop 正确解析小数延迟参数，
/// 且表头格式与原生 slabtop 一致
///
/// 此测试验证边界情况：非常小的延迟值（0.1 秒）
#[test]
fn test_delay_small_value() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_delay_small_value", &["-o", "-d", "0.1"]);
}

// ============================================================================
// 长选项延迟测试
// ============================================================================

/// 测试长选项 --delay 配合一次性模式
///
/// 验证使用 --delay 2.0 选项配合 --once 时，slabtop 正确解析延迟参数，
/// 且表头格式与原生 slabtop 一致
///
/// 此测试验证长选项与短选项的等价性
#[test]
fn test_delay_long_with_once() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_delay_long_with_once", &["--once", "--delay", "2.0"]);
}
