//! kill -L/--table 选项兼容性测试
//!
//! 测试信号表格功能的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 4.1, 4.2**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -L 选项的完整兼容性
/// 以表格形式列出所有信号及其编号
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 4.1**
#[test]
fn test_table_short() {
    run_kill_compat_test_with_log(
        "kill_table",
        "test_table_short",
        &["-L"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --table 选项的完整兼容性
/// 以表格形式列出所有信号及其编号
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 4.2**
#[test]
fn test_table_long() {
    run_kill_compat_test_with_log(
        "kill_table",
        "test_table_long",
        &["--table"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
