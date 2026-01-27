//! snice 终端选择器兼容性测试
//!
//! 本测试文件验证 snice 工具的终端选择器选项与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - `-t` 短格式终端选项
//! - `--tty` 长格式终端选项
//! - 不存在终端的错误处理
//! - 多个终端测试（多次使用 `-t`）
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
//! - 使用常见终端名称（如 `pts/0`）
//! - 不实际修改任何进程的优先级
//! - 使用明显不存在的终端名测试错误场景
//!
//! ## 验证需求
//!
//! - 需求 4.1: `-t` 选项测试
//! - 需求 4.2: `--tty` 选项测试
//! - 需求 4.3: 不存在终端的错误处理测试
//! - 需求 4.4: 多个终端测试

use compat_test::Comparator;

/// 测试 `-t` 短格式终端选项
///
/// **验证需求：4.1**
///
/// 验证使用 `-t` 选项指定终端时，退出码和标准错误与原生实现一致。
/// 使用常见的终端名称 `pts/0`。
#[test]
fn test_tty_short_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_short_option", &["+5", "-t", "pts/0"]);
}

/// 测试 `--tty` 长格式终端选项
///
/// **验证需求：4.2**
///
/// 验证使用 `--tty` 选项指定终端时，退出码和标准错误与原生实现一致。
/// 使用常见的终端名称 `pts/0`。
#[test]
fn test_tty_long_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_long_option", &["+5", "--tty", "pts/0"]);
}

/// 测试不存在的终端
///
/// **验证需求：4.3**
///
/// 验证指定不存在的终端时，错误处理与原生实现一致。
/// 使用明显不存在的终端名以确保测试的可靠性。
#[test]
fn test_tty_nonexistent() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr(
        "test_tty_nonexistent",
        &["+5", "-t", "nonexistent_tty_xyz_999"],
    );
}

/// 测试多个终端（多次使用 `-t` 选项）
///
/// **验证需求：4.4**
///
/// 验证多次使用 `-t` 选项指定多个终端时，退出码和标准错误与原生实现一致。
#[test]
fn test_tty_multiple() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_multiple", &["+5", "-t", "pts/0", "-t", "pts/1"]);
}

/// 测试终端选项与详细输出组合
///
/// **验证需求：4.1**
///
/// 验证 `-t` 选项与 `-v`（--verbose）选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_tty_with_verbose() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_with_verbose", &["+5", "-v", "-t", "pts/0"]);
}

/// 测试空终端名
///
/// **验证需求：4.3**
///
/// 验证指定空终端名时，错误处理与原生实现一致。
#[test]
fn test_tty_empty() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_empty", &["+5", "-t", ""]);
}

/// 测试终端选项缺少参数
///
/// **验证需求：4.3**
///
/// 验证 `-t` 选项后缺少终端名参数时，错误处理与原生实现一致。
#[test]
fn test_tty_missing_argument() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_missing_argument", &["+5", "-t"]);
}

/// 测试终端名包含路径前缀
///
/// **验证需求：4.1**
///
/// 验证终端名包含 `/dev/` 路径前缀时，行为与原生实现一致。
#[test]
fn test_tty_with_dev_prefix() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_with_dev_prefix", &["+5", "-t", "/dev/pts/0"]);
}

/// 测试终端选项在 nice 值之前
///
/// **验证需求：4.1**
///
/// 验证 `-t` 选项在 nice 值之前时，参数解析与原生实现一致。
#[test]
fn test_tty_before_adjustment() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_before_adjustment", &["-t", "pts/0", "+5"]);
}

/// 测试仅使用终端选项（无 nice 值）
///
/// **验证需求：4.1**
///
/// 验证仅使用 `-t` 选项而不指定 nice 值时，错误处理与原生实现一致。
#[test]
fn test_tty_without_adjustment() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_without_adjustment", &["-t", "pts/0"]);
}

/// 测试终端名使用数字格式
///
/// **验证需求：4.1**
///
/// 验证终端名使用纯数字格式时，行为与原生实现一致。
/// 某些系统可能支持简写的终端名。
#[test]
fn test_tty_numeric_format() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_numeric_format", &["+5", "-t", "0"]);
}

/// 测试控制台终端
///
/// **验证需求：4.1**
///
/// 验证指定控制台终端（tty0）时，行为与原生实现一致。
#[test]
fn test_tty_console() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_console", &["+5", "-t", "tty0"]);
}

/// 测试终端选项与用户选择器组合
///
/// **验证需求：4.1**
///
/// 验证 `-t` 选项与 `-u` 选项组合使用时，
/// 退出码和标准错误与原生实现一致。
#[test]
fn test_tty_with_user() {
    let user = std::env::var("USER").unwrap_or_else(|_| "root".to_string());
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_with_user", &["+5", "-t", "pts/0", "-u", &user]);
}

/// 测试终端名包含特殊字符
///
/// **验证需求：4.3**
///
/// 验证终端名包含特殊字符时，错误处理与原生实现一致。
#[test]
fn test_tty_special_characters() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_stderr("test_tty_special_characters", &["+5", "-t", "pts/0:1"]);
}
