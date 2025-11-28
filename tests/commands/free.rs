//! free 命令项目级测试
//!
//! 集中管理所有 free 命令的项目级测试，包括：
//! - 测试套件定义
//! - 兼容性测试
//! - 容差测试
//! - 使用示例

use crate::framework::{
    OutputValidator, TestCase, TestConfig, TestExecutor, TestReporter, TestSuite,
    ToleranceValidator,
};
use std::path::PathBuf;

// ============================================================================
// 测试套件定义
// ============================================================================

/// 基础功能测试套件
pub fn suite_basic() -> TestSuite {
    TestSuite::new("free basic tests")
        .add_test(TestCase::new("free default").command("free"))
        .add_test(TestCase::new("free -h").command("free -h"))
        .add_test(TestCase::new("free -m").command("free -m"))
        .add_test(TestCase::new("free -g").command("free -g"))
}

/// 单位测试套件
pub fn suite_units() -> TestSuite {
    TestSuite::new("free units tests")
        .add_test(TestCase::new("free -b").command("free -b"))
        .add_test(TestCase::new("free -k").command("free -k"))
        .add_test(TestCase::new("free -m").command("free -m"))
        .add_test(TestCase::new("free -g").command("free -g"))
        .add_test(TestCase::new("free --kilo").command("free --kilo"))
        .add_test(TestCase::new("free --mega").command("free --mega"))
        .add_test(TestCase::new("free --giga").command("free --giga"))
}

/// 显示选项测试套件
pub fn suite_display_options() -> TestSuite {
    TestSuite::new("free display options tests")
        .add_test(TestCase::new("free -t").command("free -t"))
        .add_test(TestCase::new("free -w").command("free -w"))
        .add_test(TestCase::new("free -l").command("free -l"))
        .add_test(TestCase::new("free -v").command("free -v"))
}

/// 组合选项测试套件
pub fn suite_combinations() -> TestSuite {
    TestSuite::new("free combinations tests")
        .add_test(TestCase::new("free -h -t").command("free -h -t"))
        .add_test(TestCase::new("free -h -w").command("free -h -w"))
        .add_test(TestCase::new("free -m -t").command("free -m -t"))
        .add_test(TestCase::new("free -m -w").command("free -m -w"))
        .add_test(TestCase::new("free -h -t -w").command("free -h -t -w"))
}

/// 完整测试套件（所有测试）
pub fn suite_complete() -> TestSuite {
    let mut suite = TestSuite::new("free complete tests");
    suite.tests.extend(suite_basic().tests);
    suite.tests.extend(suite_units().tests);
    suite.tests.extend(suite_display_options().tests);
    suite.tests.extend(suite_combinations().tests);
    suite
}

// ============================================================================
// 兼容性测试
// ============================================================================

/// 创建测试配置
fn test_config() -> TestConfig {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let workspace_root = PathBuf::from(manifest_dir);
    let rust_binary = workspace_root.join("target/debug");

    TestConfig::new()
        .native_binary(PathBuf::from("/usr/bin"))
        .rust_binary(rust_binary)
}

#[cfg(test)]
mod compatibility_tests {
    use super::*;

    #[test]
    #[ignore] // 需要编译的二进制文件
    fn test_basic_compatibility() {
        let executor = TestExecutor::new(test_config());
        let suite = suite_basic();

        match executor.run_suite(&suite) {
            Ok(result) => {
                println!("\n========================================");
                println!("Free Basic Compatibility Test Results");
                println!("========================================");
                println!("Total:  {}", result.total_count());
                println!(
                    "Passed: {} ({:.1}%)",
                    result.passed_count(),
                    result.pass_rate() * 100.0
                );
                println!("Failed: {}", result.failed_count());
                println!("Duration: {}ms", result.total_duration_ms);

                // 生成 HTML 报告
                let reporter = TestReporter::html();
                let report = reporter.generate_suite_report(&result);
                std::fs::create_dir_all("test-results").ok();
                std::fs::write("test-results/free_basic_compatibility.html", report)
                    .expect("Failed to write report");

                println!("\nHTML report saved to: test-results/free_basic_compatibility.html");

                // 如果有失败，打印详情
                if result.has_failures() {
                    println!("\nFailed tests:");
                    for test_result in &result.results {
                        if test_result.failed() {
                            println!("  - {}: {}", test_result.test_name, test_result.comparison);
                        }
                    }
                }

                // 断言通过率
                assert!(
                    result.pass_rate() >= 0.8,
                    "Pass rate should be at least 80%, got {:.1}%",
                    result.pass_rate() * 100.0
                );
            }
            Err(e) => {
                panic!("Test suite execution failed: {e}");
            }
        }
    }

    #[test]
    #[ignore]
    fn test_units_compatibility() {
        let executor = TestExecutor::new(test_config());
        let suite = suite_units();

        match executor.run_suite(&suite) {
            Ok(result) => {
                println!("\n========================================");
                println!("Free Units Compatibility Test Results");
                println!("========================================");
                println!("Total:  {}", result.total_count());
                println!(
                    "Passed: {} ({:.1}%)",
                    result.passed_count(),
                    result.pass_rate() * 100.0
                );
                println!("Failed: {}", result.failed_count());

                let reporter = TestReporter::html();
                let report = reporter.generate_suite_report(&result);
                std::fs::create_dir_all("test-results").ok();
                std::fs::write("test-results/free_units_compatibility.html", report)
                    .expect("Failed to write report");

                println!("\nHTML report saved to: test-results/free_units_compatibility.html");
            }
            Err(e) => {
                panic!("Test suite execution failed: {e}");
            }
        }
    }

    #[test]
    #[ignore]
    fn test_complete_compatibility() {
        let executor = TestExecutor::new(test_config());
        let suite = suite_complete();

        match executor.run_suite(&suite) {
            Ok(result) => {
                println!("\n========================================");
                println!("Free Complete Compatibility Test Results");
                println!("========================================");
                println!("Total:  {}", result.total_count());
                println!(
                    "Passed: {} ({:.1}%)",
                    result.passed_count(),
                    result.pass_rate() * 100.0
                );
                println!("Failed: {}", result.failed_count());
                println!("Duration: {}ms", result.total_duration_ms);

                let reporter = TestReporter::html();
                let report = reporter.generate_suite_report(&result);
                std::fs::create_dir_all("test-results").ok();
                std::fs::write("test-results/free_complete_compatibility.html", report)
                    .expect("Failed to write report");

                println!("\nHTML report saved to: test-results/free_complete_compatibility.html");
            }
            Err(e) => {
                panic!("Test suite execution failed: {e}");
            }
        }
    }
}

// ============================================================================
// 容差测试
// ============================================================================

#[cfg(test)]
mod tolerance_tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_with_tolerance() {
        let executor = TestExecutor::new(test_config());
        let suite = TestSuite::new("free with tolerance")
            .add_test(TestCase::new("free -k").command("free -k"))
            .add_test(TestCase::new("free -h -w").command("free -h -w"));

        let result = executor.run_suite(&suite).unwrap();

        println!("\n========================================");
        println!("Free Command Tolerance Test Results");
        println!("========================================");
        println!("Total:  {}", result.total_count());
        println!(
            "Passed: {} ({:.1}%)",
            result.passed_count(),
            result.pass_rate() * 100.0
        );
        println!("Failed: {}", result.failed_count());
        println!("Duration: {}ms", result.total_duration_ms);

        // 对于失败的测试，使用容差验证器重新验证
        println!("\n--- Revalidating with ToleranceValidator ---");
        let validator = ToleranceValidator::new()
            .absolute_tolerance(5000.0) // 允许5000KB的差异
            .relative_tolerance(0.02); // 允许2%的相对差异

        let mut tolerance_passed = 0;
        for test_result in &result.results {
            if test_result.failed() {
                println!("\nTest: {}", test_result.test_name);
                match validator.validate(&test_result.native_output, &test_result.rust_output) {
                    Ok(()) => {
                        println!("  ✓ Passed with tolerance validation");
                        tolerance_passed += 1;
                    }
                    Err(e) => {
                        println!("  ✗ Still failed: {e}");
                    }
                }
            }
        }

        println!("\n--- Summary ---");
        println!("Original pass rate: {:.1}%", result.pass_rate() * 100.0);
        println!(
            "With tolerance: {}/{} tests passed",
            result.passed_count() + tolerance_passed,
            result.total_count()
        );

        // 断言：使用容差验证后，所有测试都应该通过
        assert_eq!(
            result.passed_count() + tolerance_passed,
            result.total_count(),
            "All tests should pass with tolerance validation"
        );
    }

    #[test]
    fn test_tolerance_validator_basic() {
        let validator = ToleranceValidator::new()
            .absolute_tolerance(100.0)
            .relative_tolerance(0.01);

        // 测试完全相同的输出
        let text = "Mem: 1000 2000 3000";
        assert!(validator.validate(text, text).is_ok());

        // 测试在容差范围内的差异
        let native = "Mem: 1000 2000 3000";
        let rust = "Mem: 1050 2050 3050";
        assert!(validator.validate(native, rust).is_ok());

        // 测试超出容差的差异
        let native = "Mem: 1000 2000 3000";
        let rust = "Mem: 1200 2000 3000";
        assert!(validator.validate(native, rust).is_err());
    }

    #[test]
    fn test_tolerance_validator_real_output() {
        let validator = ToleranceValidator::new()
            .absolute_tolerance(5000.0) // 5MB tolerance
            .relative_tolerance(0.02); // 2% relative tolerance

        // 模拟真实的 free 输出（数值略有不同）
        let native = r#"               total        used        free      shared  buff/cache   available
Mem:         2959580     2563988       72996        4260      472072      395592
Swap:        3108860      207036     2901824"#;

        let rust = r#"               total        used        free      shared  buff/cache   available
Mem:         2959580     2563856       72996        4260      472204      395724
Swap:        3108860      207036     2901824"#;

        assert!(
            validator.validate(native, rust).is_ok(),
            "Should pass with tolerance"
        );
    }
}

// ============================================================================
// 使用示例
// ============================================================================

#[cfg(test)]
mod examples {
    use super::*;

    /// 示例：运行单个测试
    #[test]
    #[ignore]
    fn example_single_test() {
        let config = test_config();
        let executor = TestExecutor::new(config);
        let test = TestCase::new("free -h test").command("free -h");

        match executor.run_test(&test) {
            Ok(result) => {
                println!(
                    "Test result: {}",
                    if result.passed() { "PASSED" } else { "FAILED" }
                );
                println!("Duration: {}ms", result.duration_ms);

                let reporter = TestReporter::text();
                let report = reporter.generate_report(&result);
                println!("\n{report}");

                assert!(result.passed(), "Test should pass");
            }
            Err(e) => {
                panic!("Test execution failed: {e}");
            }
        }
    }

    /// 示例：运行测试套件
    #[test]
    #[ignore]
    fn example_test_suite() {
        let suite = suite_basic();
        let executor = TestExecutor::new(test_config());

        match executor.run_suite(&suite) {
            Ok(result) => {
                println!("\nTest Suite: {}", result.suite_name);
                println!("Total: {}", result.total_count());
                println!("Passed: {}", result.passed_count());
                println!("Failed: {}", result.failed_count());
                println!("Pass Rate: {:.1}%", result.pass_rate() * 100.0);

                let reporter = TestReporter::html();
                let report = reporter.generate_suite_report(&result);
                std::fs::create_dir_all("test-results").ok();
                std::fs::write("test-results/free_example_suite_report.html", report)
                    .expect("Failed to write report");

                println!("\nHTML report saved to: test-results/free_example_suite_report.html");
            }
            Err(e) => {
                panic!("Test suite execution failed: {e}");
            }
        }
    }
}
