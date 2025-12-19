//! kill --verbose 选项兼容性测试
//!
//! 测试详细输出选项的兼容性
//! --verbose 选项会显示将要发送信号的 PID
//! 由于两个版本使用相同的 PID 参数，输出完全一致，使用严格对比模式
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 7.1**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 --verbose 选项与 -p 选项组合
/// 使用当前进程的 PID 作为测试目标
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 7.1**
#[test]
fn test_verbose_with_pid_option() {
    let pid = std::process::id().to_string();
    run_kill_compat_test_with_log(
        "kill_verbose",
        "test_verbose_with_pid_option",
        &["--verbose", "-p", &pid],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --verbose 选项与信号 0 组合
/// 信号 0 用于检测进程是否存在，不实际发送信号
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 7.1**
#[test]
fn test_verbose_with_signal_zero() {
    let pid = std::process::id().to_string();
    run_kill_compat_test_with_log(
        "kill_verbose",
        "test_verbose_with_signal_zero",
        &["--verbose", "-s", "0", &pid],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --verbose 选项与多个 PID
/// 使用当前进程的 PID 和 PID 1 作为测试目标
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 7.1**
#[test]
fn test_verbose_with_multiple_pids() {
    let pid = std::process::id().to_string();
    run_kill_compat_test_with_log(
        "kill_verbose",
        "test_verbose_with_multiple_pids",
        &["--verbose", "-p", &pid, "1"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
