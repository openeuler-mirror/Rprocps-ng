//! ps 自定义格式选项兼容性测试
//!
//! 测试自定义格式选项的兼容性：`-o pid`, `-o pid,ppid`, `-o pid,ppid,comm`,
//! `-o pid,ppid,comm,args`, `-o user,pid,%cpu,%mem,vsz,rss,tty,stat,start,time,command`,
//! `-o pid:10,comm:20`, `-o pid=PID,comm=COMMAND`, `-eo pid,comm`, `-Ao pid,comm`
//!
//! 注意：这些选项的输出包含动态数据（PID、进程列表、CPU/内存使用率等），
//! 因此使用 compare_header 来验证退出码和表头格式的兼容性，而不是比较动态变化的标准输出。
//!
//! _Requirements: 11.1-11.9_

use compat_test::Comparator;

/// 测试 `ps -o pid` - 仅显示 PID 列
#[test]
fn test_o_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_o_pid", &["-o", "pid"]);
}

/// 测试 `ps -o pid,ppid` - 显示 PID 和 PPID 列
#[test]
fn test_o_pid_ppid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_o_pid_ppid", &["-o", "pid,ppid"]);
}

/// 测试 `ps -o pid,ppid,comm` - 显示 PID、PPID 和命令名列
#[test]
fn test_o_pid_ppid_comm() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_o_pid_ppid_comm", &["-o", "pid,ppid,comm"]);
}

/// 测试 `ps -o pid,ppid,comm,args` - 显示 PID、PPID、命令名和参数列
#[test]
fn test_o_pid_ppid_comm_args() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_o_pid_ppid_comm_args", &["-o", "pid,ppid,comm,args"]);
}

/// 测试 `ps -o user,pid,%cpu,%mem,vsz,rss,tty,stat,start,time,command` - 类似 aux 的自定义格式
#[test]
fn test_o_aux_like() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header(
        "test_o_aux_like",
        &[
            "-o",
            "user,pid,%cpu,%mem,vsz,rss,tty,stat,start,time,command",
        ],
    );
}

/// 测试 `ps -o pid:10,comm:20` - 带宽度指定的自定义格式
#[test]
fn test_o_with_width() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_o_with_width", &["-o", "pid:10,comm:20"]);
}

/// 测试 `ps -o pid=PID,comm=COMMAND` - 带自定义表头的格式
#[test]
fn test_o_with_custom_header() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_o_with_custom_header", &["-o", "pid=PID,comm=COMMAND"]);
}

/// 测试 `ps -eo pid,comm` - 显示所有进程的 PID 和命令名
#[test]
fn test_eo_pid_comm() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_eo_pid_comm", &["-eo", "pid,comm"]);
}

/// 测试 `ps -Ao pid,comm` - 显示所有进程的 PID 和命令名（-A 选项）
#[test]
fn test_ao_pid_comm() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_ao_pid_comm", &["-Ao", "pid,comm"]);
}
