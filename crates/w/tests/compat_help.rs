//! w --help 选项兼容性测试
//!
//! 测试 w 命令 --help 选项与系统原生 w 命令的兼容性。

#[macro_use]
mod common;

use common::{CompareMode, run_compat_test};

/// 测试 --help 选项
///
/// 验证：
/// - 退出码一致
/// - 标准输出包含帮助信息
/// - 标准错误一致
#[test]
fn test_help_option() {
    run_compat_test(
        "test_help_option",
        &["--help"],
        &[
            CompareMode::ExitCode,
            CompareMode::StderrExact,
        ],
    );
}