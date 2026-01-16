//! ps 列表选择选项兼容性测试
//!
//! 测试按列表选择进程的选项兼容性：
//! `-C`, `-G`, `--Group`, `-g`, `--group`, `-p`, `--pid`, `--ppid`,
//! `-q`, `--quick-pid`, `-s`, `--sid`, `-t`, `--tty`, `-u`, `--user`, `-U`, `--User`
//!
//! 注意：这些选项的输出包含动态数据（PID、进程列表），因此使用 compare_header
//! 来验证退出码和错误输出的兼容性，而不是比较动态变化的标准输出。
//!
//! _Requirements: 3.1-3.20_

use compat_test::Comparator;

/// 测试 `ps -C init` - 按命令名选择进程
#[test]
fn test_select_by_command() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_command", &["-C", "init"]);
}

/// 测试 `ps -C init,systemd` - 按多个命令名选择进程
#[test]
fn test_select_by_command_multiple() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_command_multiple", &["-C", "init,systemd"]);
}

/// 测试 `ps -G root` - 按真实组 ID 选择进程
#[test]
fn test_select_by_real_group() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_real_group", &["-G", "root"]);
}

/// 测试 `ps --Group root` - 按真实组 ID 选择进程（长选项）
#[test]
fn test_select_by_real_group_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_real_group_long", &["--Group", "root"]);
}

/// 测试 `ps -g root` - 按会话或有效组 ID 选择进程
#[test]
fn test_select_by_session_or_effective_group() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_session_or_effective_group", &["-g", "root"]);
}

/// 测试 `ps --group root` - 按会话或有效组 ID 选择进程（长选项）
#[test]
fn test_select_by_session_or_effective_group_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header(
        "test_select_by_session_or_effective_group_long",
        &["--group", "root"],
    );
}

/// 测试 `ps -p 1` - 按 PID 选择进程
#[test]
fn test_select_by_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_pid", &["-p", "1"]);
}

/// 测试 `ps --pid 1` - 按 PID 选择进程（长选项）
#[test]
fn test_select_by_pid_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_pid_long", &["--pid", "1"]);
}

/// 测试 `ps -p 1,2` - 按多个 PID 选择进程
#[test]
fn test_select_by_pid_multiple() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_pid_multiple", &["-p", "1,2"]);
}

/// 测试 `ps --ppid 1` - 按父 PID 选择进程
#[test]
fn test_select_by_ppid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_ppid", &["--ppid", "1"]);
}

/// 测试 `ps -q 1` - 快速模式按 PID 选择进程
#[test]
fn test_select_by_quick_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_quick_pid", &["-q", "1"]);
}

/// 测试 `ps --quick-pid 1` - 快速模式按 PID 选择进程（长选项）
#[test]
fn test_select_by_quick_pid_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_quick_pid_long", &["--quick-pid", "1"]);
}

/// 测试 `ps -s 1` - 按会话 ID 选择进程
#[test]
fn test_select_by_session() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_session", &["-s", "1"]);
}

/// 测试 `ps --sid 1` - 按会话 ID 选择进程（长选项）
#[test]
fn test_select_by_session_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_session_long", &["--sid", "1"]);
}

/// 测试 `ps -t pts/0` - 按终端选择进程
#[test]
fn test_select_by_tty() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_tty", &["-t", "pts/0"]);
}

/// 测试 `ps --tty pts/0` - 按终端选择进程（长选项）
#[test]
fn test_select_by_tty_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_tty_long", &["--tty", "pts/0"]);
}

/// 测试 `ps -u root` - 按有效用户 ID 选择进程
#[test]
fn test_select_by_effective_user() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_effective_user", &["-u", "root"]);
}

/// 测试 `ps --user root` - 按有效用户 ID 选择进程（长选项）
#[test]
fn test_select_by_effective_user_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_effective_user_long", &["--user", "root"]);
}

/// 测试 `ps -U root` - 按真实用户 ID 选择进程
#[test]
fn test_select_by_real_user() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_real_user", &["-U", "root"]);
}

/// 测试 `ps --User root` - 按真实用户 ID 选择进程（长选项）
#[test]
fn test_select_by_real_user_long() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_select_by_real_user_long", &["--User", "root"]);
}
