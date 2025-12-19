//! pgrep -x/--exact 选项兼容性测试
//!
//! 测试 -x 和 --exact 选项的退出码、标准输出和标准错误
//! -x 选项要求模式精确匹配整个进程名
//!
//! **Validates: Requirements 5.2**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 5.2: -x/--exact 选项测试
// ============================================================================

/// 测试 -x 短选项（精确匹配进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_exact_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_exact",
        "test_exact_short",
        &["-x", "init"],
        STRICT_MODES,
    );
}

/// 测试 --exact 长选项（精确匹配进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_exact_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_exact",
        "test_exact_long",
        &["--exact", "init"],
        STRICT_MODES,
    );
}

/// 测试 -x 选项精确匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_exact_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_exact",
        "test_exact_systemd",
        &["-x", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -x 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_exact_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_exact",
        "test_exact_nonexistent",
        &["-x", "xyznoexist"],
        STRICT_MODES,
    );
}

/// 测试 -x 选项部分匹配（应该不匹配）
/// 使用 "sys" 不应该匹配 "systemd"
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_exact_partial_no_match() {
    run_pgrep_compat_test_with_log(
        "pgrep_exact",
        "test_exact_partial_no_match",
        &["-x", "sys"],
        STRICT_MODES,
    );
}

/// 测试 -x 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_exact_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_exact",
        "test_exact_with_list_name",
        &["-x", "-l", "init"],
        STRICT_MODES,
    );
}
