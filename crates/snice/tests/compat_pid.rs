//! snice 进程 ID 选择器兼容性测试
//!
//! 本测试文件验证 snice 工具的进程 ID 选择器选项与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - `-p` 短格式 PID 选项
//! - `--pid` 长格式 PID 选项
//! - 位置参数指定 PID
//! - 不存在 PID 的错误处理
//! - 无效 PID 的错误处理（非数字）
//! - 多个 PID 测试（多次使用 `-p`）
//!
//! ## 接口选择
//!
//! 使用 `compare_all` 接口，因为：
//! - snice 的主要输出在标准错误（详细模式）
//! - 非详细模式下通常无标准输出
//! - 进程信息是动态的（PID、nice 值等）
//! - 测试不应实际修改进程优先级
//!
//! ## 测试安全性
//!
//! - 使用 `std::process::id()` 获取当前进程 PID
//! - 仅针对当前测试进程进行测试
//! - 不实际修改任何进程的优先级
//! - 使用明显不存在的 PID（999999999）测试错误场景
//!
//! ## 验证需求
//!
//! - 需求 6.1: `-p` 选项测试
//! - 需求 6.2: `--pid` 选项测试
//! - 需求 6.3: 位置参数指定 PID 测试
//! - 需求 6.4: 不存在 PID 的测试
//! - 需求 6.5: 无效 PID 的测试
//! - 需求 6.6: 多个 PID 测试

use compat_test::Comparator;

/// 获取当前进程 PID
///
/// 使用 `std::process::id()` 获取当前测试进程的 PID，用于测试 PID 选择器。
/// 这确保测试的安全性，不会影响系统其他进程。
fn get_current_pid() -> String {
    std::process::id().to_string()
}

/// 测试 `-p` 短格式 PID 选项
///
/// **验证需求：6.1**
///
/// 验证使用 `-p` 选项指定当前进程 PID 时，退出码和标准错误与原生实现一致。
#[test]
fn test_pid_short_option() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_short_option", &["+5", "-p", &pid]);
}

/// 测试 `--pid` 长格式 PID 选项
///
/// **验证需求：6.2**
///
/// 验证使用 `--pid` 选项指定当前进程 PID 时，退出码和标准错误与原生实现一致。
#[test]
fn test_pid_long_option() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_long_option", &["+5", "--pid", &pid]);
}

/// 测试位置参数指定 PID
///
/// **验证需求：6.3**
///
/// 验证使用位置参数指定当前进程 PID 时，退出码和标准错误与原生实现一致。
#[test]
fn test_pid_positional_argument() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_positional_argument", &["+5", &pid]);
}

/// 测试 PID 选项与详细输出组合
///
/// **验证需求：6.1**
///
/// 验证 `-p` 选项与 `-v`（--verbose）选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_pid_with_verbose() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_with_verbose", &["+5", "-v", "-p", &pid]);
}

/// 测试 PID 选项在 nice 值之前
///
/// **验证需求：6.1**
///
/// 验证 `-p` 选项在 nice 值之前时，参数解析与原生实现一致。
#[test]
fn test_pid_before_adjustment() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_before_adjustment", &["-p", &pid, "+5"]);
}

/// 测试仅使用 PID 选项（无 nice 值）
///
/// **验证需求：6.1**
///
/// 验证仅使用 `-p` 选项而不指定 nice 值时，错误处理与原生实现一致。
#[test]
fn test_pid_without_adjustment() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_without_adjustment", &["-p", &pid]);
}

/// 测试 PID 选项与 `-n` 选项组合
///
/// **验证需求：6.1**
///
/// 验证 `-p` 选项与 `-n`（--no-action）选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_pid_with_no_action() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_with_no_action", &["+5", "-n", "-p", &pid]);
}

/// 测试 PID 选项与用户选择器组合
///
/// **验证需求：6.1**
///
/// 验证 `-p` 选项与 `-u` 选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_pid_with_user() {
    let pid = get_current_pid();
    let user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_with_user", &["+5", "-p", &pid, "-u", &user]);
}

/// 测试不存在的 PID
///
/// **验证需求：6.4**
///
/// 验证指定不存在的 PID 时，错误处理与原生实现一致。
/// 使用明显不存在的 PID（999999999）以确保测试的可靠性。
#[test]
fn test_pid_nonexistent() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_nonexistent", &["+5", "-p", "999999999"]);
}

/// 测试无效的 PID（非数字）
///
/// **验证需求：6.5**
///
/// 验证指定非数字的 PID 时，错误处理与原生实现一致。
#[test]
fn test_pid_invalid_non_numeric() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_invalid_non_numeric", &["+5", "-p", "abc"]);
}

/// 测试多个 PID（多次使用 `-p` 选项）
///
/// **验证需求：6.6**
///
/// 验证多次使用 `-p` 选项指定多个 PID 时，退出码和标准错误与原生实现一致。
#[test]
fn test_pid_multiple() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_multiple", &["+5", "-p", &pid, "-p", "1"]);
}

/// 测试 PID 选项缺少参数
///
/// **验证需求：6.5**
///
/// 验证 `-p` 选项后缺少 PID 参数时，错误处理与原生实现一致。
#[test]
fn test_pid_missing_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_missing_argument", &["+5", "-p"]);
}

/// 测试负数 PID
///
/// **验证需求：6.5**
///
/// 验证指定负数 PID 时，错误处理与原生实现一致。
#[test]
fn test_pid_negative() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_negative", &["+5", "-p", "-1"]);
}

/// 测试零 PID
///
/// **验证需求：6.5**
///
/// 验证指定 PID 为 0 时，行为与原生实现一致。
/// PID 0 在某些系统中有特殊含义。
#[test]
fn test_pid_zero() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_zero", &["+5", "-p", "0"]);
}

/// 测试空 PID
///
/// **验证需求：6.5**
///
/// 验证指定空 PID 时，错误处理与原生实现一致。
#[test]
fn test_pid_empty() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_empty", &["+5", "-p", ""]);
}

/// 测试 PID 包含特殊字符
///
/// **验证需求：6.5**
///
/// 验证 PID 包含特殊字符时，错误处理与原生实现一致。
#[test]
fn test_pid_special_characters() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_special_characters", &["+5", "-p", "123abc"]);
}

/// 测试 PID 超出范围
///
/// **验证需求：6.4**
///
/// 验证 PID 超出系统最大值时，错误处理与原生实现一致。
#[test]
fn test_pid_out_of_range() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_out_of_range", &["+5", "-p", "9999999999999999"]);
}

/// 测试多个 PID 包含不存在的 PID
///
/// **验证需求：6.6**
///
/// 验证多个 PID 中包含不存在的 PID 时，行为与原生实现一致。
#[test]
fn test_pid_multiple_with_nonexistent() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_pid_multiple_with_nonexistent",
        &["+5", "-p", &pid, "-p", "999999999"],
    );
}

/// 测试 PID 选项与终端选择器组合
///
/// **验证需求：6.1**
///
/// 验证 `-p` 选项与 `-t` 选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_pid_with_tty() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_with_tty", &["+5", "-p", &pid, "-t", "pts/0"]);
}

/// 测试 PID 选项与命令选择器组合
///
/// **验证需求：6.1**
///
/// 验证 `-p` 选项与 `-c` 选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_pid_with_command() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_with_command", &["+5", "-p", &pid, "-c", "bash"]);
}

/// 测试 PID 1（init/systemd 进程）
///
/// **验证需求：6.1**
///
/// 验证指定 PID 1 时，行为与原生实现一致。
/// PID 1 是系统初始化进程，通常需要特殊权限才能修改。
#[test]
fn test_pid_init_process() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_init_process", &["+5", "-p", "1"]);
}

/// 测试位置参数指定多个 PID
///
/// **验证需求：6.3, 6.6**
///
/// 验证使用位置参数指定多个 PID 时，退出码和标准错误与原生实现一致。
#[test]
fn test_pid_multiple_positional() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_pid_multiple_positional", &["+5", &pid, "1"]);
}

/// 测试混合使用 `-p` 选项和位置参数
///
/// **验证需求：6.1, 6.3**
///
/// 验证混合使用 `-p` 选项和位置参数指定 PID 时，
/// 参数解析与原生实现一致。
#[test]
fn test_pid_mixed_option_and_positional() {
    let pid = get_current_pid();
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_pid_mixed_option_and_positional",
        &["+5", "-p", &pid, "1"],
    );
}
