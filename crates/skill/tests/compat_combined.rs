//! 选项组合兼容性测试
//!
//! 本测试模块验证 skill 工具的选项组合功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖信号与各种选择条件的组合、多种选择条件的组合、以及输出控制选项的组合。

use compat_test::Comparator;

/// 测试信号编号与用户选择组合
#[test]
fn test_signal_number_with_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_number_with_user",
        &["-s", "15", "-n", "-u", &current_user],
    );
}

/// 测试信号名称与用户选择组合
#[test]
fn test_signal_name_with_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_name_with_user",
        &["-s", "TERM", "-n", "-u", &current_user],
    );
}

/// 测试传统信号格式与用户选择组合
#[test]
fn test_traditional_signal_with_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_traditional_signal_with_user",
        &["-9", "-n", "-u", &current_user],
    );
}

/// 测试信号编号与终端选择组合
#[test]
fn test_signal_number_with_tty() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_number_with_tty",
        &["-s", "15", "-n", "-t", "pts/0"],
    );
}

/// 测试信号名称与终端选择组合
#[test]
fn test_signal_name_with_tty() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_name_with_tty",
        &["-s", "TERM", "-n", "-t", "pts/0"],
    );
}

/// 测试传统信号格式与终端选择组合
#[test]
fn test_traditional_signal_with_tty() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_traditional_signal_with_tty",
        &["-9", "-n", "-t", "pts/0"],
    );
}

/// 测试信号编号与命令选择组合
#[test]
fn test_signal_number_with_command() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_number_with_command",
        &["-s", "15", "-n", "-c", "bash"],
    );
}

/// 测试信号名称与命令选择组合
#[test]
fn test_signal_name_with_command() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_name_with_command",
        &["-s", "TERM", "-n", "-c", "bash"],
    );
}

/// 测试传统信号格式与命令选择组合
#[test]
fn test_traditional_signal_with_command() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_traditional_signal_with_command",
        &["-9", "-n", "-c", "bash"],
    );
}

/// 测试信号编号与 PID 选择组合
#[test]
fn test_signal_number_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_number_with_pid",
        &["-s", "15", "-n", "-p", &pid],
    );
}

/// 测试信号名称与 PID 选择组合
#[test]
fn test_signal_name_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_name_with_pid",
        &["-s", "TERM", "-n", "-p", &pid],
    );
}

/// 测试传统信号格式与 PID 选择组合
#[test]
fn test_traditional_signal_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_traditional_signal_with_pid",
        &["-9", "-n", "-p", &pid],
    );
}

/// 测试用户与终端选择组合
#[test]
fn test_user_with_tty() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_with_tty",
        &["-n", "-u", &current_user, "-t", "pts/0"],
    );
}

/// 测试用户与命令选择组合
#[test]
fn test_user_with_command() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_with_command",
        &["-n", "-u", &current_user, "-c", "bash"],
    );
}

/// 测试用户与 PID 选择组合
#[test]
fn test_user_with_pid() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_with_pid",
        &["-n", "-u", &current_user, "-p", &pid],
    );
}

/// 测试终端与命令选择组合
#[test]
fn test_tty_with_command() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_tty_with_command",
        &["-n", "-t", "pts/0", "-c", "bash"],
    );
}

/// 测试终端与 PID 选择组合
#[test]
fn test_tty_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_tty_with_pid", &["-n", "-t", "pts/0", "-p", &pid]);
}

/// 测试命令与 PID 选择组合
#[test]
fn test_command_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_command_with_pid", &["-n", "-c", "bash", "-p", &pid]);
}

/// 测试三种选择条件组合：用户、终端、命令
#[test]
fn test_user_tty_command() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_tty_command",
        &["-n", "-u", &current_user, "-t", "pts/0", "-c", "bash"],
    );
}

/// 测试三种选择条件组合：用户、终端、PID
#[test]
fn test_user_tty_pid() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_tty_pid",
        &["-n", "-u", &current_user, "-t", "pts/0", "-p", &pid],
    );
}

/// 测试三种选择条件组合：用户、命令、PID
#[test]
fn test_user_command_pid() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_user_command_pid",
        &["-n", "-u", &current_user, "-c", "bash", "-p", &pid],
    );
}

/// 测试三种选择条件组合：终端、命令、PID
#[test]
fn test_tty_command_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_tty_command_pid",
        &["-n", "-t", "pts/0", "-c", "bash", "-p", &pid],
    );
}

/// 测试四种选择条件组合：用户、终端、命令、PID
#[test]
fn test_all_selection_criteria() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_all_selection_criteria",
        &[
            "-n",
            "-u",
            &current_user,
            "-t",
            "pts/0",
            "-c",
            "bash",
            "-p",
            &pid,
        ],
    );
}

/// 测试信号与多种选择条件组合
#[test]
fn test_signal_with_multiple_criteria() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_with_multiple_criteria",
        &[
            "-s",
            "TERM",
            "-n",
            "-u",
            &current_user,
            "-c",
            "bash",
            "-p",
            &pid,
        ],
    );
}

/// 测试详细输出与用户选择组合
#[test]
fn test_verbose_with_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_user", &["-v", "-n", "-u", &current_user]);
}

/// 测试详细输出与终端选择组合
#[test]
fn test_verbose_with_tty() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_tty", &["-v", "-n", "-t", "pts/0"]);
}

/// 测试详细输出与命令选择组合
#[test]
fn test_verbose_with_command() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_command", &["-v", "-n", "-c", "bash"]);
}

/// 测试详细输出与 PID 选择组合
#[test]
fn test_verbose_with_pid() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_verbose_with_pid", &["-v", "-n", "-p", &pid]);
}

/// 测试详细输出与信号和用户组合
#[test]
fn test_verbose_with_signal_and_user() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_signal_and_user",
        &["-v", "-s", "TERM", "-n", "-u", &current_user],
    );
}

/// 测试详细输出与信号和多种选择条件组合
#[test]
fn test_verbose_with_signal_and_multiple_criteria() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_signal_and_multiple_criteria",
        &[
            "-v",
            "-s",
            "KILL",
            "-n",
            "-u",
            &current_user,
            "-c",
            "bash",
            "-p",
            &pid,
        ],
    );
}

/// 测试模拟模式与详细输出和信号组合
#[test]
fn test_no_action_verbose_signal() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_verbose_signal",
        &["-n", "-v", "-s", "TERM", "-p", &pid],
    );
}

/// 测试模拟模式与详细输出和多种选择条件组合
#[test]
fn test_no_action_verbose_multiple_criteria() {
    let pid = std::process::id().to_string();
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_no_action_verbose_multiple_criteria",
        &["-n", "-v", "-u", &current_user, "-t", "pts/0", "-p", &pid],
    );
}

/// 测试多个用户选择组合
#[test]
fn test_multiple_users() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_multiple_users",
        &["-n", "-u", &current_user, "-u", &current_user],
    );
}

/// 测试多个终端选择组合
#[test]
fn test_multiple_ttys() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_multiple_ttys", &["-n", "-t", "pts/0", "-t", "pts/1"]);
}

/// 测试多个命令选择组合
#[test]
fn test_multiple_commands() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_multiple_commands", &["-n", "-c", "bash", "-c", "zsh"]);
}

/// 测试多个 PID 选择组合
#[test]
fn test_multiple_pids() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_multiple_pids", &["-n", "-p", &pid, "-p", "1"]);
}

/// 测试信号与多个用户组合
#[test]
fn test_signal_with_multiple_users() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_with_multiple_users",
        &["-s", "TERM", "-n", "-u", &current_user, "-u", "root"],
    );
}

/// 测试信号与多个终端组合
#[test]
fn test_signal_with_multiple_ttys() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_with_multiple_ttys",
        &["-s", "TERM", "-n", "-t", "pts/0", "-t", "pts/1"],
    );
}

/// 测试信号与多个命令组合
#[test]
fn test_signal_with_multiple_commands() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_with_multiple_commands",
        &["-s", "TERM", "-n", "-c", "bash", "-c", "zsh"],
    );
}

/// 测试信号与多个 PID 组合
#[test]
fn test_signal_with_multiple_pids() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_signal_with_multiple_pids",
        &["-s", "TERM", "-n", "-p", &pid, "-p", "1"],
    );
}

/// 测试详细输出与多个选择条件组合
#[test]
fn test_verbose_with_multiple_users() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_verbose_with_multiple_users",
        &["-v", "-n", "-u", &current_user, "-u", &current_user],
    );
}

/// 测试长选项组合：信号、用户、详细输出
#[test]
fn test_long_options_combination() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_long_options_combination",
        &[
            "--signal",
            "TERM",
            "--no-action",
            "--user",
            &current_user,
            "--verbose",
        ],
    );
}

/// 测试混合短长选项组合
#[test]
fn test_mixed_short_long_options() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_mixed_short_long_options",
        &["-s", "TERM", "--no-action", "-p", &pid, "--verbose"],
    );
}

/// 测试位置参数与选项组合
#[test]
fn test_positional_with_options() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_positional_with_options", &["-n", "-s", "TERM", &pid]);
}

/// 测试位置参数用户名与其他选项组合
#[test]
fn test_positional_user_with_options() {
    let current_user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("skill");
    comparator.compare_header(
        "test_positional_user_with_options",
        &["-n", "-s", "TERM", "-c", "bash", &current_user],
    );
}
