//! ps 格式与选择组合选项兼容性测试
//!
//! 测试格式选项与选择选项组合的兼容性：`-u root -f`, `-u root -l`, `-p 1 -o pid,comm,args`,
//! `-C init -f`, `-e --sort pid`, `-e --sort -pid`, `-e --no-headers`,
//! `aux --sort -%mem`, `aux --sort -%cpu`
//!
//! 注意：这些组合选项的输出包含动态数据（PID、进程列表、CPU/内存使用率等），
//! 因此使用 compare_header 来验证退出码和表头格式的兼容性，而不是比较动态变化的标准输出。
//!
//! _Requirements: 10.1-10.9_

use compat_test::Comparator;

/// 测试 `ps -u root -f` - 显示 root 用户进程的完整格式
#[test]
fn test_u_root_f() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_u_root_f", &["-u", "root", "-f"]);
}

/// 测试 `ps -u root -l` - 显示 root 用户进程的长格式
#[test]
fn test_u_root_l() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_u_root_l", &["-u", "root", "-l"]);
}

/// 测试 `ps -p 1 -o pid,comm,args` - 显示 PID 1 的自定义格式
#[test]
fn test_p_1_o_pid_comm_args() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header(
        "test_p_1_o_pid_comm_args",
        &["-p", "1", "-o", "pid,comm,args"],
    );
}

/// 测试 `ps -C init -f` - 显示名为 init 的进程的完整格式
#[test]
fn test_c_init_f() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_c_init_f", &["-C", "init", "-f"]);
}

/// 测试 `ps -e --sort pid` - 显示所有进程并按 PID 升序排序
#[test]
fn test_e_sort_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_e_sort_pid", &["-e", "--sort", "pid"]);
}

/// 测试 `ps -e --sort -pid` - 显示所有进程并按 PID 降序排序
#[test]
fn test_e_sort_minus_pid() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_e_sort_minus_pid", &["-e", "--sort", "-pid"]);
}

/// 测试 `ps -e --no-headers` - 显示所有进程但不显示表头
#[test]
fn test_e_no_headers() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_e_no_headers", &["-e", "--no-headers"]);
}

/// 测试 `ps aux --sort -%mem` - BSD 风格显示所有进程并按内存使用率降序排序
#[test]
fn test_aux_sort_minus_mem() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_aux_sort_minus_mem", &["aux", "--sort", "-%mem"]);
}

/// 测试 `ps aux --sort -%cpu` - BSD 风格显示所有进程并按 CPU 使用率降序排序
#[test]
fn test_aux_sort_minus_cpu() {
    let mut comparator = Comparator::new("ps");
    comparator.compare_header("test_aux_sort_minus_cpu", &["aux", "--sort", "-%cpu"]);
}
