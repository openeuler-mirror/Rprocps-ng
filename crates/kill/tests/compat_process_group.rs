//! kill 进程组信号兼容性测试
//!
//! 测试进程组信号发送的参数解析兼容性
//! 包括负数 PID、0（当前进程组）、-1（所有进程）等
//!
//! 注意：进程组操作涉及系统权限，测试主要验证参数解析和错误处理
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 12.1, 12.2, 12.3**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

/// 测试负数 PID 表示进程组
/// 使用一个不存在的进程组 ID（-99999）来测试参数解析
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 12.1**
#[test]
fn test_negative_pid_process_group() {
    // 使用信号 0 检测进程组是否存在，避免实际发送信号
    // -99999 是一个不太可能存在的进程组 ID
    run_kill_compat_test_with_log(
        "kill_process_group",
        "test_negative_pid_process_group",
        &["-0", "--", "-99999"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 PID=0 表示当前进程组
/// 使用信号 0 检测当前进程组是否存在
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 12.2**
#[test]
fn test_pid_zero_current_process_group() {
    // 使用信号 0 检测当前进程组
    // PID=0 表示发送信号到当前进程组的所有进程
    run_kill_compat_test_with_log(
        "kill_process_group",
        "test_pid_zero_current_process_group",
        &["-0", "0"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 PID=-1 表示所有进程
/// 使用信号 0 检测，由于权限限制会返回错误
/// 严格对比退出码、标准输出和标准错误
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 2: 标准输出一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 12.3**
#[test]
fn test_pid_minus_one_all_processes() {
    // 使用信号 0 检测所有进程
    // PID=-1 表示发送信号到所有进程（除了 init 和自身）
    // 由于权限限制，普通用户会收到 EPERM 错误
    run_kill_compat_test_with_log(
        "kill_process_group",
        "test_pid_minus_one_all_processes",
        &["-0", "--", "-1"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
