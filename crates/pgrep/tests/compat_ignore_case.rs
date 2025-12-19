//! pgrep -i/--ignore-case 选项兼容性测试
//!
//! 测试 -i 和 --ignore-case 选项的退出码、标准输出和标准错误
//! -i 选项使模式匹配忽略大小写
//!
//! **Validates: Requirements 5.3**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 5.3: -i/--ignore-case 选项测试
// ============================================================================

/// 测试 -i 短选项（忽略大小写匹配）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_case_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_case",
        "test_ignore_case_short",
        &["-i", "INIT"],
        STRICT_MODES,
    );
}

/// 测试 --ignore-case 长选项（忽略大小写匹配）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_case_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_case",
        "test_ignore_case_long",
        &["--ignore-case", "INIT"],
        STRICT_MODES,
    );
}

/// 测试 -i 选项匹配大写 SYSTEMD
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_case_systemd_upper() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_case",
        "test_ignore_case_systemd_upper",
        &["-i", "SYSTEMD"],
        STRICT_MODES,
    );
}

/// 测试 -i 选项匹配混合大小写
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_case_mixed() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_case",
        "test_ignore_case_mixed",
        &["-i", "SyStEmD"],
        STRICT_MODES,
    );
}

/// 测试 -i 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_case_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_case",
        "test_ignore_case_nonexistent",
        &["-i", "XYZNOEXIST"],
        STRICT_MODES,
    );
}

/// 测试 -i 选项与 -l 组合（显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_ignore_case_with_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_ignore_case",
        "test_ignore_case_with_list_name",
        &["-i", "-l", "INIT"],
        STRICT_MODES,
    );
}
