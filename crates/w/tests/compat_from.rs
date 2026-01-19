//! w -f 选项兼容性测试
//!
//! 测试 w 命令 -f/--from 选项与系统原生 w 命令的兼容性。

#[macro_use]
mod common;

use common::{run_compat_test, CompareMode};

/// 测试 -f 选项显示 FROM 字段
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（包含 FROM 列）
/// - 标准错误一致
#[test]
fn test_from_option() {
    run_compat_test(
        "test_from_option",
        &["-f"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --from 长选项
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（包含 FROM 列）
/// - 标准错误一致
#[test]
fn test_from_long_option() {
    run_compat_test(
        "test_from_long_option",
        &["--from"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -f 与 -h 组合
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（包含 FROM 列，无标题）
/// - 标准错误一致
#[test]
fn test_from_no_header_combination() {
    run_compat_test(
        "test_from_no_header_combination",
        &["-f", "-h"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -f 与 -s 组合
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（短格式包含 FROM 列）
/// - 标准错误一致
#[test]
fn test_from_short_combination() {
    run_compat_test(
        "test_from_short_combination",
        &["-f", "-s"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -f -s -h 三选项组合
///
/// 验证：
/// - 退出码一致
/// - 输出格式一致（短格式，包含 FROM 列，无标题）
/// - 标准错误一致
#[test]
fn test_from_short_no_header_combination() {
    run_compat_test(
        "test_from_short_no_header_combination",
        &["-f", "-s", "-h"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}
