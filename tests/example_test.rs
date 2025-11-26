//! 测试框架使用示例
//! 
//! 演示如何使用测试框架进行对比测试

mod framework;

use framework::{TestExecutor, TestCase, TestSuite, TestConfig, TestReporter, ReportFormat};
use std::path::PathBuf;

#[test]
fn example_free_test() {
    // 创建测试配置
    let config = TestConfig::new()
        .native_binary(PathBuf::from("/usr/bin"))
        .rust_binary(PathBuf::from("./target/debug"));

    // 创建测试执行器
    let executor = TestExecutor::new(config);

    // 创建测试用例
    let test = TestCase::new("free -h test")
        .command("free -h");

    // 执行测试
    match executor.run_test(&test) {
        Ok(result) => {
            println!("Test result: {}", if result.passed() { "PASSED" } else { "FAILED" });
            println!("Duration: {}ms", result.duration_ms);
            
            // 生成报告
            let reporter = TestReporter::text();
            let report = reporter.generate_report(&result);
            println!("\n{}", report);
            
            assert!(result.passed(), "Test should pass");
        }
        Err(e) => {
            panic!("Test execution failed: {}", e);
        }
    }
}

#[test]
fn example_test_suite() {
    // 创建测试套件
    let suite = TestSuite::new("free command tests")
        .add_test(TestCase::new("free default").command("free"))
        .add_test(TestCase::new("free -h").command("free -h"))
        .add_test(TestCase::new("free -m").command("free -m"))
        .add_test(TestCase::new("free -g").command("free -g"));

    // 创建执行器
    let executor = TestExecutor::with_default_config();

    // 执行测试套件
    match executor.run_suite(&suite) {
        Ok(result) => {
            println!("\nTest Suite: {}", result.suite_name);
            println!("Total: {}", result.total_count());
            println!("Passed: {}", result.passed_count());
            println!("Failed: {}", result.failed_count());
            println!("Pass Rate: {:.1}%", result.pass_rate() * 100.0);
            
            // 生成HTML报告
            let reporter = TestReporter::html();
            let report = reporter.generate_suite_report(&result);
            
            // 保存报告到文件
            std::fs::write("test-results/example_suite_report.html", report)
                .expect("Failed to write report");
            
            println!("\nHTML report saved to: test-results/example_suite_report.html");
        }
        Err(e) => {
            panic!("Test suite execution failed: {}", e);
        }
    }
}

#[test]
#[ignore] // 忽略此测试，因为它需要实际的二进制文件
fn example_uptime_test() {
    let config = TestConfig::new()
        .native_binary(PathBuf::from("/usr/bin"))
        .rust_binary(PathBuf::from("./target/debug"));

    let executor = TestExecutor::new(config);

    let test = TestCase::new("uptime test")
        .command("uptime");

    match executor.run_test(&test) {
        Ok(result) => {
            let reporter = TestReporter::text();
            println!("{}", reporter.generate_report(&result));
        }
        Err(e) => {
            eprintln!("Test failed: {}", e);
        }
    }
}