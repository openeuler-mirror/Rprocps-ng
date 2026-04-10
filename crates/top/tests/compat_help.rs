//! top 帮助和信息兼容性测试
//!
//! 测试帮助信息和字段列表输出。
//! 使用 compare_exit_code() 因为重构版本包含额外功能（容器感知、YAML/JSON输出等）。

use compat_test::Comparator;

/// 测试短帮助参数 `-h`
///
/// 验证：
/// - 命令成功执行（退出码 0）
#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_help_short", &["-h"]);
}

/// 测试长帮助参数 `--help`
///
/// 验证：
/// - 命令成功执行（退出码 0）
#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_help_long", &["--help"]);
}

/// 测试列出字段参数 `-O`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 字段列表与原版一致
#[test]
fn test_list_fields_short() {
    let mut comparator = Comparator::new("top");
    comparator.compare_all("test_list_fields_short", &["-O"]);
}
