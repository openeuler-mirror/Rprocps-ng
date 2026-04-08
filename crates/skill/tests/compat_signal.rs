//! 信号指定兼容性测试
//!
//! 本测试模块验证 skill 工具的信号指定功能与原生 procps-ng skill 工具的兼容性。
//! 测试覆盖多种信号指定格式：数字、名称、SIG前缀、传统格式等。

use compat_test::Comparator;

/// 测试 `-s <number>` 格式指定信号编号 9 (SIGKILL)
#[test]
fn test_signal_number_9() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_number_9", &["-s", "9", "-n"]);
}

/// 测试 `-s <number>` 格式指定信号编号 15 (SIGTERM)
#[test]
fn test_signal_number_15() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_number_15", &["-s", "15", "-n"]);
}

/// 测试 `-s <number>` 格式指定信号编号 1 (SIGHUP)
#[test]
fn test_signal_number_1() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_number_1", &["-s", "1", "-n"]);
}

/// 测试 `-s <name>` 格式指定信号名称 TERM
#[test]
fn test_signal_name_term() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_name_term", &["-s", "TERM", "-n"]);
}

/// 测试 `-s <name>` 格式指定信号名称 KILL
#[test]
fn test_signal_name_kill() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_name_kill", &["-s", "KILL", "-n"]);
}

/// 测试 `-s <name>` 格式指定信号名称 HUP
#[test]
fn test_signal_name_hup() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_name_hup", &["-s", "HUP", "-n"]);
}

/// 测试 `-s <name>` 格式指定信号名称 INT
#[test]
fn test_signal_name_int() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_name_int", &["-s", "INT", "-n"]);
}

/// 测试 `-s SIG<name>` 格式指定信号 SIGTERM
#[test]
fn test_signal_signame_sigterm() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_signame_sigterm", &["-s", "SIGTERM", "-n"]);
}

/// 测试 `-s SIG<name>` 格式指定信号 SIGKILL
#[test]
fn test_signal_signame_sigkill() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_signame_sigkill", &["-s", "SIGKILL", "-n"]);
}

/// 测试 `-s SIG<name>` 格式指定信号 SIGHUP
#[test]
fn test_signal_signame_sighup() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_signame_sighup", &["-s", "SIGHUP", "-n"]);
}

/// 测试 `--signal <signal>` 长选项指定信号编号
#[test]
fn test_signal_long_number() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_long_number", &["--signal", "9", "-n"]);
}

/// 测试 `--signal <signal>` 长选项指定信号名称
#[test]
fn test_signal_long_name() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_long_name", &["--signal", "TERM", "-n"]);
}

/// 测试 `--signal <signal>` 长选项指定 SIG 前缀信号
#[test]
fn test_signal_long_signame() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_signal_long_signame", &["--signal", "SIGTERM", "-n"]);
}

/// 测试 `-<number>` 传统格式指定信号编号 9
#[test]
fn test_traditional_number_9() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_number_9", &["-9", "-n"]);
}

/// 测试 `-<number>` 传统格式指定信号编号 15
#[test]
fn test_traditional_number_15() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_number_15", &["-15", "-n"]);
}

/// 测试 `-<number>` 传统格式指定信号编号 1
#[test]
fn test_traditional_number_1() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_number_1", &["-1", "-n"]);
}

/// 测试 `-<name>` 传统格式指定信号名称 TERM
#[test]
fn test_traditional_name_term() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_name_term", &["-TERM", "-n"]);
}

/// 测试 `-<name>` 传统格式指定信号名称 KILL
#[test]
fn test_traditional_name_kill() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_name_kill", &["-KILL", "-n"]);
}

/// 测试 `-<name>` 传统格式指定信号名称 HUP
#[test]
fn test_traditional_name_hup() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_name_hup", &["-HUP", "-n"]);
}

/// 测试 `-SIG<name>` 传统格式指定信号 SIGTERM
#[test]
fn test_traditional_signame_sigterm() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_signame_sigterm", &["-SIGTERM", "-n"]);
}

/// 测试 `-SIG<name>` 传统格式指定信号 SIGKILL
#[test]
fn test_traditional_signame_sigkill() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_signame_sigkill", &["-SIGKILL", "-n"]);
}

/// 测试 `-SIG<name>` 传统格式指定信号 SIGHUP
#[test]
fn test_traditional_signame_sighup() {
    let mut comparator = Comparator::new("skill");
    comparator.compare_header("test_traditional_signame_sighup", &["-SIGHUP", "-n"]);
}
