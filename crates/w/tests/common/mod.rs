//! 测试公共模块
//!
//! 提供 w 兼容性测试所需的共享工具和辅助函数

// 重新导出 compat-test crate 的核心类型和函数
pub use compat_test::{
    CompareMode, CompareResult, Comparator, CommandResult, FilterRule, FilterRules,
    SingleCompareResult,
};

use std::process::Command;

// ============================================================================
// W 命令特定的过滤规则和辅助函数
// ============================================================================

/// W 命令的过滤规则
pub struct WFilterRules;

impl WFilterRules {
    /// w 命令的过滤规则
    ///
    /// 包含以下动态值的过滤规则：
    /// - 当前时间 (HH:MM:SS)
    /// - 运行时间 (up X days, H:MM)
    /// - 负载平均值 (load average: X.XX, X.XX, X.XX)
    /// - 空闲时间 (IDLE 列)
    /// - CPU 时间 (JCPU, PCPU 列)
    /// - 用户数量 (X user/users)
    pub fn rules() -> Vec<FilterRule> {
        vec![
            FilterRule::new(
                "load_average",
                r"load average:\s*[\d.]+,\s*[\d.]+,\s*[\d.]+",
                "load average: <LOAD>, <LOAD>, <LOAD>",
            )
            .expect("Invalid load_average pattern"),
            FilterRule::new("user_count", r"\d+\s+users?", "<N> users")
                .expect("Invalid user_count pattern"),
            FilterRule::new(
                "uptime",
                r"up\s+(?:\d+\s+days?,\s*)?\d+:\d+|up\s+\d+\s+min",
                "up <UPTIME>",
            )
            .expect("Invalid uptime pattern"),
            FilterRule::new("header_time", r"^\s*\d{1,2}:\d{2}:\d{2}", " <TIME>")
                .expect("Invalid header_time pattern"),
            FilterRule::new(
                "login_time",
                r"(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun)\d{2}|\d{1,2}:\d{2}|\d{1,2}[A-Za-z]{3}\d{2}",
                "<LOGIN>",
            )
            .expect("Invalid login_time pattern"),
            FilterRule::new("cpu_time", r"\d+\.\d+s", "<CPU>s")
                .expect("Invalid cpu_time pattern"),
            FilterRule::new(
                "idle_time",
                r"\b\d+days?\b|\b\d+:\d{2}m?\b|\b\d+[smh]\b",
                "<IDLE>",
            )
            .expect("Invalid idle_time pattern"),
        ]
    }
}

/// 为 Comparator 添加 w 特定的构造函数
pub trait WComparatorExt {
    fn with_w_rules() -> Self;
}

impl WComparatorExt for Comparator {
    fn with_w_rules() -> Self {
        Self::new(WFilterRules::rules())
    }
}

// 在 prelude 模块中重新导出，方便测试文件使用
pub mod prelude {
    pub use super::WComparatorExt;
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
    let w_bin = std::env::var("CARGO_BIN_EXE_w").unwrap_or_else(|_| {
        let mut path = std::env::current_exe().expect("Failed to get current executable path");
        path.pop();
        if path.ends_with("deps") {
            path.pop();
        }
        path.push("w");
        path.to_string_lossy().to_string()
    });

    let output = Command::new(&w_bin)
        .args(args)
        .output()
        .expect("Failed to execute w command");

    CommandResult::from_output(output)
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
    let w_paths = ["/usr/bin/w", "/bin/w", "w"];

    for w_path in &w_paths {
        if let Ok(output) = Command::new(w_path)
            .args(args)
            .env("LANG", "C")
            .env("LC_ALL", "C")
            .output()
        {
            return Some(CommandResult::from_output(output));
        }
    }

    None
}

/// 检查是否有系统 w 命令可用
///
/// # 返回值
///
/// 如果系统有 w 命令返回 true，否则返回 false
#[allow(dead_code)]
pub fn has_system_w() -> bool {
    let w_paths = ["/usr/bin/w", "/bin/w"];

    for w_path in &w_paths {
        if Command::new(w_path)
            .arg("--version")
            .env("LANG", "C")
            .env("LC_ALL", "C")
            .output()
            .is_ok()
        {
            return true;
        }
    }

    false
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
