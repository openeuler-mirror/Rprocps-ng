/// Example demonstrating how to use the dynamic command testing API
///
/// This example shows:
/// 1. Basic usage with default configuration
/// 2. Advanced configuration with custom options
/// 3. Custom normalization functions
/// 4. Error handling

use compat_test::{
    CaptureConfig, ComparisonOptions, DynamicCommandRunner, DynamicComparator,
};
use std::time::Duration;

fn main() {
    println!("=== Dynamic Command Testing Examples ===\n");

    // Example 1: Basic usage with default configuration
    basic_usage_example();

    // Example 2: Advanced configuration
    advanced_configuration_example();

    // Example 3: Custom normalization
    custom_normalization_example();

    // Example 4: Error handling
    error_handling_example();
}

/// Example 1: Basic usage with default configuration
fn basic_usage_example() {
    println!("--- Example 1: Basic Usage ---");

    let mut comparator = DynamicComparator::new("watch");

    // Use default configuration (5 seconds, 10 iterations max)
    comparator.compare_dynamic(
        "basic_test",
        &["echo", "hello"],
        &CaptureConfig::default(),
        &ComparisonOptions::default(),
    );

    println!("Basic test completed\n");
}

/// Example 2: Advanced configuration
fn advanced_configuration_example() {
    println!("--- Example 2: Advanced Configuration ---");

    let mut comparator = DynamicComparator::new("watch");

    // Custom capture configuration
    let config = CaptureConfig {
        max_duration: Duration::from_secs(3),
        max_iterations: Some(5),
        timeout: Duration::from_secs(10),
        iteration_timeout: Duration::from_secs(1),
    };

    // Custom comparison options
    let options = ComparisonOptions {
        ignore_timestamps: true,
        normalize_whitespace: true,
        normalize_environment_data: false,
        custom_normalizer: None,
    };

    comparator.compare_dynamic(
        "advanced_test",
        &["date"],
        &config,
        &options,
    );

    println!("Advanced test completed\n");
}

/// Example 3: Custom normalization
fn custom_normalization_example() {
    println!("--- Example 3: Custom Normalization ---");

    let mut comparator = DynamicComparator::new("watch");

    // Define a custom normalizer that removes all digits
    let normalizer = |output: &str| -> String {
        output.chars()
            .filter(|c| !c.is_ascii_digit())
            .collect()
    };

    comparator.compare_dynamic_with_normalizer(
        "custom_norm_test",
        &["date"],
        &CaptureConfig::default(),
        normalizer,
    );

    println!("Custom normalization test completed\n");
}

/// Example 4: Error handling
fn error_handling_example() {
    println!("--- Example 4: Error Handling ---");

    let runner = DynamicCommandRunner::new("nonexistent_command");

    match runner.run_our_dynamic(&[], &CaptureConfig::default()) {
        Ok(result) => {
            println!("Captured {} iterations", result.iteration_count());
        }
        Err(e) => {
            println!("Error occurred: {}", e);
            println!("This is expected for a nonexistent command");
        }
    }

    println!("Error handling example completed\n");
}

/// Example 5: Direct runner usage (without comparison)
#[allow(dead_code)]
fn direct_runner_example() {
    println!("--- Example 5: Direct Runner Usage ---");

    let runner = DynamicCommandRunner::new("watch");

    let config = CaptureConfig {
        max_duration: Duration::from_secs(2),
        max_iterations: Some(3),
        timeout: Duration::from_secs(5),
        iteration_timeout: Duration::from_millis(500),
    };

    match runner.run_our_dynamic(&["-n", "0.5", "echo", "test"], &config) {
        Ok(result) => {
            println!("Captured {} iterations", result.iteration_count());
            println!("Total duration: {:?}", result.total_duration);
            println!("Timed out: {}", result.timed_out);
            println!("Max iterations reached: {}", result.max_iterations_reached);

            // Print each iteration
            for (i, iteration) in result.iterations.iter().enumerate() {
                println!("\nIteration {}:", i);
                println!("  Timestamp: {:?}", iteration.timestamp);
                println!("  Parsed output: {}", iteration.parsed_output);
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
        }
    }

    println!("Direct runner example completed\n");
}
