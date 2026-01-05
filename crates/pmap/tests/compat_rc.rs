//! pmap RC 文件相关选项兼容性测试
//!
//! 测试 -c/--read-rc、-C/--read-rc-from、-n/--create-rc、-N/--create-rc-to 选项。
//!
//! 注意：-c/--read-rc 选项的完整功能需要实现 RC 文件的自定义输出格式，
//! 这是一个复杂的功能，目前暂时跳过这些测试。

use compat_test::Comparator;
use std::process;

/// 测试 -c 选项（读取默认 RC 文件）
///
/// 注意：原生 pmap 的 -c 选项会根据 RC 文件中启用的字段生成自定义输出格式。
/// 这是一个复杂的功能，目前暂时跳过此测试。
#[test]
#[ignore = "RC 文件自定义输出格式功能尚未完全实现"]
fn test_read_rc_short() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_all("test_read_rc_short", &["-c", &pid]);
}

/// 测试 --read-rc 选项（读取默认 RC 文件）
///
/// 注意：原生 pmap 的 --read-rc 选项会根据 RC 文件中启用的字段生成自定义输出格式。
/// 这是一个复杂的功能，目前暂时跳过此测试。
#[test]
#[ignore = "RC 文件自定义输出格式功能尚未完全实现"]
fn test_read_rc_long() {
    let pid = process::id().to_string();
    let mut comparator = Comparator::new("pmap");
    comparator.compare_all("test_read_rc_long", &["--read-rc", &pid]);
}

/// 测试 -n 选项（创建默认 RC 文件）
///
/// 此测试验证 -n 选项在文件已存在时的行为：
/// - 输出错误信息到 stderr
/// - 返回退出码 1
#[test]
fn test_create_rc_short() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_all("test_create_rc_short", &["-n"]);
}

/// 测试 --create-rc 选项（创建默认 RC 文件）
///
/// 此测试验证 --create-rc 选项在文件已存在时的行为：
/// - 输出错误信息到 stderr
/// - 返回退出码 1
#[test]
fn test_create_rc_long() {
    let mut comparator = Comparator::new("pmap");
    comparator.compare_all("test_create_rc_long", &["--create-rc"]);
}
