//! pgrep 命令兼容性测试支持
//!
//! 提供 pgrep 命令专用的过滤规则和测试辅助函数

use crate::{CommandRunner, Comparator, CompareMode, FilterRule, TestLogger};

#[cfg(test)]
use crate::FilterRules;

/// pgrep 命令特定的过滤规则
pub struct PgrepFilterRules;

impl PgrepFilterRules {
    /// 获取 pgrep 命令的所有过滤规则
    ///
    /// 包含以下动态值的过滤规则：
    /// - 多余空格规范化
    /// - 行首行尾空白
    pub fn all() -> Vec<FilterRule> {
        vec![Self::space_rule(), Self::trim_rule()]
    }

    /// 获取动态进程列表专用的过滤规则
    ///
    /// 用于处理进程列表动态变化的测试场景
    /// 包含 kworker 线程名称规范化规则
    pub fn dynamic_rules() -> Vec<FilterRule> {
        vec![
            Self::kworker_rule(),
            Self::space_rule(),
            Self::trim_rule(),
        ]
    }

    /// 获取错误消息专用的过滤规则
    ///
    /// 用于错误处理测试，规范化程序路径差异
    /// 将 `/path/to/pgrep:` 或 `pgrep:` 统一替换为 `<PROG>:`
    pub fn error_rules() -> Vec<FilterRule> {
        vec![Self::program_path_rule()]
    }

    /// 程序路径规范化规则
    ///
    /// 将错误消息中的程序路径（如 `/usr/bin/pgrep:` 或 `/path/to/pgrep:`）
    /// 统一替换为 `<PROG>:`，以消除路径差异
    pub fn program_path_rule() -> FilterRule {
        // 匹配行首的路径或程序名，后跟冒号
        // 例如: "/usr/bin/pgrep:" 或 "pgrep:" 或 "/home/user/target/debug/pgrep:"
        // 使用 * 而不是 + 来匹配零个或多个字符，这样也能匹配单独的 "pgrep:"
        FilterRule::new("program_path", r"^[^\s:]*pgrep:", "<PROG>:").expect("无效的程序路径模式")
    }

    /// kworker 线程名称规范化规则
    ///
    /// kworker 线程的名称格式是 `kworker/X:Y-任务名`，其中任务名是动态变化的
    /// 将任务名部分规范化为 `<TASK>`
    /// 例如: `kworker/0:2-events` -> `kworker/0:2-<TASK>`
    pub fn kworker_rule() -> FilterRule {
        // 匹配 kworker/X:Y- 后面的任务名（可能包含字母、数字、下划线、斜杠、冒号）
        FilterRule::new("kworker", r"(kworker/[0-9u]+:[0-9]+[H]?)-[^\s\]\n]+", "$1-<TASK>")
            .expect("无效的 kworker 模式")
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

/// 创建 pgrep 命令专用的对比器
pub fn create_pgrep_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(PgrepFilterRules::all())
        .build()
}

/// 创建 pgrep 命令动态进程列表专用的对比器
///
/// 包含 kworker 线程名称规范化规则，用于处理进程列表动态变化的测试场景
pub fn create_pgrep_dynamic_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(PgrepFilterRules::dynamic_rules())
        .build()
}

/// 创建 pgrep 命令错误测试专用的对比器
///
/// 包含程序路径规范化规则，用于消除路径差异
pub fn create_pgrep_error_comparator() -> Comparator {
    Comparator::builder()
        .add_rules(PgrepFilterRules::error_rules())
        .build()
}

/// 获取 pgrep 命令运行器
pub fn get_pgrep_runner() -> CommandRunner {
    CommandRunner::new("pgrep")
}

/// 检查是否有系统 pgrep 命令可用
pub fn has_system_pgrep() -> bool {
    get_pgrep_runner().has_system_command()
}

/// 运行 pgrep 兼容性测试（指定日志名称）
///
/// 自动处理系统命令检查、命令执行、对比、日志记录和断言
///
/// # 参数
///
/// * `log_name` - 日志文件名称（不含后缀，如 "pgrep_help" 生成 "pgrep_help_compat.log"）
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
/// run_pgrep_compat_test_with_log(
///     "pgrep_help",
///     "test_help_short",
///     &["-h"],
///     &[CompareMode::ExitCode, CompareMode::StdoutExact, CompareMode::StderrExact],
/// );
/// ```
pub fn run_pgrep_compat_test_with_log(
    log_name: &str,
    test_name: &str,
    args: &[&str],
    modes: &[CompareMode],
) {
    let runner = get_pgrep_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 pgrep 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 pgrep 命令执行失败");

    // 根据对比模式选择对比器
    // 如果使用过滤模式，使用动态对比器（包含 kworker 规范化规则）
    let uses_filtered = modes.iter().any(|m| {
        matches!(
            m,
            CompareMode::StdoutFiltered | CompareMode::StderrFiltered
        )
    });
    let comparator = if uses_filtered {
        create_pgrep_dynamic_comparator()
    } else {
        create_pgrep_comparator()
    };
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

/// 运行 pgrep 错误处理兼容性测试
///
/// 专门用于测试无效选项等错误处理场景。
/// 由于系统 pgrep 和我们的实现使用不同的 argv[0]，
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
/// run_pgrep_error_compat_test(
///     "pgrep_error",
///     "test_invalid_option",
///     &["--invalid"],
/// );
/// ```
pub fn run_pgrep_error_compat_test(log_name: &str, test_name: &str, args: &[&str]) {
    let runner = get_pgrep_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 pgrep 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 pgrep 命令执行失败");

    // 使用错误测试专用的对比器（用于 stderr 路径过滤）
    let comparator = create_pgrep_error_comparator();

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

/// 运行 pgrep 错误处理兼容性测试（仅对比退出码和标准输出）
///
/// 专门用于测试无效长选项等场景，其中 stderr 格式差异较大。
/// 只对比退出码和标准输出，忽略标准错误的差异。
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
/// run_pgrep_error_compat_test_stdout_only(
///     "pgrep_error",
///     "test_invalid_long_option",
///     &["--invalid-option"],
/// );
/// ```
pub fn run_pgrep_error_compat_test_stdout_only(log_name: &str, test_name: &str, args: &[&str]) {
    let runner = get_pgrep_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 pgrep 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 pgrep 命令执行失败");

    // 使用基本对比器
    let comparator = create_pgrep_comparator();

    // 只对比退出码和标准输出，忽略标准错误
    let modes = &[CompareMode::ExitCode, CompareMode::StdoutExact];

    let result = comparator.compare(&our, &system, modes);

    // 记录测试日志
    match TestLogger::new(log_name) {
        Ok(mut logger) => {
            if let Err(e) = logger.log_comparison(test_name, args, &our, &system, &result) {
                eprintln!("警告: 无法记录测试日志: {}", e);
            }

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

/// 运行 pgrep 错误处理兼容性测试（严格对比标准错误）
///
/// 专门用于测试错误消息完全一致的场景。
/// 使用过滤规则规范化程序路径后，严格对比标准错误。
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
/// run_pgrep_error_compat_test_strict(
///     "pgrep_error",
///     "test_invalid_regex",
///     &["[invalid"],
/// );
/// ```
pub fn run_pgrep_error_compat_test_strict(log_name: &str, test_name: &str, args: &[&str]) {
    let runner = get_pgrep_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试 {}: 系统没有 pgrep 命令", test_name);
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 pgrep 命令执行失败");

    // 使用错误测试专用的对比器（用于 stderr 路径过滤）
    let comparator = create_pgrep_error_comparator();

    // 严格对比退出码、标准输出和标准错误（过滤路径后）
    let modes = &[
        CompareMode::ExitCode,
        CompareMode::StdoutExact,
        CompareMode::StderrExact,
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
    fn test_pgrep_filter_rules_not_empty() {
        let rules = PgrepFilterRules::all();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 2);
    }

    #[test]
    fn test_pgrep_dynamic_rules_not_empty() {
        let rules = PgrepFilterRules::dynamic_rules();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 3);
    }

    #[test]
    fn test_pgrep_filter_rules_order() {
        let rules = PgrepFilterRules::all();
        let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        // 验证规则顺序：spaces, trim
        assert_eq!(names, vec!["spaces", "trim"]);
    }

    #[test]
    fn test_pgrep_dynamic_rules_order() {
        let rules = PgrepFilterRules::dynamic_rules();
        let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        // 验证规则顺序：kworker, spaces, trim
        assert_eq!(names, vec!["kworker", "spaces", "trim"]);
    }

    #[test]
    fn test_space_rule_normalizes() {
        let rule = PgrepFilterRules::space_rule();
        assert_eq!(rule.apply("a    b  c"), "a b c");
    }

    #[test]
    fn test_trim_rule_removes_whitespace() {
        let rule = PgrepFilterRules::trim_rule();
        assert_eq!(rule.apply("  hello  "), "hello");
        assert_eq!(rule.apply("  line1\n  line2  "), "line1\nline2");
    }

    #[test]
    fn test_program_path_rule() {
        let rule = PgrepFilterRules::program_path_rule();
        assert_eq!(
            rule.apply("/usr/bin/pgrep: invalid option"),
            "<PROG>: invalid option"
        );
        assert_eq!(
            rule.apply("/home/user/target/debug/pgrep: error"),
            "<PROG>: error"
        );
        // 也要匹配单独的 pgrep:（没有路径前缀）
        assert_eq!(
            rule.apply("pgrep: invalid option -- 'z'"),
            "<PROG>: invalid option -- 'z'"
        );
    }

    #[test]
    fn test_kworker_rule() {
        let rule = PgrepFilterRules::kworker_rule();
        // 测试各种 kworker 格式
        assert_eq!(
            rule.apply("45157 kworker/0:2-events"),
            "45157 kworker/0:2-<TASK>"
        );
        assert_eq!(
            rule.apply("45157 kworker/0:2-kdmflush/253:2"),
            "45157 kworker/0:2-<TASK>"
        );
        assert_eq!(
            rule.apply("443 kworker/u4:4-ext4-rsv-conversion"),
            "443 kworker/u4:4-<TASK>"
        );
        assert_eq!(
            rule.apply("443 kworker/u4:4-writeback"),
            "443 kworker/u4:4-<TASK>"
        );
        assert_eq!(
            rule.apply("23 kworker/1:0H-events_highpri"),
            "23 kworker/1:0H-<TASK>"
        );
        // 测试方括号格式
        assert_eq!(
            rule.apply("45157 [kworker/0:2-events]"),
            "45157 [kworker/0:2-<TASK>]"
        );
    }

    #[test]
    fn test_error_rules_not_empty() {
        let rules = PgrepFilterRules::error_rules();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 1);
    }

    #[test]
    fn test_filter_idempotence() {
        // 属性测试：过滤应该是幂等的
        let rules = PgrepFilterRules::all();
        let input = "1234\n5678\n9012";
        let once = FilterRules::apply_all(&rules, input);
        let twice = FilterRules::apply_all(&rules, &once);
        assert_eq!(once, twice, "过滤应该是幂等的");
    }

    #[test]
    fn test_filter_preserves_line_count() {
        // 属性测试：过滤后行数应该保持不变
        let rules = PgrepFilterRules::all();
        let input = "1234\n5678\n9012";
        let filtered = FilterRules::apply_all(&rules, input);
        assert_eq!(
            input.lines().count(),
            filtered.lines().count(),
            "过滤后行数应该保持不变"
        );
    }

    #[test]
    fn test_comparator_creation() {
        let comparator = create_pgrep_comparator();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 2);
    }

    #[test]
    fn test_dynamic_comparator_creation() {
        let comparator = create_pgrep_dynamic_comparator();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 3);
    }

    #[test]
    fn test_error_comparator_creation() {
        let comparator = create_pgrep_error_comparator();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 1);
    }

    #[test]
    fn test_runner_creation() {
        let runner = get_pgrep_runner();
        assert_eq!(runner.binary_name, "pgrep");
    }

    #[test]
    fn test_has_system_pgrep() {
        // 仅验证函数可调用，不验证具体返回值（取决于系统环境）
        let _ = has_system_pgrep();
    }

    #[test]
    fn test_combined_filter_output() {
        // 测试组合过滤效果
        let rules = PgrepFilterRules::all();
        let input = "  1234  \n  5678  ";
        let filtered = FilterRules::apply_all(&rules, input);
        // 验证空白被正确处理
        assert_eq!(filtered, "1234\n5678");
    }
}
