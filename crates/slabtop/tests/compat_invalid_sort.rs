//! slabtop 无效排序键兼容性测试
//!
//! 验证无效排序键的处理行为与原生工具一致
//!
//! 原生 slabtop 对于无效的排序键会静默忽略并使用默认排序键（'o'），
//! 而不是报错退出。这与其他参数的错误处理不同。
//!
//! 测试覆盖：
//! - 无效排序键（不存在的字符、大写字符、数字、特殊字符）
//!
//! 注意：由于 slabtop 输出的是动态系统数据，我们只比较退出码和标准错误，
//! 不比较标准输出（因为两次运行之间系统状态可能发生变化）

use compat_test::Comparator;

// ============================================================================
// 无效排序键测试
// ============================================================================

/// 测试无效排序键 'x'
///
/// 验证使用不存在的排序键字符 'x' 时，程序正常运行并使用默认排序
#[test]
fn test_invalid_sort_key_x() {
    let mut comparator = Comparator::new("slabtop");
    // 使用 -o 选项确保程序只运行一次
    // 使用 compare_stderr 只比较退出码和标准错误，因为标准输出是动态的
    comparator.compare_stderr("test_invalid_sort_key_x", &["-s", "x", "-o"]);
}

/// 测试无效排序键 'A'（大写）
///
/// 验证使用大写字符 'A' 作为排序键时，程序正常运行并使用默认排序
#[test]
fn test_invalid_sort_key_uppercase() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr("test_invalid_sort_key_uppercase", &["-s", "A", "-o"]);
}

/// 测试无效排序键 '1'（数字）
///
/// 验证使用数字字符 '1' 作为排序键时，程序正常运行并使用默认排序
#[test]
fn test_invalid_sort_key_number() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr("test_invalid_sort_key_number", &["-s", "1", "-o"]);
}

/// 测试无效排序键 '@'（特殊字符）
///
/// 验证使用特殊字符 '@' 作为排序键时，程序正常运行并使用默认排序
#[test]
fn test_invalid_sort_key_special() {
    let mut comparator = Comparator::new("slabtop");
    comparator.compare_stderr("test_invalid_sort_key_special", &["-s", "@", "-o"]);
}
