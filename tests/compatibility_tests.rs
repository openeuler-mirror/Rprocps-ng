//! 兼容性测试
//!
//! 对比 Rust 实现与原生 procps-ng 工具的输出
//!
//! 注意：free 命令的测试已移至 tests/commands/free.rs
//! 本文件保留用于其他命令的兼容性测试和跨命令测试

mod framework;
mod commands;

use framework::{TestConfig, TestExecutor, TestReporter, TestSuite, TestCase};
use std::path::PathBuf;

/// 创建测试配置
fn test_config() -> TestConfig {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let workspace_root = PathBuf::from(manifest_dir);
    let rust_binary = workspace_root.join("target/debug");

    TestConfig::new()
        .native_binary(PathBuf::from("/usr/bin"))
        .rust_binary(rust_binary)
}

// ============================================================================
// Free 命令测试（使用新结构）
// ============================================================================

#[test]
#[ignore] // 需要编译的二进制文件
fn test_free_compatibility() {
    // 使用 commands::free 模块中的测试套件
    let executor = TestExecutor::new(test_config());
    let suite = commands::free::suite_complete();

    match executor.run_suite(&suite) {
        Ok(result) => {
            println!("\n========================================");
            println!("Free Command Compatibility Test Results");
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
            std::fs::write("test-results/free_compatibility.html", report)
                .expect("Failed to write report");

            println!("\nHTML report saved to: test-results/free_compatibility.html");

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

// ============================================================================
// 其他命令的兼容性测试
// ============================================================================

#[test]
#[ignore]
fn test_uptime_compatibility() {
    let executor = TestExecutor::new(test_config());
    let suite = TestSuite::new("uptime command tests")
        .add_test(TestCase::new("uptime default").command("uptime"))
        .add_test(TestCase::new("uptime -p").command("uptime -p"))
        .add_test(TestCase::new("uptime -s").command("uptime -s"));

    match executor.run_suite(&suite) {
        Ok(result) => {
            println!("\n========================================");
            println!("Uptime Command Compatibility Test Results");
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
            std::fs::write("test-results/uptime_compatibility.html", report)
                .expect("Failed to write report");

            println!("\nHTML report saved to: test-results/uptime_compatibility.html");
        }
        Err(e) => {
            panic!("Test suite execution failed: {e}");
        }
    }
}

#[test]
#[ignore]
fn test_ps_compatibility() {
    let executor = TestExecutor::new(test_config());
    let suite = TestSuite::new("ps command basic tests")
        .add_test(TestCase::new("ps default").command("ps"))
        .add_test(TestCase::new("ps -e").command("ps -e"))
        .add_test(TestCase::new("ps -f").command("ps -f"))
        .add_test(TestCase::new("ps -l").command("ps -l"))
        .add_test(TestCase::new("ps aux").command("ps aux"));

    match executor.run_suite(&suite) {
        Ok(result) => {
            println!("\n========================================");
            println!("PS Command Compatibility Test Results");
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
            std::fs::write("test-results/ps_compatibility.html", report)
                .expect("Failed to write report");

            println!("\nHTML report saved to: test-results/ps_compatibility.html");
        }
        Err(e) => {
            panic!("Test suite execution failed: {e}");
        }
    }
}

// ============================================================================
// 跨命令集成测试
// ============================================================================

#[test]
#[ignore]
fn test_all_commands_compatibility() {
    let executor = TestExecutor::new(test_config());
    
    // 使用新结构的 free 测试
    let free_suite = commands::free::suite_basic();
    
    // 其他命令的测试
    let uptime_suite = TestSuite::new("uptime tests")
        .add_test(TestCase::new("uptime").command("uptime"));
    
    let all_suites = vec![free_suite, uptime_suite];

    println!("\n========================================");
    println!("All Commands Compatibility Test");
    println!("========================================\n");

    let mut total_passed = 0;
    let mut total_failed = 0;
    let mut total_duration = 0;

    for suite in all_suites {
        match executor.run_suite(&suite) {
            Ok(result) => {
                println!("Suite: {}", result.suite_name);
                println!(
                    "  Passed: {}/{} ({:.1}%)",
                    result.passed_count(),
                    result.total_count(),
                    result.pass_rate() * 100.0
                );

                total_passed += result.passed_count();
                total_failed += result.failed_count();
                total_duration += result.total_duration_ms;

                let reporter = TestReporter::html();
                let report = reporter.generate_suite_report(&result);
                let filename = format!(
                    "test-results/{}_compatibility.html",
                    result.suite_name.replace(" ", "_").to_lowercase()
                );
                std::fs::create_dir_all("test-results").ok();
                std::fs::write(&filename, report).ok();
            }
            Err(e) => {
                eprintln!("Suite {} failed: {}", suite.name, e);
            }
        }
    }

    println!("\n========================================");
    println!("Overall Results");
    println!("========================================");
    println!("Total Passed: {total_passed}");
    println!("Total Failed: {total_failed}");
    println!("Total Duration: {total_duration}ms");
    println!(
        "Overall Pass Rate: {:.1}%",
        (total_passed as f64 / (total_passed + total_failed) as f64) * 100.0
    );
    println!("\nReports saved to: test-results/");
}

#[test]
fn test_framework_basic_functionality() {
    // 这个测试不需要实际的二进制文件，只测试框架本身
    let test = TestCase::new("test1").command("echo hello");
    assert_eq!(test.command, "echo");
    assert_eq!(test.args, vec!["hello"]);

    let suite = TestSuite::new("test suite").add_test(test);
    assert_eq!(suite.tests.len(), 1);

    println!("✓ Framework basic functionality test passed");
}