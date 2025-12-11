//! 测试公共模块
//!
//! 提供 w 兼容性测试所需的共享工具和辅助函数

// 重新导出 compat-test crate 的核心类型和函数
pub use compat_test::{
    CompareMode, CompareResult, Comparator, ComparatorBuilder, CommandResult, CommandRunner,
    FilterRule, FilterRules, SingleCompareResult,
};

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
    pub fn rules() -> Vec<FilterRule> {
        vec![
            FilterRules::load_average_rule(),
            FilterRules::user_count_rule(),
            FilterRules::uptime_rule(),
            Self::header_time_rule(),
            Self::login_time_rule(),
            Self::cpu_time_rule(),
            Self::idle_time_rule(),
        ]
    }

    /// Header time rule (specific to w command)
    pub fn header_time_rule() -> FilterRule {
        FilterRule::new("header_time", r"^\s*\d{1,2}:\d{2}:\d{2}", " <TIME>")
            .expect("Invalid header_time pattern")
    }

    /// Login time rule (specific to w command)
    pub fn login_time_rule() -> FilterRule {
        FilterRule::new(
            "login_time",
            r"(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun)\d{2}|\d{1,2}:\d{2}|\d{1,2}[A-Za-z]{3}\d{2}",
            "<LOGIN>",
        )
        .expect("Invalid login_time pattern")
    }

    /// CPU time rule (specific to w command)
    pub fn cpu_time_rule() -> FilterRule {
        FilterRule::new("cpu_time", r"\d+\.\d+s", "<CPU>s")
            .expect("Invalid cpu_time pattern")
    }

    /// Idle time rule (specific to w command)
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

// 在 prelude 模块中重新导出，方便测试文件使用
pub mod prelude {
    pub use super::WComparatorExt;
}

// ============================================================================
// W 命令执行器（使用框架的 CommandRunner）
// ============================================================================

/// 获取 w 命令运行器
fn get_w_runner() -> CommandRunner {
    CommandRunner::new("w")
}

/// 运行 w 命令
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果
#[allow(dead_code)]
pub fn run_w_command(args: &[&str]) -> CommandResult {
    get_w_runner().run_our(args)
}

/// 运行系统原生 w 命令（用于兼容性测试）
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果，如果系统没有 w 命令则返回 None
#[allow(dead_code)]
pub fn run_system_w_command(args: &[&str]) -> Option<CommandResult> {
    get_w_runner().run_system(args)
}

/// 检查是否有系统 w 命令可用
///
/// # 返回值
///
/// 如果系统有 w 命令返回 true，否则返回 false
#[allow(dead_code)]
pub fn has_system_w() -> bool {
    get_w_runner().has_system_command()
}

/// 提取输出中的列标题
#[allow(dead_code)]
pub fn extract_column_headers(output: &str) -> Option<Vec<String>> {
    let lines: Vec<&str> = output.lines().collect();
    if lines.len() < 2 {
        return None;
    }

    // 列标题通常在第二行（第一行是系统信息标题）
    let header_line = lines[1];
    let headers: Vec<String> = header_line
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    if headers.is_empty() {
        None
    } else {
        Some(headers)
    }
}

/// 提取输出中的用户会话数
///
/// 注意：当 has_header=false 时，输出不包含任何标题行（包括列标题行），
/// 直接输出会话数据。这与系统 w -h 的行为一致。
#[allow(dead_code)]
pub fn count_sessions(output: &str, has_header: bool) -> usize {
    let lines: Vec<&str> = output.lines().collect();
    // 当 has_header=true 时，跳过系统信息行和列标题行（共 2 行）
    // 当 has_header=false 时，不跳过任何行（直接是会话数据）
    let skip_count = if has_header { 2 } else { 0 };

    if lines.len() > skip_count {
        lines.len() - skip_count
    } else {
        0
    }
}

/// 兼容性测试宏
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
#[macro_export]
macro_rules! basic_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            $test_fn();
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_column_headers() {
        let output = " 10:00:00 up 1 day, 2:30, 1 user, load average: 0.00, 0.00, 0.00\n\
                      USER     TTY      FROM             LOGIN@   IDLE   JCPU   PCPU WHAT\n\
                      testuser pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash";
        let headers = extract_column_headers(output);
        assert!(headers.is_some());
        let headers = headers.unwrap();
        assert!(headers.contains(&"USER".to_string()));
        assert!(headers.contains(&"TTY".to_string()));
        assert!(headers.contains(&"WHAT".to_string()));
    }

    #[test]
    fn test_count_sessions() {
        let output = " 10:00:00 up 1 day, 2:30, 2 users, load average: 0.00, 0.00, 0.00\n\
                      USER     TTY      FROM             LOGIN@   IDLE   JCPU   PCPU WHAT\n\
                      user1    pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash\n\
                      user2    pts/1    192.168.1.2      09:30    0:30   0.20s  0.10s vim";
        assert_eq!(count_sessions(output, true), 2);
    }

    #[test]
    fn test_count_sessions_no_header() {
        // 当 has_header=false 时，输出不包含任何标题行（包括列标题行），
        // 直接输出会话数据。这与系统 w -h 的行为一致。
        let output = "user1    pts/0    192.168.1.1      09:00    1:00   0.10s  0.05s bash";
        assert_eq!(count_sessions(output, false), 1);
    }

    #[test]
    fn test_w_filter_rules_not_empty() {
        let rules = WFilterRules::rules();
        assert!(!rules.is_empty());
    }

    #[test]
    fn test_w_filter_rules_contains_expected() {
        let rules = WFilterRules::rules();
        let rule_names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        assert!(rule_names.contains(&"load_average"));
        assert!(rule_names.contains(&"uptime"));
        assert!(rule_names.contains(&"cpu_time"));
    }

    #[test]
    fn test_comparator_with_w_rules() {
        let comparator = Comparator::with_w_rules();
        assert!(!comparator.filter_rules.is_empty());
    }
}
