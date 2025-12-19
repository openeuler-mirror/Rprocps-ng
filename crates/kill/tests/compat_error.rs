//! kill 错误处理兼容性测试
//!
//! 测试各种错误场景的兼容性
//! 包括无效选项、无效信号、无效 PID、缺少参数等
//!
//! **Property 1: 退出码一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 8.1, 8.2, 8.3, 8.4, 8.5, 8.6, 8.7, 8.8, 8.9**

use compat_test::tools::kill::run_kill_compat_test_with_log;
use compat_test::CompareMode;

// ========================================
// 无效信号测试（严格对比）
// ========================================

/// 测试无效信号名称
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.3**
#[test]
fn test_invalid_signal_name() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_invalid_signal_name",
        &["-s", "INVALID", "1234"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试无效信号编号
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.4**
#[test]
fn test_invalid_signal_number() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_invalid_signal_number",
        &["-s", "999", "1234"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

// ========================================
// 无效 PID 测试（严格对比）
// ========================================

/// 测试无效 PID（非数字字符串）
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.5**
#[test]
fn test_invalid_pid_string() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_invalid_pid_string",
        &["abc"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试不存在的 PID
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.6**
#[test]
fn test_nonexistent_pid() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_nonexistent_pid",
        &["999999"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

// ========================================
// 缺少参数测试（严格对比）
// ========================================

/// 测试缺少 PID 参数
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.7**
#[test]
fn test_missing_pid_argument() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_missing_pid_argument",
        &[],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

// ========================================
// 无效选项测试（严格对比）
// ========================================

/// 测试无效长选项
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.1**
#[test]
fn test_invalid_long_option() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_invalid_long_option",
        &["--invalid-option"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试无效短选项
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.2**
#[test]
fn test_invalid_short_option() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_invalid_short_option",
        &["-x"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -s 缺少信号参数
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.8**
#[test]
fn test_missing_signal_argument() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_missing_signal_argument",
        &["-s"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -q 缺少值参数
/// 使用严格对比模式
///
/// **Feature: kill-compat-test, Property 1: 退出码一致性**
/// **Feature: kill-compat-test, Property 3: 标准错误一致性**
/// **Validates: Requirements 8.9**
#[test]
fn test_missing_queue_argument() {
    run_kill_compat_test_with_log(
        "kill_error",
        "test_missing_queue_argument",
        &["-q"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
