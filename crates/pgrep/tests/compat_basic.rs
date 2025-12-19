//! pgrep 基本匹配兼容性测试
//!
//! 测试基本进程名匹配、不存在的进程名、正则表达式模式
//!
//! **Validates: Requirements 3.1, 3.2, 3.3**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 3.1: 常见进程名匹配测试
// ============================================================================

/// 测试匹配 init 进程（PID 1 的进程，通常是 systemd 或 init）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_basic_init() {
    run_pgrep_compat_test_with_log("pgrep_basic", "test_basic_init", &["init"], STRICT_MODES);
}

/// 测试匹配 bash 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_basic_bash() {
    run_pgrep_compat_test_with_log("pgrep_basic", "test_basic_bash", &["bash"], STRICT_MODES);
}

/// 测试匹配 systemd 进程（通常是 PID 1）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_basic_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_basic",
        "test_basic_systemd",
        &["systemd"],
        STRICT_MODES,
    );
}

/// 测试匹配 sh 进程
/// 使用 -A 选项排除祖先进程（包括 pgrep 自身）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_basic_sh() {
    run_pgrep_compat_test_with_log("pgrep_basic", "test_basic_sh", &["-A", "sh"], STRICT_MODES);
}

// ============================================================================
// 需求 3.2: 不存在的进程名测试
// ============================================================================

/// 测试不存在的进程名（应返回退出码 1，无输出）
/// 使用短进程名（<=15字符）避免触发系统 pgrep 的警告
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_nonexistent_process() {
    run_pgrep_compat_test_with_log(
        "pgrep_basic",
        "test_nonexistent_process",
        &["xyznoexist"],
        STRICT_MODES,
    );
}

/// 测试另一个不存在的进程名
/// 使用短进程名（<=15字符）避免触发系统 pgrep 的警告
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_nonexistent_process_2() {
    run_pgrep_compat_test_with_log(
        "pgrep_basic",
        "test_nonexistent_process_2",
        &["zzznoproc"],
        STRICT_MODES,
    );
}

// ============================================================================
// 需求 3.3: 正则表达式模式测试
// ============================================================================

/// 测试正则表达式模式：匹配以 s 开头的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_regex_starts_with() {
    run_pgrep_compat_test_with_log(
        "pgrep_basic",
        "test_regex_starts_with",
        &["^s"],
        STRICT_MODES,
    );
}

/// 测试正则表达式模式：匹配以 d 结尾的进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_regex_ends_with() {
    run_pgrep_compat_test_with_log("pgrep_basic", "test_regex_ends_with", &["d$"], STRICT_MODES);
}

/// 测试正则表达式模式：匹配包含数字的进程名
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_regex_contains_digit() {
    run_pgrep_compat_test_with_log(
        "pgrep_basic",
        "test_regex_contains_digit",
        &["[0-9]"],
        STRICT_MODES,
    );
}

/// 测试正则表达式模式：使用点号匹配任意字符
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_regex_dot() {
    run_pgrep_compat_test_with_log("pgrep_basic", "test_regex_dot", &["s.s"], STRICT_MODES);
}

/// 测试正则表达式模式：使用星号匹配零个或多个字符
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_regex_star() {
    run_pgrep_compat_test_with_log("pgrep_basic", "test_regex_star", &["sys.*"], STRICT_MODES);
}
