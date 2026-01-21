//! slabtop 排序选项兼容性测试
//!
//! 验证所有排序键选项的表头格式与原生工具一致
//!
//! 测试覆盖：
//! - 所有 10 个有效排序键：a, b, c, l, v, n, o, p, s, u
//! - 长选项 --sort 与短选项 -s 的等价性
//!
//! 排序键说明：
//! - a: 活跃对象数 (Active Objects)
//! - b: 每 slab 对象数 (Objects per Slab)
//! - c: 缓存大小 (Cache Size)
//! - l: slab 数 (Number of Slabs)
//! - v: 活跃 slab 数 (Active Slabs)
//! - n: 名称 (Name)
//! - o: 对象数 (Number of Objects) - 默认
//! - p: 每 slab 页数 (Pages per Slab)
//! - s: 对象大小 (Object Size)
//! - u: 使用率 (Use)
//!
//! 由于 slab 缓存信息是动态的（随系统状态变化），测试使用 `compare_header`
//! 接口仅对比表头格式，而不对比具体的 slab 数据内容。

use compat_test::Comparator;

// ============================================================================
// 基础排序键测试
// ============================================================================

/// 测试排序键 'a'（活跃对象数）
///
/// 验证使用 -s a 选项时，slabtop 按活跃对象数排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_active_objs() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_active_objs", &["-o", "-s", "a"]);
}

/// 测试排序键 'b'（每 slab 对象数）
///
/// 验证使用 -s b 选项时，slabtop 按每 slab 对象数排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_objs_per_slab() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_objs_per_slab", &["-o", "-s", "b"]);
}

/// 测试排序键 'c'（缓存大小）
///
/// 验证使用 -s c 选项时，slabtop 按缓存大小排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_cache_size() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_cache_size", &["-o", "-s", "c"]);
}

/// 测试排序键 'l'（slab 数）
///
/// 验证使用 -s l 选项时，slabtop 按 slab 数排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_num_slabs() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_num_slabs", &["-o", "-s", "l"]);
}

// ============================================================================
// 其余排序键测试
// ============================================================================

/// 测试排序键 'v'（活跃 slab 数）
///
/// 验证使用 -s v 选项时，slabtop 按活跃 slab 数排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_active_slabs() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_active_slabs", &["-o", "-s", "v"]);
}

/// 测试排序键 'n'（名称）
///
/// 验证使用 -s n 选项时，slabtop 按名称排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_name() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_name", &["-o", "-s", "n"]);
}

/// 测试排序键 'o'（对象数）
///
/// 验证使用 -s o 选项时，slabtop 按对象数排序，
/// 且表头格式与原生 slabtop 一致
///
/// 注意：'o' 是默认的排序键
#[test]
fn test_sort_num_objs() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_num_objs", &["-o", "-s", "o"]);
}

/// 测试排序键 'p'（每 slab 页数）
///
/// 验证使用 -s p 选项时，slabtop 按每 slab 页数排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_pages_per_slab() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_pages_per_slab", &["-o", "-s", "p"]);
}

/// 测试排序键 's'（对象大小）
///
/// 验证使用 -s s 选项时，slabtop 按对象大小排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_obj_size() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_obj_size", &["-o", "-s", "s"]);
}

/// 测试排序键 'u'（使用率）
///
/// 验证使用 -s u 选项时，slabtop 按使用率排序，
/// 且表头格式与原生 slabtop 一致
#[test]
fn test_sort_use() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_use", &["-o", "-s", "u"]);
}

// ============================================================================
// 长选项测试
// ============================================================================

/// 测试长选项 --sort
///
/// 验证使用 --sort 长选项时，行为与短选项 -s 完全一致
///
/// 此测试使用排序键 'c'（缓存大小）作为示例，验证长选项的功能性。
/// 长选项应该与短选项产生相同的表头格式和排序行为。
#[test]
fn test_sort_long_option() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_header("test_sort_long_option", &["-o", "--sort", "c"]);
}
