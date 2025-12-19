//! pgrep -w/--lightweight 选项兼容性测试
//!
//! 测试 -w 和 --lightweight 选项的退出码、标准输出和标准错误
//!
//! **Validates: Requirements 4.5**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 4.5: -w/--lightweight 选项测试
// ============================================================================

/// 测试 -w 短选项（显示所有线程 TID）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_lightweight_short() {
    run_pgrep_compat_test_with_log(
        "pgrep_lightweight",
        "test_lightweight_short",
        &["-w", "init"],
        STRICT_MODES,
    );
}

/// 测试 --lightweight 长选项（显示所有线程 TID）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_lightweight_long() {
    run_pgrep_compat_test_with_log(
        "pgrep_lightweight",
        "test_lightweight_long",
        &["--lightweight", "init"],
        STRICT_MODES,
    );
}

/// 测试 -w 选项匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_lightweight_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_lightweight",
        "test_lightweight_systemd",
        &["-w", "systemd"],
        STRICT_MODES,
    );
}

/// 测试 -w 选项匹配不存在的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_lightweight_nonexistent() {
    run_pgrep_compat_test_with_log(
        "pgrep_lightweight",
        "test_lightweight_nonexistent",
        &["-w", "xyznoexist"],
        STRICT_MODES,
    );
}
