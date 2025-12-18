//! kill -p/--pid 选项兼容性测试
//!
//! 测试 PID 显示选项的兼容性
//! -p/--pid 选项仅显示 PID 而不发送信号
//! 由于输出中的 PID 值是动态的，使用过滤对比模式
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性（过滤后）**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 6.1, 6.2**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -p 选项和有效 PID
/// 使用当前进程的 PID 作为测试目标
/// 使用过滤对比模式：ExitCode + StdoutFiltered + StderrExact
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性（过滤后）**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 6.1**
#[test]
fn test_pid_short_option() {
    let pid = std::process::id().to_string();
    run_kill_compat_test_with_log(
        "kill_pid",
        "test_pid_short_option",
        &["-p", &pid],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --pid 选项和有效 PID
/// 使用当前进程的 PID 作为测试目标
/// 使用过滤对比模式：ExitCode + StdoutFiltered + StderrExact
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性（过滤后）**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 6.2**
#[test]
fn test_pid_long_option() {
    let pid = std::process::id().to_string();
    run_kill_compat_test_with_log(
        "kill_pid",
        "test_pid_long_option",
        &["--pid", &pid],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -p 选项和多个 PID
/// 使用当前进程的 PID 和 PID 1 作为测试目标
/// 使用过滤对比模式：ExitCode + StdoutFiltered + StderrExact
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性（过滤后）**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 6.1**
#[test]
fn test_pid_multiple_pids() {
    let pid = std::process::id().to_string();
    run_kill_compat_test_with_log(
        "kill_pid",
        "test_pid_multiple_pids",
        &["-p", &pid, "1"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}
