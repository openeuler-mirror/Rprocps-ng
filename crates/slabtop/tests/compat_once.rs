//! slabtop 一次性模式兼容性测试
//!
//! 验证 -o 和 --once 选项的行为与原生工具一致
//!
//! 测试覆盖：
//! - 短选项 -o：显示一次 slab 信息后退出
//! - 长选项 --once：显示一次 slab 信息后退出
//!
//! 由于 slab 缓存信息是动态的（随系统状态变化），测试使用 `compare_header`
//! 接口仅对比表头格式，而不对比具体的 slab 数据内容。

use compat_test::Comparator;

// ============================================================================
// 一次性模式测试
// ============================================================================

/// 测试短选项 -o（一次性模式）
///
/// 验证使用 -o 选项时，slabtop 显示一次 slab 信息后退出，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_once_short() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_once_short", &["-o"]);
}

/// 测试长选项 --once（一次性模式）
///
/// 验证使用 --once 选项时，slabtop 显示一次 slab 信息后退出，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_once_long() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_once_long", &["--once"]);
}
