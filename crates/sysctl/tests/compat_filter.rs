//! sysctl 过滤选项兼容性测试
//!
//! 测试 sysctl 的 -r/--pattern 选项与系统 sysctl 的兼容性。
//! 包括简单字符串匹配、通配符匹配、多级通配符匹配、复杂模式匹配等测试。

use compat_test::Comparator;

// ==================== 简单字符串匹配测试 ====================

/// 测试简单字符串匹配单个参数
///
/// 验证使用 -r 选项进行简单字符串匹配时的行为。
#[test]
fn test_simple_string_match() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_simple_string_match", &["-r", "kernel.ostype"]);
}

/// 测试简单字符串匹配多个参数
///
/// 验证使用 -r 选项匹配多个完整参数名时的行为。
#[test]
fn test_simple_string_match_multiple() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_simple_string_match_multiple",
        &["-r", "kernel.ostype|kernel.osrelease"],
    );
}

/// 测试简单前缀匹配
///
/// 验证使用 -r 选项进行前缀匹配时的行为。
#[test]
fn test_simple_prefix_match() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_simple_prefix_match", &["-r", "kernel.os"]);
}

// ==================== 通配符匹配测试 ====================

/// 测试单级通配符匹配（kernel.*）
///
/// 验证使用 -r 选项匹配 kernel 命名空间下所有参数的行为。
#[test]
fn test_wildcard_kernel_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_wildcard_kernel_all", &["-r", "kernel.*"]);
}

/// 测试单级通配符匹配（vm.*）
///
/// 验证使用 -r 选项匹配 vm 命名空间下所有参数的行为。
#[test]
fn test_wildcard_vm_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_wildcard_vm_all", &["-r", "vm.*"]);
}

/// 测试单级通配符匹配（fs.*）
///
/// 验证使用 -r 选项匹配 fs 命名空间下所有参数的行为。
#[test]
fn test_wildcard_fs_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_wildcard_fs_all", &["-r", "fs.*"]);
}

/// 测试通配符匹配特定前缀
///
/// 验证使用 -r 选项匹配特定前缀的参数（如 kernel.os*）。
#[test]
fn test_wildcard_prefix() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_wildcard_prefix", &["-r", "kernel.os.*"]);
}

// ==================== 多级通配符匹配测试 ====================

/// 测试多级通配符匹配（net.ipv4.*）
///
/// 验证使用 -r 选项匹配 net.ipv4 命名空间下所有参数的行为。
#[test]
fn test_multilevel_wildcard_ipv4() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_multilevel_wildcard_ipv4", &["-r", "net.ipv4.*"]);
}

/// 测试多级通配符匹配（net.ipv6.*）
///
/// 验证使用 -r 选项匹配 net.ipv6 命名空间下所有参数的行为。
#[test]
fn test_multilevel_wildcard_ipv6() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_multilevel_wildcard_ipv6", &["-r", "net.ipv6.*"]);
}

/// 测试多级通配符匹配（net.ipv4.tcp_*）
///
/// 验证使用 -r 选项匹配 net.ipv4 下所有 tcp 相关参数的行为。
#[test]
fn test_multilevel_wildcard_tcp() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_multilevel_wildcard_tcp", &["-r", "net.ipv4.tcp_.*"]);
}

/// 测试多级通配符匹配（net.ipv4.conf.*）
///
/// 验证使用 -r 选项匹配 net.ipv4.conf 命名空间下所有参数的行为。
#[test]
fn test_multilevel_wildcard_conf() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_multilevel_wildcard_conf", &["-r", "net.ipv4.conf.*"]);
}

/// 测试三级通配符匹配（net.ipv4.conf.all.*）
///
/// 验证使用 -r 选项匹配三级命名空间下所有参数的行为。
#[test]
fn test_three_level_wildcard() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_three_level_wildcard", &["-r", "net.ipv4.conf.all.*"]);
}

// ==================== 复杂模式匹配测试 ====================

/// 测试正则表达式匹配（包含数字）
///
/// 验证使用 -r 选项进行包含数字的正则表达式匹配。
#[test]
fn test_regex_with_numbers() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_regex_with_numbers", &["-r", "net.ipv[46].*"]);
}

/// 测试正则表达式匹配（字符类）
///
/// 验证使用 -r 选项进行字符类正则表达式匹配。
#[test]
fn test_regex_character_class() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_regex_character_class", &["-r", "kernel.[a-z]*"]);
}

/// 测试正则表达式匹配（可选字符）
///
/// 验证使用 -r 选项进行包含可选字符的正则表达式匹配。
#[test]
fn test_regex_optional() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_regex_optional", &["-r", "kernel.os(type|release)"]);
}

/// 测试正则表达式匹配（行首锚点）
///
/// 验证使用 -r 选项进行以特定字符串开头的正则表达式匹配。
#[test]
fn test_regex_start_anchor() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_regex_start_anchor", &["-r", "^kernel"]);
}

/// 测试正则表达式匹配（行尾锚点）
///
/// 验证使用 -r 选项进行以特定字符串结尾的正则表达式匹配。
#[test]
fn test_regex_end_anchor() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_regex_end_anchor", &["-r", "ostype$"]);
}

/// 测试复杂正则表达式匹配
///
/// 验证使用 -r 选项进行复杂正则表达式匹配（组合多种模式）。
#[test]
fn test_complex_regex() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_complex_regex", &["-r", "^(kernel|vm)\\."]);
}

// ==================== 不匹配和边界情况测试 ====================

/// 测试不匹配任何参数的模式
///
/// 验证使用 -r 选项匹配不存在的参数时的行为。
#[test]
fn test_no_match_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_no_match_pattern", &["-r", "nonexistent.namespace.*"]);
}

/// 测试空模式
///
/// 验证使用 -r 选项提供空模式时的错误处理。
#[test]
fn test_empty_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_empty_pattern", &["-r", ""]);
}

/// 测试无效的正则表达式
///
/// 验证使用 -r 选项提供无效正则表达式时的错误处理。
#[test]
fn test_invalid_regex() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_invalid_regex", &["-r", "["]);
}

/// 测试匹配所有参数的模式
///
/// 验证使用 -r 选项匹配所有参数时的行为（类似 -a）。
/// 由于输出包含大量动态变化的值，我们只验证退出码。
#[test]
fn test_match_all_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_exit_code("test_match_all_pattern", &["-r", ".*"]);
}

/// 测试匹配单个字符的模式
///
/// 验证使用 -r 选项匹配单个字符时的行为。
#[test]
fn test_single_char_pattern() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_single_char_pattern", &["-r", "^k"]);
}

// ==================== 过滤选项组合测试 ====================

/// 测试 -r 与 -n 组合
///
/// 验证使用 -r 和 -n 选项组合时，仅显示匹配参数的值。
#[test]
fn test_pattern_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_values", &["-r", "kernel.os.*", "-n"]);
}

/// 测试 -r 与 -N 组合
///
/// 验证使用 -r 和 -N 选项组合时，仅显示匹配参数的名称。
#[test]
fn test_pattern_with_names() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_names", &["-r", "kernel.os.*", "-N"]);
}

/// 测试 -r 与 -e 组合
///
/// 验证使用 -r 和 -e 选项组合时，忽略匹配过程中的错误。
#[test]
fn test_pattern_with_ignore() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_with_ignore",
        &["-r", "kernel.nonexistent.*", "-e"],
    );
}

/// 测试 -r 与 -q 组合
///
/// 验证使用 -r 和 -q 选项组合时的静默输出。
#[test]
fn test_pattern_with_quiet() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_quiet", &["-r", "kernel.os.*", "-q"]);
}

/// 测试 -r 与 -a 组合
///
/// 验证使用 -r 和 -a 选项组合时的行为（-r 应该覆盖 -a）。
#[test]
fn test_pattern_with_all() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_all", &["-a", "-r", "kernel.os.*"]);
}

// ==================== 使用 --pattern 长选项测试 ====================

/// 测试 --pattern 长选项
///
/// 验证使用 --pattern 长选项进行模式匹配的行为。
#[test]
fn test_pattern_long_option() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_long_option", &["--pattern", "kernel.*"]);
}

/// 测试 --pattern 长选项与其他选项组合
///
/// 验证使用 --pattern 长选项与其他选项组合时的行为。
#[test]
fn test_pattern_long_with_values() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_long_with_values",
        &["--pattern", "kernel.os.*", "-n"],
    );
}

// ==================== 特殊字符和转义测试 ====================

/// 测试包含点号的模式（需要转义）
///
/// 验证使用 -r 选项匹配包含点号的模式时的行为。
#[test]
fn test_pattern_with_dots() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_dots", &["-r", "kernel\\.ostype"]);
}

/// 测试包含下划线的模式
///
/// 验证使用 -r 选项匹配包含下划线的参数时的行为。
#[test]
fn test_pattern_with_underscore() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_underscore", &["-r", "kernel.*_max"]);
}

/// 测试包含连字符的模式
///
/// 验证使用 -r 选项匹配包含连字符的参数时的行为。
#[test]
fn test_pattern_with_hyphen() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_with_hyphen", &["-r", "kernel.*-max"]);
}

/// 测试大小写敏感匹配
///
/// 验证使用 -r 选项进行大小写敏感匹配的行为。
#[test]
fn test_pattern_case_sensitive() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header("test_pattern_case_sensitive", &["-r", "KERNEL.*"]);
}

// ==================== 多个模式参数测试 ====================

/// 测试多个 -r 选项
///
/// 验证使用多个 -r 选项时的行为（应该使用最后一个）。
#[test]
fn test_multiple_pattern_options() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_multiple_pattern_options",
        &["-r", "kernel.*", "-r", "vm.*"],
    );
}

/// 测试 -r 选项后跟额外参数
///
/// 验证使用 -r 选项后跟额外参数时的行为。
#[test]
fn test_pattern_with_extra_args() {
    let mut comparator = Comparator::new("sysctl");
    comparator.compare_header(
        "test_pattern_with_extra_args",
        &["-r", "kernel.*", "vm.swappiness"],
    );
}
