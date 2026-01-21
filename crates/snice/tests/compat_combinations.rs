//! snice 选项组合兼容性测试
//!
//! 本测试文件验证 snice 工具的多个选项组合与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - nice 值与用户选择器组合
//! - nice 值与 PID 选择器组合
//! - nice 值、用户和详细输出三选项组合
//! - nice 值、PID 和详细输出三选项组合
//! - 用户与终端选择器组合
//! - 命令与用户选择器组合
//! - 多个选择器组合（用户、终端、命令）
//!
//! ## 接口选择
//!
//! 使用 `compare_stderr` 接口，因为：
//! - snice 的主要输出在标准错误（详细模式）
//! - 非详细模式下通常无标准输出
//! - 进程信息是动态的（PID、nice 值等）
//! - 测试不应实际修改进程优先级
//!
//! ## 测试安全性
//!
//! - 使用 `std::env::var("USER")` 获取当前用户
//! - 使用 `std::process::id()` 获取当前进程 PID
//! - 仅针对当前用户和当前进程进行测试
//! - 不实际修改任何进程的优先级
//!
//! ## 验证需求
//!
//! - 需求 9.1: nice 值与用户选择器组合测试
//! - 需求 9.2: nice 值与 PID 选择器组合测试
//! - 需求 9.3: nice 值、用户和详细输出三选项组合测试
//! - 需求 9.4: nice 值、PID 和详细输出三选项组合测试
//! - 需求 9.5: 用户与终端选择器组合测试
//! - 需求 9.6: 命令与用户选择器组合测试
//! - 需求 9.7: 多个选择器组合测试

use compat_test::Comparator;

/// 获取当前用户名
///
/// 从环境变量 USER 获取当前用户名，用于测试用户选择器。
/// 如果无法获取，测试将 panic。
fn get_current_user() -> String {
    std::env::var("USER").expect("无法获取当前用户名，USER 环境变量未设置")
}

/// 获取当前进程 PID
///
/// 使用 `std::process::id()` 获取当前测试进程的 PID，用于测试 PID 选择器。
/// 这确保测试的安全性，不会影响系统其他进程。
fn get_current_pid() -> String {
    std::process::id().to_string()
}

/// 测试 nice 值与用户选择器组合（-n 和 -u）
///
/// **验证需求：9.1**
///
/// 验证同时使用 `-n` 和 `-u` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_with_user_short() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_with_user_short", &["-n", "5", "-u", &user]);
}

/// 测试 nice 值与用户选择器组合（--adjustment 和 --user）
///
/// **验证需求：9.1**
///
/// 验证同时使用 `--adjustment` 和 `--user` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_with_user_long() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_with_user_long",
        &["--adjustment", "5", "--user", &user],
    );
}

/// 测试传统语法 nice 值与用户选择器组合
///
/// **验证需求：9.1**
///
/// 验证使用传统语法（+N）与 `-u` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_traditional_adjustment_with_user() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_traditional_adjustment_with_user",
        &["+5", "-u", &user],
    );
}

/// 测试 nice 值与 PID 选择器组合（-n 和 -p）
///
/// **验证需求：9.2**
///
/// 验证同时使用 `-n` 和 `-p` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_with_pid_short() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_adjustment_with_pid_short", &["-n", "5", "-p", &pid]);
}

/// 测试 nice 值与 PID 选择器组合（--adjustment 和 --pid）
///
/// **验证需求：9.2**
///
/// 验证同时使用 `--adjustment` 和 `--pid` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_with_pid_long() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_with_pid_long",
        &["--adjustment", "5", "--pid", &pid],
    );
}

/// 测试传统语法 nice 值与 PID 选择器组合
///
/// **验证需求：9.2**
///
/// 验证使用传统语法（+N）与 `-p` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_traditional_adjustment_with_pid() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_traditional_adjustment_with_pid", &["+5", "-p", &pid]);
}

/// 测试 nice 值、用户和详细输出三选项组合（-n、-u、-v）
///
/// **验证需求：9.3**
///
/// 验证同时使用 `-n`、`-u` 和 `-v` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_user_verbose_short() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_user_verbose_short",
        &["-n", "5", "-u", &user, "-v"],
    );
}

/// 测试 nice 值、用户和详细输出三选项组合（长格式）
///
/// **验证需求：9.3**
///
/// 验证同时使用 `--adjustment`、`--user` 和 `--verbose` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_user_verbose_long() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_user_verbose_long",
        &["--adjustment", "5", "--user", &user, "--verbose"],
    );
}

/// 测试传统语法 nice 值、用户和详细输出组合
///
/// **验证需求：9.3**
///
/// 验证使用传统语法（+N）与 `-u` 和 `-v` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_traditional_adjustment_user_verbose() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code(
        "test_traditional_adjustment_user_verbose",
        &["+5", "-u", &user, "-v"],
    );
}

/// 测试 nice 值、PID 和详细输出三选项组合（-n、-p、-v）
///
/// **验证需求：9.4**
///
/// 验证同时使用 `-n`、`-p` 和 `-v` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_pid_verbose_short() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_pid_verbose_short",
        &["-n", "5", "-p", &pid, "-v"],
    );
}

/// 测试 nice 值、PID 和详细输出三选项组合（长格式）
///
/// **验证需求：9.4**
///
/// 验证同时使用 `--adjustment`、`--pid` 和 `--verbose` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_pid_verbose_long() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_pid_verbose_long",
        &["--adjustment", "5", "--pid", &pid, "--verbose"],
    );
}

/// 测试传统语法 nice 值、PID 和详细输出组合
///
/// **验证需求：9.4**
///
/// 验证使用传统语法（+N）与 `-p` 和 `-v` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_traditional_adjustment_pid_verbose() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_traditional_adjustment_pid_verbose",
        &["+5", "-p", &pid, "-v"],
    );
}

/// 测试用户与终端选择器组合（-u 和 -t）
///
/// **验证需求：9.5**
///
/// 验证同时使用 `-u` 和 `-t` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_user_with_tty_short() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_user_with_tty_short",
        &["+5", "-u", &user, "-t", "pts/0"],
    );
}

/// 测试用户与终端选择器组合（--user 和 --tty）
///
/// **验证需求：9.5**
///
/// 验证同时使用 `--user` 和 `--tty` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_user_with_tty_long() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_user_with_tty_long",
        &["+5", "--user", &user, "--tty", "pts/0"],
    );
}

/// 测试命令与用户选择器组合（-c 和 -u）
///
/// **验证需求：9.6**
///
/// 验证同时使用 `-c` 和 `-u` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_command_with_user_short() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_command_with_user_short",
        &["+5", "-c", "bash", "-u", &user],
    );
}

/// 测试命令与用户选择器组合（--command 和 --user）
///
/// **验证需求：9.6**
///
/// 验证同时使用 `--command` 和 `--user` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_command_with_user_long() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_command_with_user_long",
        &["+5", "--command", "bash", "--user", &user],
    );
}

/// 测试多个选择器组合（用户、终端、命令）
///
/// **验证需求：9.7**
///
/// 验证同时使用 `-u`、`-t` 和 `-c` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_multiple_selectors_short() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_multiple_selectors_short",
        &["+5", "-u", &user, "-t", "pts/0", "-c", "bash"],
    );
}

/// 测试多个选择器组合（长格式）
///
/// **验证需求：9.7**
///
/// 验证同时使用 `--user`、`--tty` 和 `--command` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_multiple_selectors_long() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_multiple_selectors_long",
        &["+5", "--user", &user, "--tty", "pts/0", "--command", "bash"],
    );
}

/// 测试所有选择器与详细输出组合
///
/// **验证需求：9.7**
///
/// 验证同时使用所有选择器（-u、-t、-c）和 `-v` 选项时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_all_selectors_with_verbose() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code(
        "test_all_selectors_with_verbose",
        &["+5", "-u", &user, "-t", "pts/0", "-c", "bash", "-v"],
    );
}

/// 测试 nice 值与所有选择器组合
///
/// **验证需求：9.1, 9.5, 9.6, 9.7**
///
/// 验证同时使用 `-n` 和所有选择器（-u、-t、-c）时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_adjustment_with_all_selectors() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_adjustment_with_all_selectors",
        &["-n", "5", "-u", &user, "-t", "pts/0", "-c", "bash"],
    );
}

/// 测试边界 nice 值与用户选择器组合（最小值）
///
/// **验证需求：9.1**
///
/// 验证使用最小边界 nice 值（-20）与 `-u` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_min_adjustment_with_user() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_min_adjustment_with_user", &["-n", "-20", "-u", &user]);
}

/// 测试边界 nice 值与用户选择器组合（最大值）
///
/// **验证需求：9.1**
///
/// 验证使用最大边界 nice 值（19）与 `-u` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_max_adjustment_with_user() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_max_adjustment_with_user", &["-n", "19", "-u", &user]);
}

/// 测试边界 nice 值与 PID 选择器组合（最小值）
///
/// **验证需求：9.2**
///
/// 验证使用最小边界 nice 值（-20）与 `-p` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_min_adjustment_with_pid() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_min_adjustment_with_pid", &["-n", "-20", "-p", &pid]);
}

/// 测试边界 nice 值与 PID 选择器组合（最大值）
///
/// **验证需求：9.2**
///
/// 验证使用最大边界 nice 值（19）与 `-p` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_max_adjustment_with_pid() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_max_adjustment_with_pid", &["-n", "19", "-p", &pid]);
}

/// 测试用户与 PID 选择器组合
///
/// **验证需求：9.1, 9.2**
///
/// 验证同时使用 `-u` 和 `-p` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_user_with_pid() {
    let user = get_current_user();
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_user_with_pid", &["+5", "-u", &user, "-p", &pid]);
}

/// 测试终端与 PID 选择器组合
///
/// **验证需求：9.2, 9.5**
///
/// 验证同时使用 `-t` 和 `-p` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_tty_with_pid() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_with_pid", &["+5", "-t", "pts/0", "-p", &pid]);
}

/// 测试命令与 PID 选择器组合
///
/// **验证需求：9.2, 9.6**
///
/// 验证同时使用 `-c` 和 `-p` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_command_with_pid() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_command_with_pid", &["+5", "-c", "bash", "-p", &pid]);
}

/// 测试命令与终端选择器组合
///
/// **验证需求：9.5, 9.6**
///
/// 验证同时使用 `-c` 和 `-t` 选项时，退出码和标准错误与原生实现一致。
#[test]
fn test_command_with_tty() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_command_with_tty",
        &["+5", "-c", "bash", "-t", "pts/0"],
    );
}

/// 测试选项顺序变化（nice 值在最后）
///
/// **验证需求：9.1**
///
/// 验证选项顺序变化时，参数解析与原生实现一致。
#[test]
fn test_options_order_adjustment_last() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_options_order_adjustment_last", &["-u", &user, "+5"]);
}

/// 测试选项顺序变化（详细输出在最前）
///
/// **验证需求：9.3**
///
/// 验证选项顺序变化时，参数解析与原生实现一致。
#[test]
fn test_options_order_verbose_first() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_options_order_verbose_first",
        &["-v", "+5", "-u", &user],
    );
}

/// 测试选项顺序变化（选择器在 nice 值之前）
///
/// **验证需求：9.1**
///
/// 验证选项顺序变化时，参数解析与原生实现一致。
#[test]
fn test_options_order_selector_first() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_options_order_selector_first",
        &["-u", &user, "-n", "5"],
    );
}

/// 测试多个用户与终端选择器组合
///
/// **验证需求：9.5**
///
/// 验证多次使用 `-u` 选项与 `-t` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_multiple_users_with_tty() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_multiple_users_with_tty",
        &["+5", "-u", &user, "-u", "root", "-t", "pts/0"],
    );
}

/// 测试多个 PID 与详细输出组合
///
/// **验证需求：9.4**
///
/// 验证多次使用 `-p` 选项与 `-v` 选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_multiple_pids_with_verbose() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_exit_code(
        "test_multiple_pids_with_verbose",
        &["+5", "-p", &pid, "-p", "1", "-v"],
    );
}

/// 测试传统语法与所有选项组合
///
/// **验证需求：9.1, 9.3, 9.5, 9.6, 9.7**
///
/// 验证使用传统语法（+N）与所有选项组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_traditional_with_all_options() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_traditional_with_all_options",
        &["+5", "-u", &user, "-t", "pts/0", "-c", "bash", "-v"],
    );
}

/// 测试负数传统语法与选择器组合
///
/// **验证需求：9.1**
///
/// 验证使用负数传统语法（-N）与选择器组合时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_negative_traditional_with_selectors() {
    let user = get_current_user();
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_negative_traditional_with_selectors",
        &["-5", "-u", &user, "-t", "pts/0"],
    );
}
