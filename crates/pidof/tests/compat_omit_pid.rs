//! pidof -o/--omit-pid 选项兼容性测试
//!
//! 验证排除 PID 选项与系统原生 pidof 一致。
//! -o 选项用于排除指定的 PID，支持逗号分隔多个 PID 和 %PPID 特殊值。
//!
//! _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

use compat_test::Comparator;

/// 测试 -o 短选项排除当前进程 PID
#[test]
fn test_omit_pid_short() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_omit_pid_short", &["-o", &pid, "bash"]);
}

/// 测试 --omit-pid 长选项排除当前进程 PID
#[test]
fn test_omit_pid_long() {
    let pid = std::process::id().to_string();
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_omit_pid_long", &["--omit-pid", &pid, "bash"]);
}

/// 测试 -o 选项排除多个 PID（逗号分隔）
#[test]
fn test_omit_pid_multiple() {
    let pid = std::process::id().to_string();
    // 使用当前 PID 和一个不存在的 PID
    let pids = format!("{},99999", pid);
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_omit_pid_multiple", &["-o", &pids, "bash"]);
}

/// 测试 -o %PPID 排除父进程 PID
#[test]
fn test_omit_pid_ppid() {
    let mut comparator = Comparator::new("pidof");
    comparator.compare_header("test_omit_pid_ppid", &["-o", "%PPID", "bash"]);
}

/// 测试 -o 选项缺少参数
#[test]
fn test_omit_pid_missing() {
    let mut comparator = Comparator::new("pidof");
    // 使用 compare_stdout 因为 stderr 可能包含路径差异
    comparator.compare_stdout("test_omit_pid_missing", &["-o"]);
}
