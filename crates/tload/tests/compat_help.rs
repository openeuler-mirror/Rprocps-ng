//! tload 帮助信息兼容性测试
//!
//! 验证 tload 的帮助信息输出与系统 tload 命令一致。

use compat_test::Comparator;

/// 测试 -h 选项
///
/// 验证 -h 选项输出帮助信息并以退出码 0 退出。
#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all("test_help_short", &["-h"]);
}

/// 测试 --help 选项
///
/// 验证 --help 选项输出帮助信息并以退出码 0 退出。
#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("tload");
    comparator.compare_all("test_help_long", &["--help"]);
}
