//! pgrep -d/--delimiter 选项兼容性测试
//!
//! 测试 -d 和 --delimiter 选项的退出码、标准输出和标准错误
//!
//! **Validates: Requirements 4.4**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 4.4: -d/--delimiter 选项测试
// ============================================================================

/// 测试 -d 短选项（使用逗号作为分隔符）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_delimiter_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_delimiter",
        "test_delimiter_short",
        &["-d", ",", "init"],
        STRICT_MODES,
    );
}

/// 测试 --delimiter 长选项（使用逗号作为分隔符）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_delimiter_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_delimiter",
        "test_delimiter_long",
        &["--delimiter", ",", "init"],
        STRICT_MODES,
    );
}

/// 测试 -d 选项使用空格作为分隔符
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_delimiter_space() {
    run_pgrep_compat_test_with_log(
        "pgrep_delimiter",
        "test_delimiter_space",
        &["-d", " ", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -d 选项使用冒号作为分隔符
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_delimiter_colon() {
    run_pgrep_compat_test_with_log(
        "pgrep_delimiter",
        "test_delimiter_colon",
        &["-d", ":", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -d 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_delimiter_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_delimiter",
        "test_delimiter_nonexistent",
        &["-d", ",", "xyznoexist"],
        STRICT_MODES,
    );
}
