//! 测试公共模块
//!
//! 提供 w 兼容性测试所需的共享工具和辅助函数

// 重新导出 compat-test crate 的核心类型和函数
pub use compat_test::{CompareMode, Comparator, CommandRunner, FilterRule, FilterRules};

// ============================================================================
// W 命令特定的过滤规则和辅助函数
// ============================================================================

/// W 命令特定的过滤规则
pub struct WFilterRules;

impl WFilterRules {
    /// 获取 w 命令的所有过滤规则
    ///
    /// 包含以下动态值的过滤规则：
    /// - 当前时间 (HH:MM:SS)
    /// - 运行时间 (up X days, H:MM)
    /// - 负载平均值 (load average: X.XX, X.XX, X.XX)
    /// - 空闲时间 (IDLE 列)
    /// - CPU 时间 (JCPU, PCPU 列)
    /// - 用户数量 (X user/users)
    /// - 登录时间 (LOGIN@ 列)
    pub fn all() -> Vec<FilterRule> {
        vec![
            FilterRules::load_average_rule(),
            FilterRules::user_count_rule(),
            FilterRules::uptime_rule(),
            Self::header_time_rule(),
            // IDLE 规则必须在 login_time 之前，因为 "X:XX" 格式会被 login_time 误匹配
            Self::idle_time_rule(),
            Self::login_time_rule(),
            Self::cpu_time_rule(),
        ]
    }

    /// Header 时间规则（w 命令特定）
    pub fn header_time_rule() -> FilterRule {
        FilterRule::new("header_time", r"^\s*\d{1,2}:\d{2}:\d{2}", " <TIME>")
            .expect("Invalid header_time pattern")
    }

    /// 登录时间规则（w 命令特定）
    pub fn login_time_rule() -> FilterRule {
        FilterRule::new(
            "login_time",
            r"(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun)\d{2}|\d{1,2}:\d{2}|\d{1,2}[A-Za-z]{3}\d{2}",
            "<LOGIN>",
        )
        .expect("Invalid login_time pattern")
    }

    /// CPU 时间规则（w 命令特定）
    pub fn cpu_time_rule() -> FilterRule {
        FilterRule::new("cpu_time", r"\d+\.\d+s", "<CPU>s")
            .expect("Invalid cpu_time pattern")
    }

    /// 空闲时间规则（w 命令特定）
    pub fn idle_time_rule() -> FilterRule {
        FilterRule::new(
            "idle_time",
            r"\b\d+days?\b|\b\d+:\d{2}m?\b|\b\d+[smh]\b",
            "<IDLE>",
        )
        .expect("Invalid idle_time pattern")
    }
}

/// 为 Comparator 添加 w 特定的构造函数
pub trait WComparatorExt {
    /// 创建使用 w 命令过滤规则的对比器
    fn with_w_rules() -> Self;
}

impl WComparatorExt for Comparator {
    fn with_w_rules() -> Self {
        // 使用 builder 模式构建，更清晰
        Comparator::builder()
            .with_load_average()
            .with_user_count()
            .with_uptime()
            .add_rule(WFilterRules::header_time_rule())
            .add_rule(WFilterRules::login_time_rule())
            .add_rule(WFilterRules::cpu_time_rule())
            .add_rule(WFilterRules::idle_time_rule())
            .build()
    }
}

// ============================================================================
// W 命令执行器
// ============================================================================

/// 获取 w 命令运行器
fn get_runner() -> CommandRunner {
    CommandRunner::new("w")
}

/// 检查是否有系统 w 命令可用
pub fn has_system_w() -> bool {
    get_runner().has_system_command()
}

// ============================================================================
// 测试辅助函数
// ============================================================================

/// 运行兼容性测试的辅助函数
///
/// 自动处理系统命令检查、命令执行、对比和断言
///
/// # 参数
///
/// * `test_name` - 测试名称（用于错误消息）
/// * `args` - 命令行参数
/// * `modes` - 对比模式列表
pub fn run_compat_test(test_name: &str, args: &[&str], modes: &[CompareMode]) {
    let runner = get_runner();

    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试：系统没有 w 命令");
        return;
    }

    let our = runner.run_our(args);
    let system = runner.run_system(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let result = comparator.compare(&our, &system, modes);

    assert!(
        result.is_success(),
        "{}",
        result.error_message(test_name, args)
    );
}

// ============================================================================
// 测试宏
// ============================================================================

/// 兼容性测试宏
///
/// 自动检查系统命令是否可用，如果不可用则跳过测试
///
/// # 示例
///
/// ```ignore
/// compat_test!(test_basic, || {
///     run_compat_test("test_basic", &[], &[CompareMode::Stdout]);
/// });
/// ```
#[macro_export]
macro_rules! compat_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            if !$crate::common::has_system_w() {
                eprintln!("跳过兼容性测试：系统没有 w 命令");
                return;
            }
            $test_fn();
        }
    };
}

/// 基础测试宏
///
/// 不检查系统命令，直接运行测试
///
/// # 示例
///
/// ```ignore
/// basic_test!(test_parse, || {
///     let output = "some output";
///     assert!(output.contains("some"));
/// });
/// ```
#[macro_export]
macro_rules! basic_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            $test_fn();
        }
    };
}

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_w_filter_rules_not_empty() {
        let rules = WFilterRules::all();
        assert!(!rules.is_empty());
        assert_eq!(rules.len(), 7); // 应该有 7 个规则
    }

    #[test]
    fn test_w_filter_rules_contains_expected() {
        let rules = WFilterRules::all();
        let rule_names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        assert!(rule_names.contains(&"load_average"));
        assert!(rule_names.contains(&"uptime"));
        assert!(rule_names.contains(&"cpu_time"));
        assert!(rule_names.contains(&"header_time"));
        assert!(rule_names.contains(&"login_time"));
        assert!(rule_names.contains(&"idle_time"));
    }

    #[test]
    fn test_comparator_with_w_rules() {
        let comparator = Comparator::with_w_rules();
        assert!(!comparator.filter_rules.is_empty());
        assert_eq!(comparator.filter_rules.len(), 7);
    }

    #[test]
    fn test_has_system_w() {
        // 这个测试只是确保函数可以调用，不检查结果
        let _ = has_system_w();
    }
}
