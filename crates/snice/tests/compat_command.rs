//! snice 命令选择器兼容性测试
//!
//! 本测试文件验证 snice 工具的命令选择器选项与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - `-c` 短格式命令选项
//! - `--command` 长格式命令选项
//! - 不存在命令的测试（无匹配进程）
//! - 多个命令测试（多次使用 `-c`）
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
//! - 使用常见命令名（如 `bash`）
//! - 不实际修改任何进程的优先级
//! - 使用明显不存在的命令名测试错误场景
//!
//! ## 验证需求
//!
//! - 需求 5.1: `-c` 选项测试
//! - 需求 5.2: `--command` 选项测试
//! - 需求 5.3: 不存在命令的测试
//! - 需求 5.4: 多个命令测试

use compat_test::Comparator;

/// 测试 `-c` 短格式命令选项
///
/// **验证需求：5.1**
///
/// 验证使用 `-c` 选项指定命令名时，退出码和标准错误与原生实现一致。
/// 使用常见的命令名 `bash`。
#[test]
fn test_command_short_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_short_option", &["+5", "-c", "bash"]);
}

/// 测试 `--command` 长格式命令选项
///
/// **验证需求：5.2**
///
/// 验证使用 `--command` 选项指定命令名时，退出码和标准错误与原生实现一致。
/// 使用常见的命令名 `bash`。
#[test]
fn test_command_long_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_long_option", &["+5", "--command", "bash"]);
}

/// 测试不存在的命令
///
/// **验证需求：5.3**
///
/// 验证指定不存在的命令名时，行为与原生实现一致（无匹配进程）。
/// 使用明显不存在的命令名以确保测试的可靠性。
#[test]
fn test_command_nonexistent() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_command_nonexistent",
        &["+5", "-c", "nonexistent_command_xyz_12345"],
    );
}

/// 测试多个命令（多次使用 `-c` 选项）
///
/// **验证需求：5.4**
///
/// 验证多次使用 `-c` 选项指定多个命令时，退出码和标准错误与原生实现一致。
#[test]
fn test_command_multiple() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_multiple", &["+5", "-c", "bash", "-c", "sh"]);
}

/// 测试命令选项与详细输出组合
///
/// **验证需求：5.1**
///
/// 验证 `-c` 选项与 `-v`（--verbose）选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_command_with_verbose() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_with_verbose", &["+5", "-v", "-c", "bash"]);
}

/// 测试空命令名
///
/// **验证需求：5.3**
///
/// 验证指定空命令名时，错误处理与原生实现一致。
#[test]
fn test_command_empty() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_empty", &["+5", "-c", ""]);
}

/// 测试命令选项缺少参数
///
/// **验证需求：5.3**
///
/// 验证 `-c` 选项后缺少命令名参数时，错误处理与原生实现一致。
#[test]
fn test_command_missing_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_missing_argument", &["+5", "-c"]);
}

/// 测试命令名包含路径
///
/// **验证需求：5.1**
///
/// 验证命令名包含路径时，行为与原生实现一致。
#[test]
fn test_command_with_path() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_with_path", &["+5", "-c", "/bin/bash"]);
}

/// 测试命令选项在 nice 值之前
///
/// **验证需求：5.1**
///
/// 验证 `-c` 选项在 nice 值之前时，参数解析与原生实现一致。
#[test]
fn test_command_before_adjustment() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_before_adjustment", &["-c", "bash", "+5"]);
}

/// 测试仅使用命令选项（无 nice 值）
///
/// **验证需求：5.1**
///
/// 验证仅使用 `-c` 选项而不指定 nice 值时，错误处理与原生实现一致。
#[test]
fn test_command_without_adjustment() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_without_adjustment", &["-c", "bash"]);
}

/// 测试命令名包含特殊字符
///
/// **验证需求：5.1**
///
/// 验证命令名包含特殊字符时，行为与原生实现一致。
#[test]
fn test_command_special_characters() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_command_special_characters",
        &["+5", "-c", "command-name_123"],
    );
}

/// 测试命令选项与用户选择器组合
///
/// **验证需求：5.1**
///
/// 验证 `-c` 选项与 `-u` 选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_command_with_user() {
    let user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_with_user", &["+5", "-c", "bash", "-u", &user]);
}

/// 测试命令选项与终端选择器组合
///
/// **验证需求：5.1**
///
/// 验证 `-c` 选项与 `-t` 选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_command_with_tty() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all(
        "test_command_with_tty",
        &["+5", "-c", "bash", "-t", "pts/0"],
    );
}

/// 测试常见系统命令
///
/// **验证需求：5.1**
///
/// 验证使用常见系统命令名时，行为与原生实现一致。
#[test]
fn test_command_common_system_commands() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_systemd", &["+5", "-c", "systemd"]);
}

/// 测试命令名大小写敏感性
///
/// **验证需求：5.1**
///
/// 验证命令名大小写处理与原生实现一致。
#[test]
fn test_command_case_sensitivity() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_case_sensitivity", &["+5", "-c", "BASH"]);
}

/// 测试命令选项与 `-n` 选项组合
///
/// **验证需求：5.1**
///
/// 验证 `-c` 选项与 `-n`（--no-action）选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_command_with_no_action() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_command_with_no_action", &["+5", "-n", "-c", "bash"]);
}
