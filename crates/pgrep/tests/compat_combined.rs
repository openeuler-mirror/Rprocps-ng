//! pgrep 组合选项兼容性测试
//!
//! 测试多个选项组合使用时的退出码、标准输出和标准错误
//!
//! **Validates: Requirements 13**

use compat_test::tools::pgrep::run_pgrep_compat_test_with_log;
use compat_test::CompareMode;

/// 严格对比模式
const STRICT_MODES: &[CompareMode] = &[
    CompareMode::ExitCode,
    CompareMode::StdoutExact,
    CompareMode::StderrExact,
];

// ============================================================================
// 需求 13: 组合选项测试
// ============================================================================

// ----------------------------------------------------------------------------
// -l -f 组合测试（显示进程名 + 完整命令行匹配）
// ----------------------------------------------------------------------------

/// 测试 -l -f 组合（显示进程名 + 完整命令行匹配）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_full() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_full",
        &["-l", "-f", "init"],
        STRICT_MODES,
    );
}

/// 测试 -l -f 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_full_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_full_systemd",
        &["-l", "-f", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -a -x 组合测试（显示完整命令行 + 精确匹配）
// ----------------------------------------------------------------------------

/// 测试 -a -x 组合（显示完整命令行 + 精确匹配）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_full_exact() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_full_exact",
        &["-a", "-x", "init"],
        STRICT_MODES,
    );
}

/// 测试 -a -x 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_full_exact_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_full_exact_systemd",
        &["-a", "-x", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -c -u root 组合测试（计数 + 按 EUID 过滤）
// ----------------------------------------------------------------------------

/// 测试 -c -u root 组合（计数 + 按 EUID 过滤）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_euid() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_count_euid",
        &["-c", "-u", "root", "init"],
        STRICT_MODES,
    );
}

/// 测试 -c -u root 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_euid_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_count_euid_systemd",
        &["-c", "-u", "root", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -l -n 组合测试（显示进程名 + 最新进程）
// ----------------------------------------------------------------------------

/// 测试 -l -n 组合（显示进程名 + 最新进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_newest() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_newest",
        &["-l", "-n", "init"],
        STRICT_MODES,
    );
}

/// 测试 -l -n 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_newest_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_newest_systemd",
        &["-l", "-n", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -l -o 组合测试（显示进程名 + 最早进程）
// ----------------------------------------------------------------------------

/// 测试 -l -o 组合（显示进程名 + 最早进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_oldest() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_oldest",
        &["-l", "-o", "init"],
        STRICT_MODES,
    );
}

/// 测试 -l -o 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_oldest_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_oldest_systemd",
        &["-l", "-o", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -f -i 组合测试（完整命令行匹配 + 忽略大小写）
// ----------------------------------------------------------------------------

/// 测试 -f -i 组合（完整命令行匹配 + 忽略大小写）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_full_ignore_case() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_full_ignore_case",
        &["-f", "-i", "INIT"],
        STRICT_MODES,
    );
}

/// 测试 -f -i 组合匹配大写 SYSTEMD
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_full_ignore_case_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_full_ignore_case_systemd",
        &["-f", "-i", "SYSTEMD"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -l -v 组合测试（显示进程名 + 反转匹配）
// ----------------------------------------------------------------------------

/// 测试 -l -v 组合（显示进程名 + 反转匹配）
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_inverse() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_inverse",
        &["-l", "-v", "-A", "init"],
        STRICT_MODES,
    );
}

/// 测试 -l -v 组合匹配 systemd 进程
/// 使用 -A 选项排除祖先进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_inverse_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_inverse_systemd",
        &["-l", "-v", "-A", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -c -f -u root 组合测试（计数 + 完整命令行匹配 + 按 EUID 过滤）
// ----------------------------------------------------------------------------

/// 测试 -c -f -u root 组合（计数 + 完整命令行匹配 + 按 EUID 过滤）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_full_euid() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_count_full_euid",
        &["-c", "-f", "-u", "root", "init"],
        STRICT_MODES,
    );
}

/// 测试 -c -f -u root 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_full_euid_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_count_full_euid_systemd",
        &["-c", "-f", "-u", "root", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -l -f -x 组合测试（显示进程名 + 完整命令行匹配 + 精确匹配）
// ----------------------------------------------------------------------------

/// 测试 -l -f -x 组合（显示进程名 + 完整命令行匹配 + 精确匹配）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_full_exact() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_full_exact",
        &["-l", "-f", "-x", "init"],
        STRICT_MODES,
    );
}

/// 测试 -l -f -x 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_full_exact_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_full_exact_systemd",
        &["-l", "-f", "-x", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -a -n -u root 组合测试（显示完整命令行 + 最新进程 + 按 EUID 过滤）
// ----------------------------------------------------------------------------

/// 测试 -a -n -u root 组合（显示完整命令行 + 最新进程 + 按 EUID 过滤）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_full_newest_euid() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_full_newest_euid",
        &["-a", "-n", "-u", "root", "init"],
        STRICT_MODES,
    );
}

/// 测试 -a -n -u root 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_full_newest_euid_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_full_newest_euid_systemd",
        &["-a", "-n", "-u", "root", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -d , -l 组合测试（自定义分隔符 + 显示进程名）
// ----------------------------------------------------------------------------

/// 测试 -d , -l 组合（自定义分隔符 + 显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_delimiter_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_delimiter_list_name",
        &["-d", ",", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -d , -l 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_delimiter_list_name_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_delimiter_list_name_systemd",
        &["-d", ",", "-l", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -w -l 组合测试（显示线程 TID + 显示进程名）
// ----------------------------------------------------------------------------

/// 测试 -w -l 组合（显示线程 TID + 显示进程名）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_lightweight_list_name() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_lightweight_list_name",
        &["-w", "-l", "init"],
        STRICT_MODES,
    );
}

/// 测试 -w -l 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_lightweight_list_name_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_lightweight_list_name_systemd",
        &["-w", "-l", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -l -A 组合测试（显示进程名 + 排除祖先进程）
// ----------------------------------------------------------------------------

/// 测试 -l -A 组合（显示进程名 + 排除祖先进程）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_ignore_ancestors() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_ignore_ancestors",
        &["-l", "-A", "init"],
        STRICT_MODES,
    );
}

/// 测试 -l -A 组合匹配 systemd 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_list_name_ignore_ancestors_systemd() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_list_name_ignore_ancestors_systemd",
        &["-l", "-A", "systemd"],
        STRICT_MODES,
    );
}

// ----------------------------------------------------------------------------
// -c -r S 组合测试（计数 + 按运行状态过滤）
// ----------------------------------------------------------------------------

/// 测试 -c -r S 组合（计数 + 按运行状态过滤）
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_runstates() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_count_runstates",
        &["-c", "-r", "S", "."],
        STRICT_MODES,
    );
}

/// 测试 -c -r S 组合匹配 init 进程
/// 严格对比退出码、标准输出和标准错误
#[test]
fn test_count_runstates_init() {
    run_pgrep_compat_test_with_log(
        "pgrep_combined",
        "test_count_runstates_init",
        &["-c", "-r", "S", "init"],
        STRICT_MODES,
    );
}
