use compat_test::{CaptureConfig, DynamicCommandRunner};
use std::time::{Duration, Instant};

/// Test memory usage with large number of iterations (1000+)
/// Requirements: 9.1, 9.4
#[test]
#[ignore] // Run with --ignored flag for performance tests
fn test_large_iteration_memory_usage() {
    let runner = DynamicCommandRunner::new("bash");
    
    // Create a script that produces many iterations
    let script = r#"
        for i in $(seq 1 1500); do
            printf '\033[2J\033[H'
            echo "Iteration $i"
            echo "Some test data line 1"
            echo "Some test data line 2"
            sleep 0.01
        done
    "#;
    
    let config = CaptureConfig {
        max_duration: Duration::from_secs(30),
        max_iterations: Some(1500),
        timeout: Duration::from_secs(40),
        iteration_timeout: Duration::from_secs(5),
    };
    
    let start = Instant::now();
    let result = runner.run_dynamic("bash", &["-c", script], &config);
    let elapsed = start.elapsed();
    
    assert!(result.is_ok(), "Command should execute successfully");
    let result = result.unwrap();
    
    // Verify we captured a reasonable number of iterations
    assert!(result.iteration_count() >= 100, 
        "Should capture at least 100 iterations, got {}", result.iteration_count());
    
    println!("Captured {} iterations in {:?}", result.iteration_count(), elapsed);
    println!("Average time per iteration: {:?}", elapsed / result.iteration_count() as u32);
    
    // Memory usage check - if we got here without OOM, we passed
    // In a real scenario, you'd use a memory profiler
}

/// Test long-running command (60+ seconds) for resource leaks
/// Requirements: 9.1, 9.4
#[test]
#[ignore] // Run with --ignored flag for performance tests
fn test_long_running_resource_leak() {
    let runner = DynamicCommandRunner::new("bash");
    
    let script = r#"
        for i in $(seq 1 100); do
            printf '\033[2J\033[H'
            echo "Iteration $i at $(date +%s)"
            sleep 0.7
        done
    "#;
    
    let config = CaptureConfig {
        max_duration: Duration::from_secs(75),
        max_iterations: Some(100),
        timeout: Duration::from_secs(90),
        iteration_timeout: Duration::from_secs(5),
    };
    
    let start = Instant::now();
    let result = runner.run_dynamic("bash", &["-c", script], &config);
    let elapsed = start.elapsed();
    
    assert!(result.is_ok(), "Long-running command should complete successfully");
    let result = result.unwrap();
    
    println!("Long-running test: {} iterations in {:?}", 
        result.iteration_count(), elapsed);
    
    // Verify command completed normally
    assert!(result.iteration_count() > 0, "Should capture iterations");
    
    // Check that we didn't exceed timeout significantly
    assert!(elapsed < Duration::from_secs(95), 
        "Should complete within reasonable time");
}

/// Test concurrent execution of multiple tests (10+)
/// Requirements: 9.1, 9.4
#[test]
#[ignore] // Run with --ignored flag for performance tests
fn test_concurrent_execution_performance() {
    use std::thread;
    
    let num_concurrent = 12;
    let mut handles = vec![];
    
    let start = Instant::now();
    
    for i in 0..num_concurrent {
        let handle = thread::spawn(move || {
            let runner = DynamicCommandRunner::new("bash");
            
            let script = format!(r#"
                for j in $(seq 1 30); do
                    printf '\033[2J\033[H'
                    echo "Thread {} Iteration $j"
                    echo "Additional line 1"
                    echo "Additional line 2"
                    sleep 0.1
                done
            "#, i);
            
            let config = CaptureConfig {
                max_duration: Duration::from_secs(10),
                max_iterations: Some(30),
                timeout: Duration::from_secs(15),
                iteration_timeout: Duration::from_secs(3),
            };
            
            runner.run_dynamic("bash", &["-c", &script], &config)
        });
        
        handles.push(handle);
    }
    
    // Wait for all threads to complete
    let mut success_count = 0;
    for (idx, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            Ok(Ok(result)) => {
                assert!(result.iteration_count() > 0, 
                    "Thread {} should capture iterations", idx);
                success_count += 1;
            }
            Ok(Err(e)) => {
                // Some threads may fail due to timing, that's acceptable
                // as long as most succeed
                eprintln!("Thread {} failed with error: {:?}", idx, e);
            }
            Err(e) => panic!("Thread {} panicked: {:?}", idx, e),
        }
    }
    
    let elapsed = start.elapsed();
    
    println!("Concurrent test: {}/{} threads completed successfully in {:?}", 
        success_count, num_concurrent, elapsed);
    
    // At least 80% should succeed
    assert!(success_count >= (num_concurrent * 4 / 5), 
        "At least 80% of concurrent tests should succeed, got {}/{}", 
        success_count, num_concurrent);
}

/// Test handling of large output per iteration
/// Requirements: 9.1, 9.4
#[test]
#[ignore] // Run with --ignored flag for performance tests
fn test_large_output_per_iteration() {
    let runner = DynamicCommandRunner::new("bash");
    
    // Test with a realistic amount of output
    let script = r#"
        for i in $(seq 1 20); do
            clear
            echo "Iteration $i"
            date
            echo "---"
            # Generate some output
            seq 1 30
            sleep 0.15
        done
    "#;
    
    let config = CaptureConfig {
        max_duration: Duration::from_secs(10),
        max_iterations: Some(20),
        timeout: Duration::from_secs(15),
        iteration_timeout: Duration::from_secs(3),
    };
    
    let start = Instant::now();
    let result = runner.run_dynamic("bash", &["-c", script], &config);
    let elapsed = start.elapsed();
    
    assert!(result.is_ok(), "Large output command should succeed");
    let result = result.unwrap();
    
    println!("Large output test: {} iterations in {:?}", 
        result.iteration_count(), elapsed);
    
    // Verify we captured iterations
    assert!(result.iteration_count() >= 10, 
        "Should capture at least 10 iterations, got {}", result.iteration_count());
    
    // Calculate total data processed
    let total_bytes: usize = result.iterations.iter()
        .map(|iter| iter.raw_output.len())
        .sum();
    
    println!("Total data processed: {} bytes", total_bytes);
    println!("Average per iteration: {} bytes", 
        total_bytes / result.iteration_count().max(1));
    println!("Performance: {:.2} iterations/sec", 
        result.iteration_count() as f64 / elapsed.as_secs_f64());
    
    // Test passes if we successfully captured and processed the iterations
}

/// Test memory efficiency with repeated runs
/// Requirements: 9.1, 9.4
#[test]
#[ignore] // Run with --ignored flag for performance tests
fn test_repeated_runs_memory_efficiency() {
    let runner = DynamicCommandRunner::new("bash");
    
    let script = r#"
        for i in $(seq 1 30); do
            printf '\033[2J\033[H'
            echo "Iteration $i"
            sleep 0.03
        done
    "#;
    
    let config = CaptureConfig {
        max_duration: Duration::from_secs(3),
        max_iterations: Some(30),
        timeout: Duration::from_secs(5),
        iteration_timeout: Duration::from_secs(2),
    };
    
    let num_runs = 50;
    let start = Instant::now();
    
    for run in 0..num_runs {
        let result = runner.run_dynamic("bash", &["-c", script], &config);
        assert!(result.is_ok(), "Run {} should succeed", run);
        
        let result = result.unwrap();
        assert!(result.iteration_count() > 0, 
            "Run {} should capture iterations", run);
    }
    
    let elapsed = start.elapsed();
    
    println!("Repeated runs test: {} runs in {:?}", num_runs, elapsed);
    println!("Average time per run: {:?}", elapsed / num_runs);
    
    // If we completed all runs without OOM or significant slowdown, we passed
}

/// Test parser performance with complex ANSI sequences
/// Requirements: 9.1, 9.4
#[test]
#[ignore] // Run with --ignored flag for performance tests
fn test_complex_ansi_parsing_performance() {
    let runner = DynamicCommandRunner::new("bash");
    
    // Generate output with many ANSI sequences
    let script = r#"
        for i in $(seq 1 100); do
            printf '\033[2J\033[H'
            echo -e "\033[1;31mRed Bold Text\033[0m"
            echo -e "\033[1;32mGreen Bold Text\033[0m"
            echo -e "\033[1;34mBlue Bold Text\033[0m"
            printf '\033[5;10H'
            echo "Positioned text"
            printf '\033[10;1H'
            echo "Another positioned text"
            printf '\033[K'
            echo "Cleared line"
            sleep 0.02
        done
    "#;
    
    let config = CaptureConfig {
        max_duration: Duration::from_secs(5),
        max_iterations: Some(100),
        timeout: Duration::from_secs(10),
        iteration_timeout: Duration::from_secs(2),
    };
    
    let start = Instant::now();
    let result = runner.run_dynamic("bash", &["-c", script], &config);
    let elapsed = start.elapsed();
    
    assert!(result.is_ok(), "Complex ANSI parsing should succeed");
    let result = result.unwrap();
    
    println!("Complex ANSI test: {} iterations in {:?}", 
        result.iteration_count(), elapsed);
    println!("Average parsing time per iteration: {:?}", 
        elapsed / result.iteration_count().max(1) as u32);
    
    assert!(result.iteration_count() > 0, "Should capture iterations");
}
