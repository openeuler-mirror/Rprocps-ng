//! snice 帮助选项兼容性测试
//!
//! 本测试文件验证 snice 工具的帮助选项与原生 procps-ng 实现的兼容性。
//!
//! ## 测试内容
//!
//! - `-h` 短格式帮助选项
//! - `--help` 长格式帮助选项
//! - 帮助选项与其他选项的组合
//!
//! ## 接口选择
//!
//! 使用 `compare_all` 接口，因为帮助信息是静态内容，不包含动态数据。
//! 该接口对比退出码、标准输出和标准错误的完全一致性。
//!
//! ## 验证需求
//!
//! - 需求 1.1: `-h` 选项测试
//! - 需求 1.2: `--help` 选项测试
//! - 需求 1.3: 帮助选项与其他选项组合测试

use compat_test::Comparator;

/// 测试 `-h` 短格式帮助选项
///
/// **验证需求：1.1**
///
/// 验证 `-h` 选项产生的退出码、标准输出和标准错误与原生实现完全一致。
#[test]
fn test_help_short() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_help_short", &["-h"]);
}

/// 测试 `--help` 长格式帮助选项
///
/// **验证需求：1.2**
///
/// 验证 `--help` 选项产生的退出码、标准输出和标准错误与原生实现完全一致。
#[test]
fn test_help_long() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_help_long", &["--help"]);
}

/// 测试帮助选项与用户选择器组合
///
/// **验证需求：1.3**
///
/// 验证当 `-h` 与其他选项（如 `-u`）组合使用时，帮助信息优先显示，
/// 行为与原生实现一致。
#[test]
fn test_help_with_user_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_help_with_user_option", &["-h", "-u", "root"]);
}

/// 测试帮助选项与 nice 值选项组合
///
/// **验证需求：1.3**
///
/// 验证当 `--help` 与 nice 值选项（如 `-n`）组合使用时，
/// 帮助信息优先显示，行为与原生实现一致。
#[test]
fn test_help_with_adjustment_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_help_with_adjustment_option", &["--help", "-n", "10"]);
}

/// 测试帮助选项与 PID 选择器组合
///
/// **验证需求：1.3**
///
/// 验证当 `-h` 与 PID 选项（如 `-p`）组合使用时，
/// 帮助信息优先显示，行为与原生实现一致。
#[test]
fn test_help_with_pid_option() {
    let mut comparator = Comparator::new("snice");
    comparator.compare_all("test_help_with_pid_option", &["-h", "-p", "1"]);
}
