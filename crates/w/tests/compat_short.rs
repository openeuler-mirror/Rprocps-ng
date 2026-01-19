//! w -s 选项兼容性测试
//!
//! 测试 w 命令 -s/--short 选项与系统原生 w 命令的兼容性。

#[macro_use]
mod common;

use common::{run_compat_test, CompareMode};

/// 测试 -s 选项短格式输出
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（省略 LOGIN@、JCPU、PCPU 列）
/// - 标准错误一致
#[test]
fn test_short_output() {
    run_compat_test(
        "test_short_output",
        &["-s"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -s 与 -h 组合选项
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（短格式且无标题行）
/// - 标准错误一致
#[test]
fn test_short_no_header_combination() {
    run_compat_test(
        "test_short_no_header_combination",
        &["-s", "-h"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}
