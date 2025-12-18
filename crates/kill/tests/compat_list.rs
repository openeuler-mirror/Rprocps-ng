//! kill -l/--list 选项兼容性测试
//!
//! 测试信号列表功能的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 3.1, 3.2, 3.3, 3.4, 3.5**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -l 选项（无参数）的完整兼容性
/// 列出所有信号名称
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 3.1**
#[test]
fn test_list_short() {
    run_kill_compat_test_with_log(
        "kill_list",
        "test_list_short",
        &["-l"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --list 选项（无参数）的完整兼容性
/// 列出所有信号名称
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 3.2**
#[test]
fn test_list_long() {
    run_kill_compat_test_with_log(
        "kill_list",
        "test_list_long",
        &["--list"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -l 15 查询信号编号的完整兼容性
/// 查询信号编号 15 对应的信号名称（TERM）
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 3.3**
#[test]
fn test_list_signal_number() {
    run_kill_compat_test_with_log(
        "kill_list",
        "test_list_signal_number",
        &["-l", "15"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -l TERM 查询信号名称的完整兼容性
/// 查询信号名称 TERM 对应的信号编号
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 3.4**
#[test]
fn test_list_signal_name() {
    run_kill_compat_test_with_log(
        "kill_list",
        "test_list_signal_name",
        &["-l", "TERM"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -l SIGTERM 查询带前缀的信号名称的完整兼容性
/// 查询带 SIG 前缀的信号名称 SIGTERM 对应的信号编号
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 3.5**
#[test]
fn test_list_signal_name_with_prefix() {
    run_kill_compat_test_with_log(
        "kill_list",
        "test_list_signal_name_with_prefix",
        &["-l", "SIGTERM"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
