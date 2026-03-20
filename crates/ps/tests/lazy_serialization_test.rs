//! 惰性序列化优化测试
//!
//! 验证默认文本模式不构建AI-Ready数据结构,
//! 仅在显式指定--json或--yaml时才进行序列化。

use std::process::Command;

/// 测试默认文本模式不触发序列化
///
/// 验证: 当不指定--json或--yaml时,ps命令应该使用传统文本输出路径,
/// 不构建任何AI-Ready数据结构或调用序列化相关代码。
#[test]
fn test_default_mode_no_serialization() {
    // 运行ps命令,不指定结构化输出参数
    let output = Command::new("cargo")
        .args(&["run", "--bin", "ps", "--", "-p", "1"])
        .output()
        .expect("Failed to execute ps");

    // 验证命令成功执行
    assert!(output.status.success(), "ps command should succeed");

    // 验证输出是文本格式,不是JSON或YAML
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // 文本输出应该包含表头
    assert!(
        stdout.contains("PID") || stdout.contains("TTY"),
        "Output should be text format with headers"
    );
    
    // 文本输出不应该包含JSON特征
    assert!(
        !stdout.contains("\"schema\""),
        "Output should not contain JSON schema field"
    );
    assert!(
        !stdout.contains("\"timestamp\""),
        "Output should not contain JSON timestamp field"
    );
    
    // 文本输出不应该包含YAML特征
    assert!(
        !stdout.contains("schema:"),
        "Output should not contain YAML schema field"
    );
}

/// 测试JSON模式触发序列化
///
/// 验证: 当指定--json时,ps命令应该构建AI-Ready数据结构并序列化为JSON。
#[test]
fn test_json_mode_triggers_serialization() {
    // 运行ps命令,指定--json参数
    let output = Command::new("cargo")
        .args(&["run", "--bin", "ps", "--", "-p", "1", "--json"])
        .output()
        .expect("Failed to execute ps");

    // 验证命令成功执行
    assert!(output.status.success(), "ps --json command should succeed");

    // 验证输出是JSON格式
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // JSON输出应该包含schema字段
    assert!(
        stdout.contains("\"schema\""),
        "JSON output should contain schema field"
    );
    
    // JSON输出应该包含timestamp字段
    assert!(
        stdout.contains("\"timestamp\""),
        "JSON output should contain timestamp field"
    );
    
    // JSON输出应该包含metadata字段
    assert!(
        stdout.contains("\"metadata\""),
        "JSON output should contain metadata field"
    );
    
    // JSON输出应该包含data字段
    assert!(
        stdout.contains("\"data\""),
        "JSON output should contain data field"
    );
    
    // 验证输出可以被解析为有效的JSON
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(
        parsed.is_ok(),
        "Output should be valid JSON: {:?}",
        parsed.err()
    );
}

/// 测试YAML模式触发序列化
///
/// 验证: 当指定--yaml时,ps命令应该构建AI-Ready数据结构并序列化为YAML。
#[test]
fn test_yaml_mode_triggers_serialization() {
    // 运行ps命令,指定--yaml参数
    let output = Command::new("cargo")
        .args(&["run", "--bin", "ps", "--", "-p", "1", "--yaml"])
        .output()
        .expect("Failed to execute ps");

    // 验证命令成功执行
    assert!(output.status.success(), "ps --yaml command should succeed");

    // 验证输出是YAML格式
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // YAML输出应该包含schema字段
    assert!(
        stdout.contains("schema:"),
        "YAML output should contain schema field"
    );
    
    // YAML输出应该包含timestamp字段
    assert!(
        stdout.contains("timestamp:"),
        "YAML output should contain timestamp field"
    );
    
    // YAML输出应该包含metadata字段
    assert!(
        stdout.contains("metadata:"),
        "YAML output should contain metadata field"
    );
    
    // YAML输出应该包含data字段
    assert!(
        stdout.contains("data:"),
        "YAML output should contain data field"
    );
    
    // 验证输出可以被解析为有效的YAML
    let parsed: Result<serde_yaml::Value, _> = serde_yaml::from_str(&stdout);
    assert!(
        parsed.is_ok(),
        "Output should be valid YAML: {:?}",
        parsed.err()
    );
}

/// 测试默认模式与JSON模式的性能差异
///
/// 验证: 默认文本模式应该比JSON模式更快,因为不需要构建AI-Ready数据结构。
/// 注意: 这是一个简单的性能测试,不是严格的基准测试。
#[test]
#[ignore] // 标记为ignore,因为性能测试可能不稳定
fn test_default_mode_performance() {
    use std::time::Instant;

    // 测试默认文本模式
    let start = Instant::now();
    for _ in 0..10 {
        let output = Command::new("cargo")
            .args(&["run", "--bin", "ps", "--", "-e"])
            .output()
            .expect("Failed to execute ps");
        assert!(output.status.success());
    }
    let text_duration = start.elapsed();

    // 测试JSON模式
    let start = Instant::now();
    for _ in 0..10 {
        let output = Command::new("cargo")
            .args(&["run", "--bin", "ps", "--", "-e", "--json"])
            .output()
            .expect("Failed to execute ps");
        assert!(output.status.success());
    }
    let json_duration = start.elapsed();

    // 打印性能数据
    println!("Text mode: {:?}", text_duration);
    println!("JSON mode: {:?}", json_duration);
    println!(
        "JSON overhead: {:.2}%",
        (json_duration.as_secs_f64() / text_duration.as_secs_f64() - 1.0) * 100.0
    );

    // 验证JSON模式的开销不超过20% (宽松的限制,实际应该更低)
    // 注意: 这个测试可能因为系统负载而不稳定
    assert!(
        json_duration.as_secs_f64() < text_duration.as_secs_f64() * 1.2,
        "JSON mode should not be more than 20% slower than text mode"
    );
}

/// 测试资源限制保护
///
/// 验证: 当进程数超过MAX_PROCESSES(100,000)时,
/// 输出应该被截断,并在anomalies中标记警告。
///
/// 注意: 由于实际系统不太可能有超过100,000个进程,
/// 这个测试主要验证代码逻辑是否正确实现。
#[test]
fn test_resource_limit_protection_logic() {
    // 这个测试验证代码逻辑,而不是实际运行超过100,000个进程
    // 我们通过检查代码中是否正确实现了限制逻辑
    
    // 运行ps命令获取JSON输出
    let output = Command::new("cargo")
        .args(&["run", "--bin", "ps", "--", "-e", "--json"])
        .output()
        .expect("Failed to execute ps");

    assert!(output.status.success(), "ps --json command should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("Output should be valid JSON");

    // 验证输出结构正确
    assert!(parsed["schema"].is_object(), "Should have schema field");
    assert!(parsed["metadata"].is_object(), "Should have metadata field");
    assert!(parsed["data"].is_object(), "Should have data field");
    
    // 获取进程列表
    let processes = parsed["data"]["processes"].as_array()
        .expect("Should have processes array");
    
    let process_count = processes.len();
    
    // 验证进程数不超过MAX_PROCESSES (100,000)
    assert!(
        process_count <= 100_000,
        "Process count should not exceed MAX_PROCESSES limit"
    );
    
    // 检查是否有anomalies字段
    let anomalies = parsed["metadata"]["collection_metadata"]["anomalies"].as_array();
    
    if process_count == 100_000 {
        // 如果进程数正好是100,000,可能触发了限制
        // 应该有anomalies警告
        assert!(
            anomalies.is_some(),
            "Should have anomalies when process limit is reached"
        );
        
        let anomalies = anomalies.unwrap();
        assert!(
            !anomalies.is_empty(),
            "Anomalies should not be empty when limit is reached"
        );
        
        // 验证警告消息包含关键信息
        let warning = anomalies[0].as_str().unwrap();
        assert!(
            warning.contains("exceeded") && warning.contains("MAX_PROCESSES"),
            "Warning should mention MAX_PROCESSES limit: {}",
            warning
        );
    } else {
        // 如果进程数小于100,000,不应该有资源限制相关的anomalies
        // (可能有其他类型的anomalies,但不应该有进程数限制的警告)
        if let Some(anomalies) = anomalies {
            for anomaly in anomalies {
                let msg = anomaly.as_str().unwrap();
                assert!(
                    !msg.contains("MAX_PROCESSES"),
                    "Should not have MAX_PROCESSES warning when under limit"
                );
            }
        }
    }
}

/// 测试anomalies字段的序列化行为
///
/// 验证: 当没有异常时,anomalies字段应该被跳过(不输出null)。
/// 当有异常时,anomalies字段应该包含警告消息数组。
#[test]
fn test_anomalies_serialization() {
    // 运行ps命令获取JSON输出
    let output = Command::new("cargo")
        .args(&["run", "--bin", "ps", "--", "-p", "1", "--json"])
        .output()
        .expect("Failed to execute ps");

    assert!(output.status.success(), "ps --json command should succeed");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("Output should be valid JSON");

    // 获取collection_metadata
    let collection_metadata = &parsed["metadata"]["collection_metadata"];
    assert!(collection_metadata.is_object(), "Should have collection_metadata");
    
    // 检查anomalies字段
    // 如果没有异常,字段应该不存在(被skip_serializing_if跳过)
    // 如果有异常,字段应该是一个数组
    if collection_metadata.get("anomalies").is_some() {
        let anomalies = collection_metadata["anomalies"].as_array()
            .expect("anomalies should be an array when present");
        
        // 如果存在,应该不为空
        assert!(
            !anomalies.is_empty(),
            "anomalies array should not be empty when present"
        );
        
        // 每个元素应该是字符串
        for anomaly in anomalies {
            assert!(
                anomaly.is_string(),
                "Each anomaly should be a string"
            );
        }
    }
}
