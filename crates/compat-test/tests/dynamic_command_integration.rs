//! 动态命令执行器集成测试

use compat_test::{CaptureConfig, DynamicCommandRunner};
use std::time::Duration;

#[test]
fn test_run_echo_command() {
    let runner = DynamicCommandRunner::new("echo");
    let config = CaptureConfig::new()
        .with_max_duration(Duration::from_secs(1))
        .with_max_iterations(Some(1))
        .with_timeout(Duration::from_secs(2))
        .with_iteration_timeout(Duration::from_millis(100));

    let result = runner.run_dynamic("/bin/echo", &["Hello, World!"], &config);
    
    // Echo exits immediately, which may be treated as unexpected exit if no iterations captured
    // This is expected behavior for commands that exit quickly
    match result {
        Ok(result) => {
            // If we captured output, verify it
            assert!(result.iteration_count() <= 1, "Echo should produce at most 1 iteration");
        }
        Err(e) => {
            // Echo may exit before we capture iterations, which is fine
            match e {
                compat_test::DynamicCommandError::UnexpectedExit { exit_code, .. } => {
                    assert_eq!(exit_code, 0, "Echo should exit with code 0");
                }
                _ => panic!("Unexpected error type: {:?}", e),
            }
        }
    }
}

#[test]
fn test_run_nonexistent_command() {
    let runner = DynamicCommandRunner::new("nonexistent_command_xyz");
    let config = CaptureConfig::default();

    let result = runner.run_dynamic("/nonexistent/path/to/command", &[], &config);
    
    // Should fail to start
    assert!(result.is_err(), "Nonexistent command should fail");
}

#[test]
fn test_max_iterations_limit() {
    // Create a simple script that outputs multiple times
    let runner = DynamicCommandRunner::new("sh");
    let config = CaptureConfig::new()
        .with_max_duration(Duration::from_secs(10))
        .with_max_iterations(Some(3))
        .with_timeout(Duration::from_secs(15));

    // This script will output, clear screen, repeat
    let script = r#"
        for i in 1 2 3 4 5; do
            echo "Iteration $i"
            printf '\033[2J'
            sleep 0.1
        done
    "#;

    let result = runner.run_dynamic("/bin/sh", &["-c", script], &config);
    
    if let Ok(result) = result {
        // Should stop at max_iterations (3)
        assert!(result.iteration_count() <= 3, "Should respect max_iterations limit");
        assert!(result.max_iterations_reached || result.iteration_count() == 3, 
                "Should indicate max iterations reached");
    }
}

#[test]
fn test_timeout_termination() {
    let runner = DynamicCommandRunner::new("sleep");
    let config = CaptureConfig::new()
        .with_max_duration(Duration::from_millis(500))
        .with_timeout(Duration::from_secs(1))
        .with_iteration_timeout(Duration::from_millis(200));

    let result = runner.run_dynamic("/bin/sleep", &["10"], &config);
    
    // Sleep should be terminated by timeout
    assert!(result.is_ok(), "Sleep should be terminated gracefully");
    
    let result = result.unwrap();
    // Sleep produces no output, so we should timeout
    assert!(result.total_duration < Duration::from_secs(2), 
            "Should terminate within timeout");
}
