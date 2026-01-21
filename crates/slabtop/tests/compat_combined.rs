//! slabtop 选项组合兼容性测试
//!
//! 验证多个选项组合使用时的行为与原生工具一致
//!
//! 测试覆盖：
//! - 一次性模式 + 排序选项：验证 -o 与不同排序键的组合
//! - 一次性模式 + 排序 + 延迟：验证三个选项的组合
//! - 长选项组合：验证 --once、--sort、--delay 的组合
//! - 混合长短选项：验证长短选项混合使用的兼容性
//!
//! 由于 slab 缓存信息是动态的（随系统状态变化），测试使用 `compare_stderr`
//! 接口仅对比退出码和标准错误，而不对比标准输出的具体内容。

use compat_test::Comparator;

// ============================================================================
// 一次性模式 + 排序选项组合测试
// ============================================================================

/// 测试一次性模式与排序键 'a'（活跃对象数）的组合
///
/// 验证使用 -o -s a 选项组合时，slabtop 显示一次按活跃对象数排序的结果，
/// 且退出码和标准错误与原生 slabtop 一致
#[test]
fn test_once_with_sort_a() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr("test_once_with_sort_a", &["-o", "-s", "a"]);
}

/// 测试一次性模式与排序键 'c'（缓存大小）的组合
///
/// 验证使用 -o -s c 选项组合时，slabtop 显示一次按缓存大小排序的结果，
/// 且退出码和标准错误与原生 slabtop 一致
#[test]
fn test_once_with_sort_c() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr("test_once_with_sort_c", &["-o", "-s", "c"]);
}

/// 测试一次性模式与排序键 'n'（名称）的组合
///
/// 验证使用 -o -s n 选项组合时，slabtop 显示一次按名称排序的结果，
/// 且退出码和标准错误与原生 slabtop 一致
#[test]
fn test_once_with_sort_n() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr("test_once_with_sort_n", &["-o", "-s", "n"]);
}

/// 测试一次性模式与排序键 'u'（使用率）的组合
///
/// 验证使用 -o -s u 选项组合时，slabtop 显示一次按使用率排序的结果，
/// 且退出码和标准错误与原生 slabtop 一致
#[test]
fn test_once_with_sort_u() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr("test_once_with_sort_u", &["-o", "-s", "u"]);
}

// ============================================================================
// 一次性模式 + 排序 + 延迟选项组合测试
// ============================================================================

/// 测试一次性模式、排序和延迟选项的组合（短选项）
///
/// 验证使用 -o -s c -d 1.0 选项组合时，slabtop 正确处理所有三个参数，
/// 显示一次按缓存大小排序的结果，且退出码和标准错误与原生 slabtop 一致。
/// 虽然在一次性模式下延迟选项不影响行为，但应正确解析该参数。
#[test]
fn test_once_sort_delay_short() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr(
        "test_once_sort_delay_short",
        &["-o", "-s", "c", "-d", "1.0"],
    );
}

/// 测试一次性模式、不同排序键和延迟选项的组合
///
/// 验证使用 -o -s a -d 2.0 选项组合时，slabtop 正确处理所有参数，
/// 显示一次按活跃对象数排序的结果，且退出码和标准错误与原生 slabtop 一致。
/// 这个测试使用不同的排序键（'a' 而非 'c'）和不同的延迟值（2.0 而非 1.0）
/// 来验证参数解析的正确性。
#[test]
fn test_once_sort_delay_different_keys() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr(
        "test_once_sort_delay_different_keys",
        &["-o", "-s", "a", "-d", "2.0"],
    );
}

// ============================================================================
// 长选项组合测试
// ============================================================================

/// 测试长选项组合（--once --sort --delay）
///
/// 验证使用 --once --sort n --delay 2.0 选项组合时，slabtop 正确处理所有长选项，
/// 显示一次按名称排序的结果，且退出码和标准错误与原生 slabtop 一致。
///
/// 此测试验证所有长选项组合使用的兼容性，确保长选项与短选项行为一致。
#[test]
fn test_long_options_combined() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr(
        "test_long_options_combined",
        &["--once", "--sort", "n", "--delay", "2.0"],
    );
}

// ============================================================================
// 混合长短选项测试
// ============================================================================

/// 测试混合使用短选项和长选项（短-长-短）
///
/// 验证使用 -o --sort u -d 1.5 选项组合时，slabtop 正确解析混合的长短选项，
/// 显示一次按使用率排序的结果，且退出码和标准错误与原生 slabtop 一致。
///
/// 此测试验证短选项（-o, -d）和长选项（--sort）混合使用时的兼容性。
#[test]
fn test_mixed_short_long_options() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr(
        "test_mixed_short_long_options",
        &["-o", "--sort", "u", "-d", "1.5"],
    );
}

/// 测试混合使用长选项和短选项（长-短-长）
///
/// 验证使用 --once -s c --delay 1.0 选项组合时，slabtop 正确解析混合的长短选项，
/// 显示一次按缓存大小排序的结果，且退出码和标准错误与原生 slabtop 一致。
///
/// 此测试验证长选项（--once, --delay）和短选项（-s）混合使用时的兼容性。
#[test]
fn test_mixed_long_short_options() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr(
        "test_mixed_long_short_options",
        &["--once", "-s", "c", "--delay", "1.0"],
    );
}
