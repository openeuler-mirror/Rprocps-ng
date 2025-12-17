//! kill 命令兼容性测试支持
//!
//! 提供 kill 命令专用的过滤规则和测试辅助函数

use crate::{CommandRunner, Comparator, CompareMode, FilterRule, TestLogger};

#[cfg(test)]
use crate::FilterRules;

/// kill 命令特定的过滤规则
pub struct KillFilterRules;

impl KillFilterRules {
    /// 获取 kill 命令的所有过滤规则
    ///
    /// 包含以下动态值的过滤规则：
    /// - PID 数值
    /// - 多余空格规范化
    /// - 行首行尾空白
    pub fn all() -> Vec<FilterRule> {
        vec![Self::pid_rule(), Self::space_rule(), Self::trim_rule()]
    }

    /// 获取错误消息专用的过滤规则
    ///
    /// 用于错误处理测试，规范化程序路径差异
    /// 将 `/path/to/kill:` 或 `kill:` 统一替换为 `<PROG>:`
    pub fn error_rules() -> Vec<FilterRule> {
        vec![Self::program_path_rule()]
    }

    /// 程序路径规范化规则
    ///
    /// 将错误消息中的程序路径（如 `/usr/bin/kill:` 或 `/path/to/kill:`）
    /// 统一替换为 `<PROG>:`，以消除路径差异
    pub fn program_path_rule() -> FilterRule {
        // 匹配行首的路径或程序名，后跟冒号
        // 例如: "/usr/bin/kill:" 或 "kill:" 或 "/home/user/target/debug/kill:"
        FilterRule::new("program_path", r"^[^\s:]+kill:", "<PROG>:").expect("无效的程序路径模式")
    }

    /// PID 过滤规则
    ///
    /// 将 PID 数值替换为 `<PID>`
    pub fn pid_rule() -> FilterRule {
        FilterRule::new("pid", r"\b\d+\b", "<PID>").expect("无效的 PID 模式")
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

/// 创建 kill 命令专用的对比器
pub fn create_kill_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(KillFilterRules::all())
        .build()
}

/// 创建 kill 命令错误测试专用的对比器
///
/// 包含程序路径规范化规则，用于消除路径差异
pub fn create_kill_error_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(KillFilterRules::error_rules())
        .build()
}

/// 获取 kill 命令运行器
pub fn get_kill_runner() -> CommandRunner {
    CommandRunner::new("kill")
}

/// 检查是否有系统 kill 命令可用
pub fn has_system_kill() -> bool {
    get_kill_runner().has_system_command()
}

/// 运行 kill 兼容性测试（指定日志名称）
///
/// 自动处理系统命令检查、命令执行、对比、日志记录和断言
///
/// # 参数
///
/// * `log_name` - 日志文件名称（不含后缀，如 "kill_list" 生成 "kill_list_compat.log"）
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
/// run_kill_compat_test_with_log(
///     "kill_list",
///     "test_list_short",
///     &["-l"],
///     &[CompareMode::ExitCode, CompareMode::StdoutExact, CompareMode::StderrExact],
/// );
/// ```
pub fn run_kill_compat_test_with_log(
    log_name: &str,
    test_name: &str,
    args: &[&str],
    modes: &[CompareMode],
) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 kill 命令执行失败");

    let comparator = create_kill_comparator();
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

/// 运行 kill 错误处理兼容性测试
///
/// 专门用于测试无效选项等错误处理场景。
/// 由于系统 kill 和我们的实现使用不同的 argv[0]，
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
/// run_kill_error_compat_test(
///     "kill_error",
///     "test_invalid_option",
///     &["--invalid"],
/// );
/// ```
pub fn run_kill_error_compat_test(log_name: &str, test_name: &str, args: &[&str]) {
    let runner = get_kill_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 kill 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 kill 命令执行失败");

    // 使用错误测试专用的对比器（用于 stderr 路径过滤）
    let comparator = create_kill_error_comparator();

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
    fn test_kill_filter_rules_not_empty() {
        let rules = KillFilterRules::all();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 3);
    }

    #[test]
    fn test_kill_filter_rules_order() {
        let rules = KillFilterRules::all();
        let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        // 验证规则顺序：pid, spaces, trim
        assert_eq!(names, vec!["pid", "spaces", "trim"]);
    }

    #[test]
    fn test_pid_rule_filters_digits() {
        let rule = KillFilterRules::pid_rule();
        assert_eq!(rule.apply("PID: 1234"), "PID: <PID>");
        assert_eq!(rule.apply("kill 5678 9012"), "kill <PID> <PID>");
    }

    #[test]
    fn test_space_rule_normalizes() {
        let rule = KillFilterRules::space_rule();
        assert_eq!(rule.apply("a    b  c"), "a b c");
    }

    #[test]
    fn test_trim_rule_removes_whitespace() {
        let rule = KillFilterRules::trim_rule();
        assert_eq!(rule.apply("  hello  "), "hello");
        assert_eq!(rule.apply("  line1\n  line2  "), "line1\nline2");
    }

    #[test]
    fn test_program_path_rule() {
        let rule = KillFilterRules::program_path_rule();
        assert_eq!(
            rule.apply("/usr/bin/kill: invalid option"),
            "<PROG>: invalid option"
        );
        assert_eq!(
            rule.apply("/home/user/target/debug/kill: error"),
            "<PROG>: error"
        );
    }

    #[test]
    fn test_error_rules_not_empty() {
        let rules = KillFilterRules::error_rules();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 1);
    }

    #[test]
    fn test_filter_idempotence() {
        // 属性测试：过滤应该是幂等的
        let rules = KillFilterRules::all();
        let input = "kill 1234 5678";
        let once = FilterRules::apply_all(&rules, input);
        let twice = FilterRules::apply_all(&rules, &once);
        assert_eq!(once, twice, "过滤应该是幂等的");
    }

    #[test]
    fn test_filter_preserves_line_count() {
        // 属性测试：过滤后行数应该保持不变
        let rules = KillFilterRules::all();
        let input = "HUP INT QUIT ILL TRAP ABRT BUS FPE\nKILL USR1 SEGV USR2 PIPE ALRM TERM STKFLT";
        let filtered = FilterRules::apply_all(&rules, input);
        assert_eq!(
            input.lines().count(),
            filtered.lines().count(),
            "过滤后行数应该保持不变"
        );
    }

    #[test]
    fn test_filter_replaces_all_pids() {
        // 属性测试：过滤后不应包含原始 PID
        let rules = KillFilterRules::all();
        let input = "sending signal to 1234 and 5678";
        let filtered = FilterRules::apply_all(&rules, input);
        // 检查原始 PID 不再存在
        assert!(!filtered.contains("1234"), "原始 PID 应该被替换");
        assert!(!filtered.contains("5678"), "原始 PID 应该被替换");
    }

    #[test]
    fn test_comparator_creation() {
        let comparator = create_kill_comparator();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 3);
    }

    #[test]
    fn test_error_comparator_creation() {
        let comparator = create_kill_error_comparator();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 1);
    }

    #[test]
    fn test_runner_creation() {
        let runner = get_kill_runner();
        assert_eq!(runner.binary_name, "kill");
    }

    #[test]
    fn test_has_system_kill() {
        // 仅验证函数可调用，不验证具体返回值（取决于系统环境）
        let _ = has_system_kill();
    }

    #[test]
    fn test_combined_filter_output() {
        // 测试组合过滤效果
        let rules = KillFilterRules::all();
        let input = "  sending signal to PID 12345  ";
        let filtered = FilterRules::apply_all(&rules, input);
        // 验证结构保持，PID 被替换，空白被处理
        assert!(filtered.contains("sending"));
        assert!(filtered.contains("signal"));
        assert!(filtered.contains("<PID>"));
        assert!(!filtered.starts_with(' '));
        assert!(!filtered.ends_with(' '));
    }
}
