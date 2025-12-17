//! free 命令兼容性测试支持
//!
//! 提供 free 命令专用的过滤规则和测试辅助函数

use crate::{CommandRunner, Comparator, CompareMode, FilterRule, TestLogger};

#[cfg(test)]
use crate::FilterRules;

/// free 命令特定的过滤规则
pub struct FreeFilterRules;

impl FreeFilterRules {
    /// 获取 free 命令的所有过滤规则
    ///
    /// 包含以下动态值的过滤规则：
    /// - 人类可读格式数值（如 1.5Gi、2.3M）
    /// - 纯数字（内存数值）
    /// - 多余空格规范化
    /// - 行首行尾空白
    ///
    /// 注意：规则顺序很重要，human_value_rule 必须在 number_rule 之前
    pub fn all() -> Vec<FilterRule> {
        vec![
            // 人类可读格式必须在数字规则之前，避免部分匹配
            Self::human_value_rule(),
            Self::number_rule(),
            Self::space_rule(),
            Self::trim_rule(),
        ]
    }

    /// 获取错误消息专用的过滤规则
    ///
    /// 用于错误处理测试，规范化程序路径差异
    /// 将 `/path/to/free:` 或 `free:` 统一替换为 `<PROG>:`
    pub fn error_rules() -> Vec<FilterRule> {
        vec![Self::program_path_rule()]
    }

    /// 程序路径规范化规则
    ///
    /// 将错误消息中的程序路径（如 `/usr/bin/free:` 或 `/path/to/free:`）
    /// 统一替换为 `<PROG>:`，以消除路径差异
    pub fn program_path_rule() -> FilterRule {
        // 匹配行首的路径或程序名，后跟冒号
        // 例如: "/usr/bin/free:" 或 "free:" 或 "/home/user/target/debug/free:"
        FilterRule::new("program_path", r"^[^\s:]+free:", "<PROG>:")
            .expect("无效的程序路径模式")
    }

    /// 数字过滤规则
    ///
    /// 匹配所有独立的数字序列
    pub fn number_rule() -> FilterRule {
        FilterRule::new("numbers", r"\b\d+\b", "<NUM>").expect("无效的数字模式")
    }

    /// 人类可读格式数值过滤规则
    ///
    /// 匹配带单位后缀的数值，如 1.5Gi、2.3M、100K
    pub fn human_value_rule() -> FilterRule {
        FilterRule::new("human_values", r"\d+\.?\d*[KMGTP]i?", "<HNUM>")
            .expect("无效的人类可读格式模式")
    }

    /// 空格规范化规则
    ///
    /// 将多个连续空格替换为单个空格
    pub fn space_rule() -> FilterRule {
        FilterRule::new("spaces", r" +", " ").expect("无效的空格模式")
    }

    /// 行首行尾空白过滤规则
    ///
    /// 移除每行开头和结尾的空白字符
    pub fn trim_rule() -> FilterRule {
        FilterRule::new("trim", r"(?m)^\s+|\s+$", "").expect("无效的 trim 模式")
    }
}

/// 创建 free 命令专用的对比器
pub fn create_free_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(FreeFilterRules::all())
        .build()
}

/// 获取 free 命令运行器
pub fn get_free_runner() -> CommandRunner {
    CommandRunner::new("free")
}

/// 检查是否有系统 free 命令可用
pub fn has_system_free() -> bool {
    get_free_runner().has_system_command()
}

/// 运行 free 兼容性测试
///
/// 自动处理系统命令检查、命令执行、对比、日志记录和断言
///
/// # 参数
///
/// * `test_name` - 测试名称（用于错误消息和日志）
/// * `args` - 命令行参数
/// * `modes` - 对比模式列表
///
/// # 日志
///
/// 测试日志保存在 `target/compat-logs/free_compat.log`
///
/// # 示例
///
/// ```ignore
/// run_free_compat_test(
///     "test_mebi_option",
///     &["-m"],
///     &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
/// );
/// ```
pub fn run_free_compat_test(test_name: &str, args: &[&str], modes: &[CompareMode]) {
    run_free_compat_test_with_log("free", test_name, args, modes);
}

/// 运行 free 兼容性测试（指定日志名称）
///
/// 自动处理系统命令检查、命令执行、对比、日志记录和断言
///
/// # 参数
///
/// * `log_name` - 日志文件名称（不含后缀，如 "free_default" 生成 "free_default_compat.log"）
/// * `test_name` - 测试名称（用于错误消息和日志）
/// * `args` - 命令行参数
/// * `modes` - 对比模式列表
///
/// # 日志
///
/// 测试日志保存在 `target/compat-logs/{log_name}_compat.log`
///
/// # 示例
///
/// ```ignore
/// run_free_compat_test_with_log(
///     "free_mebi",
///     "test_mebi_option",
///     &["-m"],
///     &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
/// );
/// ```
pub fn run_free_compat_test_with_log(
    log_name: &str,
    test_name: &str,
    args: &[&str],
    modes: &[CompareMode],
) {
    let runner = get_free_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 free 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 free 命令执行失败");

    let comparator = create_free_comparator();
    let result = comparator.compare(&our, &system, modes);

    // 记录测试日志
    match TestLogger::new(log_name) {
        Ok(mut logger) => {
            if let Err(e) = logger.log_comparison(test_name, args, &our, &system, &result) {
                eprintln!("警告: 无法记录测试日志: {}", e);
            }

            // 如果测试失败，记录详细的 diff
            if !result.is_success() {
                let _ = logger.log_diff(&our.stdout, &system.stdout);
            }
        }
        Err(e) => {
            eprintln!("警告: 无法创建日志记录器: {}", e);
        }
    }

    assert!(
        result.is_success(),
        "{}",
        result.error_message(test_name, args)
    );
}

/// 创建 free 命令错误测试专用的对比器
///
/// 包含程序路径规范化规则，用于消除路径差异
pub fn create_free_error_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(FreeFilterRules::error_rules())
        .build()
}

/// 运行 free 错误处理兼容性测试
///
/// 专门用于测试无效选项等错误处理场景。
/// 由于系统 free 和我们的实现使用不同的 argv[0]，
/// stderr 中的程序路径会不同，此函数会过滤掉 stderr 中的路径差异。
/// stdout 为空，使用严格对比。
///
/// # 参数
///
/// * `log_name` - 日志文件名称
/// * `test_name` - 测试名称
/// * `args` - 命令行参数
///
/// # 示例
///
/// ```ignore
/// run_free_error_compat_test(
///     "free_error",
///     "test_invalid_option",
///     &["--invalid"],
/// );
/// ```
pub fn run_free_error_compat_test(log_name: &str, test_name: &str, args: &[&str]) {
    let runner = get_free_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 free 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 free 命令执行失败");

    // 使用错误测试专用的对比器（用于 stderr 路径过滤）
    let comparator = create_free_error_comparator();

    // stdout 为空，使用严格对比；stderr 包含路径，使用过滤对比
    let modes = &[
        CompareMode::ExitCode,
        CompareMode::StdoutExact,
        CompareMode::StderrFiltered,
    ];

    let result = comparator.compare(&our, &system, modes);

    // 记录测试日志
    match TestLogger::new(log_name) {
        Ok(mut logger) => {
            if let Err(e) = logger.log_comparison(test_name, args, &our, &system, &result) {
                eprintln!("警告: 无法记录测试日志: {}", e);
            }

            if !result.is_success() {
                let _ = logger.log_diff(&our.stderr, &system.stderr);
            }
        }
        Err(e) => {
            eprintln!("警告: 无法创建日志记录器: {}", e);
        }
    }

    assert!(
        result.is_success(),
        "{}",
        result.error_message(test_name, args)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_free_filter_rules_not_empty() {
        let rules = FreeFilterRules::all();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 4);
    }

    #[test]
    fn test_free_filter_rules_order() {
        let rules = FreeFilterRules::all();
        let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        // human_values 必须在 numbers 之前
        let human_idx = names.iter().position(|&n| n == "human_values").unwrap();
        let num_idx = names.iter().position(|&n| n == "numbers").unwrap();
        assert!(human_idx < num_idx, "human_values 规则必须在 numbers 之前");
    }

    #[test]
    fn test_number_rule_filters_digits() {
        let rule = FreeFilterRules::number_rule();
        assert_eq!(rule.apply("Mem: 1234 5678"), "Mem: <NUM> <NUM>");
    }

    #[test]
    fn test_human_value_rule_filters_units() {
        let rule = FreeFilterRules::human_value_rule();
        assert_eq!(rule.apply("1.5Gi 2.3M 100K"), "<HNUM> <HNUM> <HNUM>");
    }

    #[test]
    fn test_space_rule_normalizes() {
        let rule = FreeFilterRules::space_rule();
        assert_eq!(rule.apply("a    b  c"), "a b c");
    }

    #[test]
    fn test_trim_rule_removes_whitespace() {
        let rule = FreeFilterRules::trim_rule();
        assert_eq!(rule.apply("  hello  "), "hello");
        assert_eq!(rule.apply("  line1\n  line2  "), "line1\nline2");
    }

    #[test]
    fn test_filter_idempotence() {
        // 属性测试：过滤应该是幂等的
        let rules = FreeFilterRules::all();
        let input = "Mem: 1234567 890123 456789";
        let once = FilterRules::apply_all(&rules, input);
        let twice = FilterRules::apply_all(&rules, &once);
        assert_eq!(once, twice, "过滤应该是幂等的");
    }

    #[test]
    fn test_filter_preserves_line_count() {
        // 属性测试：过滤后行数应该保持不变
        let rules = FreeFilterRules::all();
        let input = "              total        used        free      shared  buff/cache   available\nMem:       16384000     8192000     4096000      512000     4096000    12288000\nSwap:       8192000           0     8192000";
        let filtered = FilterRules::apply_all(&rules, input);
        assert_eq!(
            input.lines().count(),
            filtered.lines().count(),
            "过滤后行数应该保持不变"
        );
    }

    #[test]
    fn test_filter_replaces_all_numbers() {
        // 属性测试：过滤后不应包含原始数字
        let rules = FreeFilterRules::all();
        let input = "Mem: 1234567 890123";
        let filtered = FilterRules::apply_all(&rules, input);
        // 检查原始数字不再存在
        assert!(!filtered.contains("1234567"), "原始数字应该被替换");
        assert!(!filtered.contains("890123"), "原始数字应该被替换");
    }

    #[test]
    fn test_comparator_creation() {
        let comparator = create_free_comparator();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 4);
    }

    #[test]
    fn test_runner_creation() {
        let runner = get_free_runner();
        assert_eq!(runner.binary_name, "free");
    }

    #[test]
    fn test_has_system_free() {
        // 仅验证函数可调用，不验证具体返回值（取决于系统环境）
        let _ = has_system_free();
    }

    #[test]
    fn test_human_value_before_number() {
        // 测试人类可读格式在数字规则之前应用的重要性
        let rules = FreeFilterRules::all();
        let input = "1.5Gi";
        let filtered = FilterRules::apply_all(&rules, input);
        // 应该被替换为 <HNUM>，而不是 <NUM>.<NUM>Gi
        assert_eq!(filtered, "<HNUM>", "人类可读格式应该被正确处理");
    }

    #[test]
    fn test_combined_filter_output() {
        // 测试组合过滤效果
        let rules = FreeFilterRules::all();
        let input = "              total        used        free\nMem:       16384000     8192000     4096000";
        let filtered = FilterRules::apply_all(&rules, input);
        // 验证结构保持，数值被替换
        assert!(filtered.contains("total"));
        assert!(filtered.contains("used"));
        assert!(filtered.contains("free"));
        assert!(filtered.contains("Mem:"));
        assert!(filtered.contains("<NUM>"));
    }
}
