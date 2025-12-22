//! pgrep -v/--inverse 选项兼容性测试
//!
//! 测试 -v 和 --inverse 选项的退出码、标准输出和标准错误
//! -v 选项反转匹配结果，选择不匹配模式的进程
//!
//! 注意：使用 -l 选项显示进程名时，kworker 线程名称会动态变化，
//! 因此对于这类测试使用过滤对比模式。
//!
//! **Validates: Requirements 5.7**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

/// 退出码对比模式（用于动态变化的进程列表测试）
const EXIT_CODE_MODES: &[CompareMode] = &[CompareMode::ExitCode, CompareMode::StderrExact];

// ============================================================================
// 需求 5.7: -v/--inverse 选项测试
// ============================================================================

/// 测试 -v 短选项（反转匹配）
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_inverse_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_inverse",
        "test_inverse_short",
        &["-v", "-A", "init"],
        STRICT_MODES,
    );
}

/// 测试 --inverse 长选项（反转匹配）
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_inverse_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_inverse",
        "test_inverse_long",
        &["--inverse", "-A", "init"],
        STRICT_MODES,
    );
}

/// 测试 -v 选项反转匹配 systemd 进程
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_inverse_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_inverse",
        "test_inverse_systemd",
        &["-v", "-A", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -v 选项反转匹配不存在的进程（应匹配所有进程）
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_inverse_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_inverse",
        "test_inverse_nonexistent",
        &["-v", "-A", "xyznoexist"],
        STRICT_MODES,
    );
}

/// 测试 -v 选项与 -l 组合（显示进程名）
/// 使用 -A 选项排除祖先进程
/// 仅对比退出码和标准错误（kworker 线程名称动态变化）
#[test]
fn test_inverse_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_inverse",
        "test_inverse_with_list_name",
        &["-v", "-A", "-l", "init"],
        EXIT_CODE_MODES,
    );
}

/// 测试 -v 选项与 -c 组合（计数）
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_inverse_with_count() {
    run_pgrep_compat_test_with_log(
        "pgrep_inverse",
        "test_inverse_with_count",
        &["-v", "-A", "-c", "init"],
        STRICT_MODES,
    );
}
