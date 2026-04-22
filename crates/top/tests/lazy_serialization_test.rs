//! 惰性序列化优化测试
//!
//! 验证默认文本模式不构建AI-Ready数据结构,
//! 仅在显式指定--json或--yaml时才进行序列化。

use std::process::Command;

/// 测试默认批处理模式不触发序列化
///
/// 验证: 当不指定--json或--yaml时,top命令应该使用传统文本输出路径,
/// 不构建任何AI-Ready数据结构或调用序列化相关代码。
#[test]
fn test_default_batch_mode_no_serialization() {
    // 运行top命令,批处理模式,不指定结构化输出参数
    let output = Command::new("cargo")
        .args(&["run", "--bin", "top", "--", "-b", "-n", "1"])
        .output()
        .expect("Failed to execute top");

    // 验证命令成功执行
    assert!(output.status.success(), "top command should succeed");

    // 验证输出是文本格式,不是JSON或YAML
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // 文本输出应该包含top特征信息
    assert!(
        stdout.contains("top -") || stdout.contains("Tasks:") || stdout.contains("PID"),
        "Output should be text format with top headers"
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
/// 验证: 当指定--json时,top命令应该构建AI-Ready数据结构并序列化为JSON。
#[test]
fn test_json_mode_triggers_serialization() {
    // 运行top命令,指定--json参数(需要批处理模式)
    let output = Command::new("cargo")
        .args(&["run", "--bin", "top", "--", "-b", "-n", "1", "--json"])
        .output()
        .expect("Failed to execute top");

    // 验证命令成功执行
    assert!(output.status.success(), "top --json command should succeed");

    // 验证输出是JSON格式
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // JSON输出现在是一个包含 schema, metadata, data 的对象
    // 而且字段顺序应该是 schema -> metadata -> data
    assert!(
        stdout.trim().starts_with("{") && stdout.trim().ends_with("}"),
        "JSON output should be an object"
    );
    
    // 验证顺序
    let schema_idx = stdout.find("\"schema\"").unwrap_or(usize::MAX);
    let metadata_idx = stdout.find("\"metadata\"").unwrap_or(usize::MAX);
    let data_idx = stdout.find("\"data\"").unwrap_or(usize::MAX);
    
    assert!(schema_idx < metadata_idx, "Schema should appear before metadata");
    assert!(metadata_idx < data_idx, "Metadata should appear before data");

    // 验证输出可以被解析为有效的JSON
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(
        parsed.is_ok(),
        "Output should be valid JSON: {:?}",
        parsed.err()
    );

    if let Ok(value) = parsed {
        assert!(value.get("schema").is_some(), "Should contain schema");
        assert!(value.get("metadata").is_some(), "Should contain metadata");
        assert!(value.get("data").is_some(), "Should contain data");
        let data = &value["data"];
        assert!(data.is_object(), "Data should be an object");
        assert!(data.get("headers").is_some(), "Data should contain headers");
        assert!(data.get("rows").is_some(), "Data should contain rows");
        assert!(data["headers"].is_array(), "Headers should be an array");
        assert!(data["rows"].is_array(), "Rows should be an array");
    }
}

/// 测试YAML模式触发序列化
///
/// 验证: 当指定--yaml时,top命令应该构建AI-Ready数据结构并序列化为YAML。
#[test]
#[ignore] // YAML is currently disabled to save binary size
fn ignore_test_yaml_mode_triggers_serialization() {
    // 运行top命令,指定--yaml参数(需要批处理模式)
    let output = Command::new("cargo")
        .args(&["run", "--bin", "top", "--", "-b", "-n", "1", "--yaml"])
        .output()
        .expect("Failed to execute top");

    // 验证命令成功执行
    assert!(output.status.success(), "top --yaml command should succeed");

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

/// 测试交互模式不支持结构化输出
///
/// 验证: 当在交互模式下指定--json或--yaml时,应该返回错误。
#[test]
fn test_interactive_mode_rejects_structured_output() {
    // 尝试在交互模式下使用--json(不指定-b)
    let output = Command::new("cargo")
        .args(&["run", "--bin", "top", "--", "--json"])
        .output()
        .expect("Failed to execute top");

    // 验证命令失败
    assert!(
        !output.status.success(),
        "top --json without -b should fail"
    );

    // 验证错误信息
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("batch mode") || stderr.contains("-b"),
        "Error message should mention batch mode requirement"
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
            .args(&["run", "--bin", "top", "--", "-b", "-n", "1"])
            .output()
            .expect("Failed to execute top");
        assert!(output.status.success());
    }
    let text_duration = start.elapsed();

    // 测试JSON模式
    let start = Instant::now();
    for _ in 0..10 {
        let output = Command::new("cargo")
            .args(&["run", "--bin", "top", "--", "-b", "-n", "1", "--json"])
            .output()
            .expect("Failed to execute top");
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
