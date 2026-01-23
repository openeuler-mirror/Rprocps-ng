//! slabtop 错误处理兼容性测试
//!
//! 验证各种错误场景下的错误信息和退出码与原生工具一致
//!
//! 测试覆盖：
//! - 无效排序键（不存在的字符、大写字符、数字、特殊字符）
//! - 无效延迟值（负数、零、非数字）
//! - 缺少参数（-d 和 -s 选项）
//! - 无效选项（不存在的短选项和长选项）

use compat_test::Comparator;

// ============================================================================
// 无效排序键测试
// ============================================================================

/// 测试无效排序键 'x'
///
/// 验证使用不存在的排序键字符 'x' 时，错误信息和退出码与原生 slabtop 一致
#[test]
fn test_invalid_sort_key_x() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_all("test_invalid_sort_key_x", &["-s", "x"]);
}

/// 测试无效排序键 'A'（大写）
///
/// 验证使用大写字符 'A' 作为排序键时，错误信息和退出码与原生 slabtop 一致
/// slabtop 只接受小写排序键字符
#[test]
fn test_invalid_sort_key_uppercase() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_all("test_invalid_sort_key_uppercase", &["-s", "A"]);
}

/// 测试无效排序键 '1'（数字）
///
/// 验证使用数字字符 '1' 作为排序键时，错误信息和退出码与原生 slabtop 一致
#[test]
fn test_invalid_sort_key_number() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_all("test_invalid_sort_key_number", &["-s", "1"]);
}

/// 测试无效排序键 '@'（特殊字符）
///
/// 验证使用特殊字符 '@' 作为排序键时，错误信息和退出码与原生 slabtop 一致
#[test]
fn test_invalid_sort_key_special() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_all("test_invalid_sort_key_special", &["-s", "@"]);
}
