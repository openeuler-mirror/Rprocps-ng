//! 测试辅助函数
//!
//! 提供常用的测试套件创建和辅助功能

use crate::framework::{TestCase, TestSuite};

/// 创建 free 命令测试套件
pub fn create_free_test_suite() -> TestSuite {
    TestSuite::new("free command tests")
        .add_test(TestCase::new("free default").command("free"))
        .add_test(TestCase::new("free -h").command("free -h"))
        .add_test(TestCase::new("free -m").command("free -m"))
        .add_test(TestCase::new("free -g").command("free -g"))
        .add_test(TestCase::new("free -k").command("free -k"))
        .add_test(TestCase::new("free -b").command("free -b"))
        .add_test(TestCase::new("free -t").command("free -t"))
        .add_test(TestCase::new("free -w").command("free -w"))
        .add_test(TestCase::new("free -l").command("free -l"))
        .add_test(TestCase::new("free -h -t").command("free -h -t"))
        .add_test(TestCase::new("free -h -w").command("free -h -w"))
}

/// 创建 uptime 命令测试套件
pub fn create_uptime_test_suite() -> TestSuite {
    TestSuite::new("uptime command tests")
        .add_test(TestCase::new("uptime default").command("uptime"))
        .add_test(TestCase::new("uptime -p").command("uptime -p"))
        .add_test(TestCase::new("uptime -s").command("uptime -s"))
        .add_test(TestCase::new("uptime --pretty").command("uptime --pretty"))
        .add_test(TestCase::new("uptime --since").command("uptime --since"))
}

/// 创建 ps 命令测试套件（基础）
pub fn create_ps_test_suite_basic() -> TestSuite {
    TestSuite::new("ps command basic tests")
        .add_test(TestCase::new("ps default").command("ps"))
        .add_test(TestCase::new("ps -e").command("ps -e"))
        .add_test(TestCase::new("ps -f").command("ps -f"))
        .add_test(TestCase::new("ps -l").command("ps -l"))
        .add_test(TestCase::new("ps aux").command("ps aux"))
        .add_test(TestCase::new("ps -ef").command("ps -ef"))
}

/// 创建 pidof 命令测试套件
pub fn create_pidof_test_suite() -> TestSuite {
    TestSuite::new("pidof command tests")
        .add_test(TestCase::new("pidof systemd").command("pidof systemd"))
        .add_test(TestCase::new("pidof init").command("pidof init"))
        .add_test(TestCase::new("pidof -s systemd").command("pidof -s systemd"))
}

/// 创建 pwdx 命令测试套件
pub fn create_pwdx_test_suite() -> TestSuite {
    TestSuite::new("pwdx command tests")
        .add_test(TestCase::new("pwdx 1").command("pwdx 1"))
        .add_test(TestCase::new("pwdx $$").command("pwdx $$"))
}

/// 创建所有命令的完整测试套件
pub fn create_all_test_suites() -> Vec<TestSuite> {
    vec![
        create_free_test_suite(),
        create_uptime_test_suite(),
        create_ps_test_suite_basic(),
        create_pidof_test_suite(),
        create_pwdx_test_suite(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_free_suite() {
        let suite = create_free_test_suite();
        assert_eq!(suite.name, "free command tests");
        assert!(!suite.tests.is_empty());
    }

    #[test]
    fn test_create_all_suites() {
        let suites = create_all_test_suites();
        assert_eq!(suites.len(), 5);
    }
}
