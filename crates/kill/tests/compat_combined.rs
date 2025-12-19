//! kill 组合选项兼容性测试
//!
//! 测试多个选项组合使用时的兼容性
//! 根据组合是否包含动态 PID 输出选择对比模式：
//! - 不含动态 PID 的组合使用严格对比模式
//! - 含动态 PID 的组合使用严格对比模式（因为两个版本使用相同的 PID 参数）
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 11.1, 11.2, 11.3, 11.4**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -l -L 组合
/// 系统 kill 将 -L 视为 -l 的参数（信号名称），返回 "unknown signal: -L" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 11.1**
#[test]
fn test_list_table_conflict() {
    run_kill_compat_test_with_log(
        "kill_combined",
        "test_list_table_conflict",
        &["-l", "-L"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -s TERM -p 组合
/// 系统 kill 认为 --pid 和 --signal 是互斥的，返回错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 11.2**
#[test]
fn test_signal_pid_only() {
    let pid = std::process::id().to_string();
    run_kill_compat_test_with_log(
        "kill_combined",
        "test_signal_pid_only",
        &["-s", "TERM", "-p", &pid],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --verbose -s TERM 组合
/// 详细输出模式并使用信号 0 检测进程存在
/// 使用当前进程的 PID 作为测试目标
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 11.3**
#[test]
fn test_verbose_signal() {
    let pid = std::process::id().to_string();
    run_kill_compat_test_with_log(
        "kill_combined",
        "test_verbose_signal",
        &["--verbose", "-s", "0", &pid],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -a -s TERM 组合
/// 全局选项并指定信号
/// 不提供 PID 参数，验证参数解析正确后返回 "not enough arguments" 错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 11.4**
#[test]
fn test_all_signal() {
    run_kill_compat_test_with_log(
        "kill_combined",
        "test_all_signal",
        &["-a", "-s", "TERM"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
