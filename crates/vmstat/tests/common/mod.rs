//! vmstat 兼容性测试的通用辅助函数

// 重新导出 compat-test crate 的核心类型和函数
pub use compat_test::{CommandRunner, Comparator, CompareMode, FilterRule};

/// vmstat 特定的过滤规则
pub fn vmstat_filter_rules() -> Vec<FilterRule> {
    vec![
        // 过滤所有数字（统计数据会实时变化）
        FilterRule::new("numbers", r"\b\d+\b", "<NUM>").expect("无效的数字模式"),
        // 过滤时间戳
        FilterRule::new(
            "timestamp",
            r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}",
            "<TIMESTAMP>",
        )
        .expect("无效的时间戳模式"),
        // 过滤设备名称（可能因系统而异）
        FilterRule::new(
            "device",
            r"\b(sd[a-z]\d*|nvme\d+n\d+p?\d*|vd[a-z]\d*)\b",
            "<DEVICE>",
        )
        .expect("无效的设备名模式"),
        // 规范化多个空格为单个空格
        FilterRule::new("spaces", r"\s+", " ").expect("无效的空格模式"),
        // 过滤行首行尾空白
        FilterRule::new("trim", r"(?m)^\s+|\s+$", "").expect("无效的trim模式"),
    ]
}

/// 创建 vmstat 对比器
pub fn create_vmstat_comparator() -> Comparator {
    Comparator::new(vmstat_filter_rules())
}

/// 获取 vmstat 命令运行器
fn get_runner() -> CommandRunner {
    CommandRunner::new("vmstat")
}

/// 检查是否有系统 vmstat 命令可用
pub fn has_system_vmstat() -> bool {
    get_runner().has_system_command()
}

/// 运行 vmstat 兼容性测试
pub fn run_compat_test(test_name: &str, args: &[&str], modes: &[CompareMode]) {
    let runner = get_runner();

    // 检查系统是否有 vmstat 命令
    if !runner.has_system_command() {
        eprintln!("警告: 系统未安装 vmstat，跳过测试 {}", test_name);
        return;
    }

    // 运行两个版本
    let our_result = runner.run_our(args);
    let system_result = runner.run_system(args).expect("无法运行系统 vmstat");

    // 创建对比器并执行对比
    let comparator = create_vmstat_comparator();
    let compare_result = comparator.compare(&our_result, &system_result, modes);

    // 断言对比成功
    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message(test_name, args)
    );
}

/// 兼容性测试宏
///
/// 自动检查系统命令是否可用，如果不可用则跳过测试
#[macro_export]
macro_rules! compat_test {
    ($test_name:ident, $test_fn:expr) => {
        #[test]
        fn $test_name() {
            if !$crate::common::has_system_vmstat() {
                eprintln!("跳过兼容性测试：系统没有 vmstat 命令");
                return;
            }
            $test_fn();
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vmstat_filter_rules_not_empty() {
        let rules = vmstat_filter_rules();
        assert!(!rules.is_empty(), "过滤规则不应为空");
    }

    #[test]
    fn test_vmstat_filter_rules_contains_expected() {
        let rules = vmstat_filter_rules();
        let rule_names: Vec<_> = rules.iter().map(|r| r.name.as_str()).collect();

        assert!(rule_names.contains(&"numbers"), "应包含数字过滤规则");
        assert!(rule_names.contains(&"timestamp"), "应包含时间戳过滤规则");
        assert!(rule_names.contains(&"device"), "应包含设备名过滤规则");
    }

    #[test]
    fn test_comparator_with_vmstat_rules() {
        let comparator = create_vmstat_comparator();
        assert!(!comparator.filter_rules.is_empty(), "对比器应包含过滤规则");
    }

    #[test]
    fn test_has_system_vmstat() {
        // 这个测试只是检查函数能正常运行，不强制要求系统有 vmstat
        let _ = has_system_vmstat();
    }
}
