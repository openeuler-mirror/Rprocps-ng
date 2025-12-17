//! free 错误处理兼容性测试
//!
//! 测试错误处理功能与系统原生 free 命令的兼容性。
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 24.1, 24.2**

use compat_test::tools::free::{run_free_compat_test_with_log, run_free_error_compat_test};
use compat_test::CompareMode;

// ============================================================================
// 无效选项测试
//
// 注意：无效选项错误消息中包含程序路径（argv[0]），
// 由于系统 free 和我们的实现路径不同，需要使用过滤对比模式。
// ============================================================================

/// 测试无效长选项 --invalid 的错误处理
///
/// 验证退出码和错误消息格式与系统命令一致（路径差异已规范化）。
#[test]
fn test_invalid_long_option() {
    run_free_error_compat_test("free_error", "test_invalid_long_option", &["--invalid"]);
}

/// 测试无效短选项 -x 的错误处理
///
/// 验证退出码和错误消息格式与系统命令一致（路径差异已规范化）。
#[test]
fn test_invalid_short_option() {
    run_free_error_compat_test("free_error", "test_invalid_short_option", &["-x"]);
}

// ============================================================================
// 互斥选项测试
//
// 互斥选项错误消息使用程序名（不含路径），可以使用严格对比模式。
// ============================================================================

/// 测试互斥单位选项 -b -k 的错误处理
///
/// 验证退出码、标准输出和标准错误与系统命令完全一致。
#[test]
fn test_mutually_exclusive_units_bytes_kibi() {
    run_free_compat_test_with_log(
        "free_error",
        "test_mutually_exclusive_units_bytes_kibi",
        &["-b", "-k"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试互斥单位选项 -m -g 的错误处理
///
/// 验证退出码、标准输出和标准错误与系统命令完全一致。
#[test]
fn test_mutually_exclusive_units_mebi_gibi() {
    run_free_compat_test_with_log(
        "free_error",
        "test_mutually_exclusive_units_mebi_gibi",
        &["-m", "-g"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试互斥单位选项 --kilo --mega 的错误处理
///
/// 验证退出码、标准输出和标准错误与系统命令完全一致。
#[test]
fn test_mutually_exclusive_units_kilo_mega() {
    run_free_compat_test_with_log(
        "free_error",
        "test_mutually_exclusive_units_kilo_mega",
        &["--kilo", "--mega"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试混合二进制和十进制单位选项 -k --kilo 的错误处理
///
/// 验证退出码、标准输出和标准错误与系统命令完全一致。
#[test]
fn test_mutually_exclusive_units_kibi_kilo() {
    run_free_compat_test_with_log(
        "free_error",
        "test_mutually_exclusive_units_kibi_kilo",
        &["-k", "--kilo"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试三个互斥单位选项 -b -k -m 的错误处理
///
/// 验证退出码、标准输出和标准错误与系统命令完全一致。
#[test]
fn test_mutually_exclusive_units_three_options() {
    run_free_compat_test_with_log(
        "free_error",
        "test_mutually_exclusive_units_three_options",
        &["-b", "-k", "-m"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
