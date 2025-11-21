/// 集成测试
/// 测试 uptime 命令的完整功能和与其他命令的交互

use std::process::Command;

/// 获取 uptime 二进制文件路径
fn uptime_bin() -> String {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    format!("{}/../../target/debug/uptime", manifest_dir)
}

// ========== 基本功能测试 ==========

#[test]
fn test_uptime_runs_successfully() {
    let output = Command::new(uptime_bin())
        .output()
        .expect("Failed to execute uptime");
    
    assert!(output.status.success());
}

#[test]
fn test_uptime_default_output() {
    let output = Command::new(uptime_bin())
        .output()
        .expect("Failed to execute uptime");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // 默认输出应该包含这些元素
    assert!(stdout.contains("up"));
    assert!(stdout.contains("user") || stdout.contains("users"));
    assert!(stdout.contains("load average"));
}

#[test]
fn test_uptime_pretty_flag() {
    let output = Command::new(uptime_bin())
        .arg("-p")
        .output()
        .expect("Failed to execute uptime -p");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // Pretty 输出应该包含 "up"
    assert!(stdout.contains("up"));
}

#[test]
fn test_uptime_pretty_long_flag() {
    let output = Command::new(uptime_bin())
        .arg("--pretty")
        .output()
        .expect("Failed to execute uptime --pretty");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("up"));
}

#[test]
fn test_uptime_since_flag() {
    let output = Command::new(uptime_bin())
        .arg("-s")
        .output()
        .expect("Failed to execute uptime -s");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // Since 输出应该是日期时间格式
    assert!(stdout.contains("-")); // 日期分隔符
    assert!(stdout.contains(":")); // 时间分隔符
}

#[test]
fn test_uptime_since_long_flag() {
    let output = Command::new(uptime_bin())
        .arg("--since")
        .output()
        .expect("Failed to execute uptime --since");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("-"));
    assert!(stdout.contains(":"));
}

#[test]
fn test_uptime_raw_flag() {
    let output = Command::new(uptime_bin())
        .arg("-r")
        .output()
        .expect("Failed to execute uptime -r");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // Raw 输出应该包含数字
    let parts: Vec<&str> = stdout.trim().split_whitespace().collect();
    assert!(parts.len() >= 6); // epoch uptime users load1 load5 load15
}

#[test]
fn test_uptime_raw_long_flag() {
    let output = Command::new(uptime_bin())
        .arg("--raw")
        .output()
        .expect("Failed to execute uptime --raw");
    
    assert!(output.status.success());
}

#[test]
fn test_uptime_help_flag() {
    let output = Command::new(uptime_bin())
        .arg("-h")
        .output()
        .expect("Failed to execute uptime -h");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // 帮助输出应该包含这些内容
    assert!(stdout.contains("Usage"));
    assert!(stdout.contains("Options"));
    assert!(stdout.contains("--help"));
    assert!(stdout.contains("--version"));
}

#[test]
fn test_uptime_help_long_flag() {
    let output = Command::new(uptime_bin())
        .arg("--help")
        .output()
        .expect("Failed to execute uptime --help");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage"));
}

#[test]
fn test_uptime_version_flag() {
    let output = Command::new(uptime_bin())
        .arg("-V")
        .output()
        .expect("Failed to execute uptime -V");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // 版本输出应该包含程序名和版本号
    assert!(stdout.contains("uptime"));
}

#[test]
fn test_uptime_version_long_flag() {
    let output = Command::new(uptime_bin())
        .arg("--version")
        .output()
        .expect("Failed to execute uptime --version");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("uptime"));
}

// ========== 错误处理测试 ==========

#[test]
fn test_uptime_invalid_short_flag() {
    let output = Command::new(uptime_bin())
        .arg("-x")
        .output()
        .expect("Failed to execute uptime -x");
    
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // 应该显示错误信息和帮助
    assert!(stdout.contains("invalid option") || stdout.contains("Usage"));
}

#[test]
fn test_uptime_invalid_long_flag() {
    let output = Command::new(uptime_bin())
        .arg("--invalid")
        .output()
        .expect("Failed to execute uptime --invalid");
    
    assert!(!output.status.success());
}

#[test]
fn test_uptime_with_positional_arg() {
    let output = Command::new(uptime_bin())
        .arg("something")
        .output()
        .expect("Failed to execute uptime something");
    
    assert!(!output.status.success());
}

// ========== 标志组合测试 ==========

#[test]
fn test_uptime_multiple_short_flags() {
    let output = Command::new(uptime_bin())
        .arg("-ps")
        .output()
        .expect("Failed to execute uptime -ps");
    
    // 应该能够处理组合的短标志
    assert!(output.status.success());
}

#[test]
fn test_uptime_conflicting_flags() {
    let output = Command::new(uptime_bin())
        .arg("-p")
        .arg("-r")
        .output()
        .expect("Failed to execute uptime -p -r");
    
    // 应该能够处理冲突的标志（使用优先级）
    assert!(output.status.success());
}

#[test]
fn test_uptime_container_flag() {
    let output = Command::new(uptime_bin())
        .arg("-c")
        .output()
        .expect("Failed to execute uptime -c");
    
    assert!(output.status.success());
}

#[test]
fn test_uptime_container_with_pretty() {
    let output = Command::new(uptime_bin())
        .arg("-c")
        .arg("-p")
        .output()
        .expect("Failed to execute uptime -c -p");
    
    assert!(output.status.success());
}

// ========== 输出格式验证测试 ==========

#[test]
fn test_uptime_output_has_newline() {
    let output = Command::new(uptime_bin())
        .output()
        .expect("Failed to execute uptime");
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.ends_with('\n'));
}

#[test]
fn test_uptime_raw_output_format() {
    let output = Command::new(uptime_bin())
        .arg("-r")
        .output()
        .expect("Failed to execute uptime -r");
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parts: Vec<&str> = stdout.trim().split_whitespace().collect();
    
    // 验证 raw 格式：epoch uptime users load1 load5 load15
    assert_eq!(parts.len(), 6);
    
    // 第一个应该是 epoch（整数）
    assert!(parts[0].parse::<i64>().is_ok());
    
    // 第二个应该是 uptime（浮点数）
    assert!(parts[1].parse::<f64>().is_ok());
    
    // 第三个应该是 users（整数）
    assert!(parts[2].parse::<u32>().is_ok());
    
    // 后三个应该是负载（浮点数）
    assert!(parts[3].parse::<f64>().is_ok());
    assert!(parts[4].parse::<f64>().is_ok());
    assert!(parts[5].parse::<f64>().is_ok());
}

#[test]
fn test_uptime_since_output_format() {
    let output = Command::new(uptime_bin())
        .arg("-s")
        .output()
        .expect("Failed to execute uptime -s");
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    let trimmed = stdout.trim();
    
    // 格式应该是 YYYY-MM-DD HH:MM:SS
    assert_eq!(trimmed.len(), 19);
    assert_eq!(trimmed.chars().nth(4), Some('-'));
    assert_eq!(trimmed.chars().nth(7), Some('-'));
    assert_eq!(trimmed.chars().nth(10), Some(' '));
    assert_eq!(trimmed.chars().nth(13), Some(':'));
    assert_eq!(trimmed.chars().nth(16), Some(':'));
}

// ========== 性能和稳定性测试 ==========

#[test]
fn test_uptime_multiple_executions() {
    for _ in 0..5 {
        let output = Command::new(uptime_bin())
            .output()
            .expect("Failed to execute uptime");
        
        assert!(output.status.success());
    }
}

#[test]
fn test_uptime_execution_time() {
    use std::time::Instant;
    
    let start = Instant::now();
    let output = Command::new(uptime_bin())
        .output()
        .expect("Failed to execute uptime");
    let duration = start.elapsed();
    
    assert!(output.status.success());
    // 执行时间应该少于 1 秒
    assert!(duration.as_secs() < 1);
}

#[test]
fn test_uptime_different_modes_consistency() {
    // 测试不同模式的输出都是一致的
    let default_output = Command::new(uptime_bin())
        .output()
        .expect("Failed to execute uptime");
    
    let pretty_output = Command::new(uptime_bin())
        .arg("-p")
        .output()
        .expect("Failed to execute uptime -p");
    
    let raw_output = Command::new(uptime_bin())
        .arg("-r")
        .output()
        .expect("Failed to execute uptime -r");
    
    let since_output = Command::new(uptime_bin())
        .arg("-s")
        .output()
        .expect("Failed to execute uptime -s");
    
    // 所有模式都应该成功执行
    assert!(default_output.status.success());
    assert!(pretty_output.status.success());
    assert!(raw_output.status.success());
    assert!(since_output.status.success());
}

// ========== 边界值测试 ==========

#[test]
fn test_uptime_no_stderr_on_success() {
    let output = Command::new(uptime_bin())
        .output()
        .expect("Failed to execute uptime");
    
    assert!(output.status.success());
    // 成功时不应该有 stderr 输出
    assert!(output.stderr.is_empty());
}

#[test]
fn test_uptime_stdout_not_empty() {
    let output = Command::new(uptime_bin())
        .output()
        .expect("Failed to execute uptime");
    
    assert!(output.status.success());
    assert!(!output.stdout.is_empty());
}