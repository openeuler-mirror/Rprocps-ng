//! 过滤规则系统
//!
//! 定义过滤规则和通用过滤规则集

use regex::Regex;

/// 过滤规则
#[derive(Debug, Clone)]
pub struct FilterRule {
    /// 规则名称
    pub name: String,
    /// 匹配模式（正则表达式）
    pub pattern: Regex,
    /// 替换文本
    pub replacement: String,
}

impl FilterRule {
    /// 创建新的过滤规则
    pub fn new(name: &str, pattern: &str, replacement: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            name: name.to_string(),
            pattern: Regex::new(pattern)?,
            replacement: replacement.to_string(),
        })
    }

    /// 应用过滤规则
    pub fn apply(&self, input: &str) -> String {
        self.pattern
            .replace_all(input, &self.replacement)
            .to_string()
    }
}

/// 通用过滤规则（放在 compat-test crate 中）
pub struct CommonFilterRules;

impl CommonFilterRules {
    /// 通用时间过滤规则
    ///
    /// 匹配 HH:MM:SS 或 HH:MM 格式的时间
    pub fn time_rules() -> Vec<FilterRule> {
        vec![
            FilterRule::new("time_hms", r"\d{1,2}:\d{2}:\d{2}", "<TIME>").expect("无效的时间模式"),
            FilterRule::new("time_hm", r"\d{1,2}:\d{2}", "<TIME>").expect("无效的时间模式"),
            FilterRule::new("date", r"\d{4}-\d{2}-\d{2}", "<DATE>").expect("无效的日期模式"),
        ]
    }

    /// 通用 PID 过滤规则
    ///
    /// 匹配纯数字 PID（1-7 位数字）
    pub fn pid_rules() -> Vec<FilterRule> {
        vec![FilterRule::new("pid", r"\b\d{1,7}\b", "<PID>").expect("无效的 PID 模式")]
    }

    /// 通用负载过滤规则
    ///
    /// 匹配 load average: X.XX, X.XX, X.XX 格式
    pub fn load_rules() -> Vec<FilterRule> {
        vec![FilterRule::new(
            "load_average",
            r"load average:\s*[\d.]+,\s*[\d.]+,\s*[\d.]+",
            "load average: <LOAD>, <LOAD>, <LOAD>",
        )
        .expect("无效的负载平均值模式")]
    }

    /// 通用内存值过滤规则
    ///
    /// 匹配数字后跟单位 (K, M, G, Ki, Mi, Gi)
    pub fn memory_rules() -> Vec<FilterRule> {
        vec![
            FilterRule::new("memory", r"\d+(\.\d+)?[KMGkmg]i?[Bb]?", "<MEM>")
                .expect("无效的内存模式"),
        ]
    }

    /// 运行时间过滤规则
    ///
    /// 匹配 up X days, H:MM 或 up H:MM 格式
    pub fn uptime_rule() -> FilterRule {
        FilterRule::new(
            "uptime",
            r"up\s+(?:\d+\s+days?,\s*)?\d+:\d+|up\s+\d+\s+min",
            "up <UPTIME>",
        )
        .expect("无效的运行时间模式")
    }

    /// 用户数量过滤规则
    ///
    /// 匹配 X user 或 X users 格式
    pub fn user_count_rule() -> FilterRule {
        FilterRule::new("user_count", r"\d+\s+users?", "<N> users").expect("无效的用户数量模式")
    }
}

/// 工具专用过滤规则 trait
///
/// 各工具在 tests/common 模块中实现此 trait
pub trait ToolFilterRules {
    /// 获取工具专用的过滤规则
    fn rules() -> Vec<FilterRule>;
}

/// 过滤规则辅助函数
pub struct FilterRules;

impl FilterRules {
    /// 应用所有过滤规则
    pub fn apply_all(rules: &[FilterRule], input: &str) -> String {
        let mut result = input.to_string();
        for rule in rules {
            result = rule.apply(&result);
        }
        result
    }

    /// 常用时间相关过滤规则（兼容旧 API）
    pub fn time_rules() -> Vec<FilterRule> {
        CommonFilterRules::time_rules()
    }

    /// 常用负载平均值过滤规则（兼容旧 API）
    pub fn load_average_rule() -> FilterRule {
        CommonFilterRules::load_rules()
            .into_iter()
            .next()
            .expect("负载规则不存在")
    }

    /// 常用运行时间过滤规则（兼容旧 API）
    pub fn uptime_rule() -> FilterRule {
        CommonFilterRules::uptime_rule()
    }

    /// 常用用户数量过滤规则（兼容旧 API）
    pub fn user_count_rule() -> FilterRule {
        CommonFilterRules::user_count_rule()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_rule_new() {
        let rule = FilterRule::new("test", r"\d+", "<NUM>").unwrap();
        assert_eq!(rule.name, "test");
        assert_eq!(rule.replacement, "<NUM>");
    }

    #[test]
    fn test_filter_rule_apply() {
        let rule = FilterRule::new("test", r"\d+", "<NUM>").unwrap();
        assert_eq!(rule.apply("abc 123 def"), "abc <NUM> def");
        assert_eq!(rule.apply("no numbers"), "no numbers");
    }

    #[test]
    fn test_common_filter_rules_time() {
        let rules = CommonFilterRules::time_rules();
        assert!(!rules.is_empty());
        let input = "10:30:45 and 14:20";
        let result = FilterRules::apply_all(&rules, input);
        assert!(result.contains("<TIME>"));
    }

    #[test]
    fn test_common_filter_rules_pid() {
        let rules = CommonFilterRules::pid_rules();
        assert!(!rules.is_empty());
        let input = "PID 12345";
        let result = FilterRules::apply_all(&rules, input);
        assert!(result.contains("<PID>"));
    }

    #[test]
    fn test_common_filter_rules_load() {
        let rules = CommonFilterRules::load_rules();
        assert!(!rules.is_empty());
        let input = "load average: 0.00, 0.01, 0.05";
        let result = FilterRules::apply_all(&rules, input);
        assert!(result.contains("<LOAD>"));
    }

    #[test]
    fn test_common_filter_rules_memory() {
        let rules = CommonFilterRules::memory_rules();
        assert!(!rules.is_empty());
        let input = "Memory: 1024Ki used";
        let result = FilterRules::apply_all(&rules, input);
        assert!(result.contains("<MEM>"));
    }

    #[test]
    fn test_filter_rules_apply_all() {
        let rules = vec![
            FilterRule::new("num", r"\d+", "<NUM>").unwrap(),
            FilterRule::new("word", r"hello", "<GREETING>").unwrap(),
        ];
        let result = FilterRules::apply_all(&rules, "hello 123 world");
        assert_eq!(result, "<GREETING> <NUM> world");
    }

    #[test]
    fn test_filter_idempotence() {
        // 属性 2: 过滤对比幂等性
        let rules = CommonFilterRules::time_rules();
        let input = "10:30:45 test";
        let once = FilterRules::apply_all(&rules, input);
        let twice = FilterRules::apply_all(&rules, &once);
        assert_eq!(once, twice, "过滤应该是幂等的");
    }
}
