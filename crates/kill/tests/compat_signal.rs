//! kill -s/--signal 选项兼容性测试
//!
//! 测试信号发送选项的参数解析兼容性
//! 由于实际发送信号需要有效的 PID，这些测试主要验证参数解析的正确性
//! 通过不提供 PID 参数来触发 "not enough arguments" 错误，验证信号参数被正确解析
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 5.1, 5.2, 5.3, 5.4, 5.5**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -s TERM 指定信号名称的参数解析
/// 不提供 PID 参数，验证信号参数被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 5.1**
#[test]
fn test_signal_name_term() {
    run_kill_compat_test_with_log(
        "kill_signal",
        "test_signal_name_term",
        &["-s", "TERM"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --signal KILL 指定信号名称的参数解析
/// 不提供 PID 参数，验证信号参数被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 5.2**
#[test]
fn test_signal_long_option_kill() {
    run_kill_compat_test_with_log(
        "kill_signal",
        "test_signal_long_option_kill",
        &["--signal", "KILL"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -s 15 指定信号编号的参数解析
/// 不提供 PID 参数，验证信号参数被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 5.3**
#[test]
fn test_signal_number() {
    run_kill_compat_test_with_log(
        "kill_signal",
        "test_signal_number",
        &["-s", "15"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -s 34 指定实时信号编号的参数解析
/// 34 是 SIGRTMIN 的信号编号
/// 不提供 PID 参数，验证信号参数被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 5.4**
#[test]
fn test_signal_rtmin_number() {
    run_kill_compat_test_with_log(
        "kill_signal",
        "test_signal_rtmin_number",
        &["-s", "34"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -s RTMIN+5 指定实时信号偏移的参数解析
/// RTMIN+5 表示 SIGRTMIN + 5 的信号
/// 不提供 PID 参数，验证信号参数被正确解析后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 5.5**
#[test]
fn test_signal_rtmin_offset() {
    run_kill_compat_test_with_log(
        "kill_signal",
        "test_signal_rtmin_offset",
        &["-s", "RTMIN+5"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
