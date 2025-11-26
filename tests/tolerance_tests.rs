//! 容差验证测试
//!
//! 测试使用 ToleranceValidator 处理动态数据

mod framework;

use framework::{OutputValidator, TestCase, TestConfig, TestExecutor, TestSuite, ToleranceValidator};
use std::path::PathBuf;

#[test]
#[ignore]
fn test_free_with_tolerance() {
    // 配置测试
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let config = TestConfig::new()
        .native_binary(PathBuf::from("/usr/bin"))
        .rust_binary(PathBuf::from(manifest_dir).join("target/debug"));

    let executor = TestExecutor::new(config);

    // 创建测试套件
    let suite = TestSuite::new("free with tolerance")
        .add_test(TestCase::new("free -k").command("free -k"))
        .add_test(TestCase::new("free -h -w").command("free -h -w"));

    // 执行测试
    let result = executor.run_suite(&suite).unwrap();

    // 打印结果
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
                    println!("  ✗ Still failed: {}", e);
                }
            }
        }
    }

    println!("\n--- Summary ---");
    println!(
        "Original pass rate: {:.1}%",
        result.pass_rate() * 100.0
    );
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
fn test_tolerance_validator_real_free_output() {
    let validator = ToleranceValidator::new()
        .absolute_tolerance(5000.0) // 5MB tolerance for memory values
        .relative_tolerance(0.02); // 2% relative tolerance

    // 模拟真实的 free 输出（数值略有不同）
    let native = r#"               total        used        free      shared  buff/cache   available
Mem:         2959580     2563988       72996        4260      472072      395592
Swap:        3108860      207036     2901824"#;

    let rust = r#"               total        used        free      shared  buff/cache   available
Mem:         2959580     2563856       72996        4260      472204      395724
Swap:        3108860      207036     2901824"#;

    // 应该通过验证（差异在容差范围内）
    assert!(
        validator.validate(native, rust).is_ok(),
        "Should pass with tolerance"
    );
}