//! 容器元数据AI-Ready输出集成测试
//!
//! 验证容器元数据在JSON输出中的正确序列化

use libproc::ProcessInfo;

#[test]
fn test_container_metadata_json_output_with_null_values() {
    // 创建一个不包含容器元数据的ProcessInfo
    let process_info = ProcessInfo {
        pid: 1234,
        ppid: 1,
        comm: "test".to_string(),
        cmdline: "test command".to_string(),
        state: "running".to_string(),
        vsize_bytes: 1024,
        rss_bytes: 512,
        cpu_ticks: 100,
        utime_ticks: 60,
        stime_ticks: 40,
        start_time: 1000,
        uid: 1000,
        gid: 1000,
        container_id: None,
        pod_name: None,
        namespace: None,
        container_runtime: None,
    };
    
    // 序列化为JSON
    let json = serde_json::to_string_pretty(&process_info).unwrap();
    println!("JSON output:\n{}", json);
    
    // 验证容器元数据字段存在且为null
    assert!(json.contains("\"container_id\": null"));
    assert!(json.contains("\"pod_name\": null"));
    assert!(json.contains("\"namespace\": null"));
    assert!(json.contains("\"container_runtime\": null"));
    
    // 解析JSON验证结构
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["container_id"], serde_json::Value::Null);
    assert_eq!(parsed["pod_name"], serde_json::Value::Null);
    assert_eq!(parsed["namespace"], serde_json::Value::Null);
    assert_eq!(parsed["container_runtime"], serde_json::Value::Null);
}

#[test]
fn test_container_metadata_json_output_with_values() {
    // 创建一个包含容器元数据的ProcessInfo
    let process_info = ProcessInfo {
        pid: 1234,
        ppid: 1,
        comm: "test".to_string(),
        cmdline: "test command".to_string(),
        state: "running".to_string(),
        vsize_bytes: 1024,
        rss_bytes: 512,
        cpu_ticks: 100,
        utime_ticks: 60,
        stime_ticks: 40,
        start_time: 1000,
        uid: 1000,
        gid: 1000,
        container_id: Some("a1b2c3d4e5f67890abcdef1234567890abcdef1234567890abcdef1234567890".to_string()),
        pod_name: Some("my-app-pod".to_string()),
        namespace: Some("production".to_string()),
        container_runtime: Some("docker".to_string()),
    };
    
    // 序列化为JSON
    let json = serde_json::to_string_pretty(&process_info).unwrap();
    println!("JSON output with container data:\n{}", json);
    
    // 验证容器元数据字段存在且有值
    assert!(json.contains("\"container_id\": \"a1b2c3d4e5f67890abcdef1234567890abcdef1234567890abcdef1234567890\""));
    assert!(json.contains("\"pod_name\": \"my-app-pod\""));
    assert!(json.contains("\"namespace\": \"production\""));
    assert!(json.contains("\"container_runtime\": \"docker\""));
    
    // 解析JSON验证结构
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["container_id"], "a1b2c3d4e5f67890abcdef1234567890abcdef1234567890abcdef1234567890");
    assert_eq!(parsed["pod_name"], "my-app-pod");
    assert_eq!(parsed["namespace"], "production");
    assert_eq!(parsed["container_runtime"], "docker");
}

#[test]
fn test_schema_version_stability() {
    // 验证Schema版本在同一版本内保持稳定
    use libproc::schema::DataSchema;
    
    let schema = ProcessInfo::schema_definition();
    let fields = &schema["fields"];
    
    // 验证容器元数据字段的类型定义稳定
    assert_eq!(fields["container_id"]["type"], "string");
    assert_eq!(fields["pod_name"]["type"], "string");
    assert_eq!(fields["namespace"]["type"], "string");
    assert_eq!(fields["container_runtime"]["type"], "string");
    
    // 验证字段为可选 (required: false)
    assert_eq!(fields["container_id"]["required"], false);
    assert_eq!(fields["pod_name"]["required"], false);
    assert_eq!(fields["namespace"]["required"], false);
    assert_eq!(fields["container_runtime"]["required"], false);
}
