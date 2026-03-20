//! 集成测试: 验证部分字段容错机制
//!
//! 本测试验证Requirements 4.6和7.3:
//! - 当采集失败或部分字段不可用时,系统应在元数据中标记异常状态
//! - 部分字段不可用时,系统应使用默认值或在metadata中标记,而非整体失败

use libproc::schema::{collect_system_metadata, CollectionMetadata, SystemMetadata};
use serde_json;

#[test]
fn test_system_metadata_always_returns_valid_structure() {
    // 验证collect_system_metadata总是返回有效的SystemMetadata
    // 即使某些字段采集失败,也不应该panic或返回Error
    let metadata = collect_system_metadata();
    
    // 所有必需字段都应该有值
    assert!(!metadata.hostname.is_empty(), "hostname should never be empty");
    assert!(!metadata.kernel_version.is_empty(), "kernel_version should never be empty");
    assert!(!metadata.architecture.is_empty(), "architecture should never be empty");
    
    // 验证command_args被正确填充
    assert!(!metadata.collection_metadata.command_args.is_empty());
}

#[test]
fn test_metadata_serialization_with_anomalies() {
    // 验证包含anomalies的metadata可以正确序列化
    let metadata = SystemMetadata {
        hostname: "test-host".to_string(),
        kernel_version: "5.15.0".to_string(),
        architecture: "x86_64".to_string(),
        collection_metadata: CollectionMetadata {
            command_args: vec!["test".to_string()],
            collection_duration_ms: 10,
            anomalies: Some(vec![
                "Failed to get hostname: Permission denied".to_string(),
                "Failed to get kernel version: File not found".to_string(),
            ]),
        },
    };
    
    // 序列化应该成功
    let json = serde_json::to_string_pretty(&metadata).unwrap();
    
    // 验证JSON包含所有字段
    assert!(json.contains("hostname"));
    assert!(json.contains("kernel_version"));
    assert!(json.contains("architecture"));
    assert!(json.contains("anomalies"));
    
    // 验证anomalies数组包含错误信息
    assert!(json.contains("Permission denied"));
    assert!(json.contains("File not found"));
    
    // 验证可以反序列化
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(parsed["collection_metadata"]["anomalies"].is_array());
    assert_eq!(parsed["collection_metadata"]["anomalies"].as_array().unwrap().len(), 2);
}

#[test]
fn test_metadata_serialization_without_anomalies() {
    // 验证没有anomalies时,该字段不出现在JSON中
    let metadata = SystemMetadata {
        hostname: "test-host".to_string(),
        kernel_version: "5.15.0".to_string(),
        architecture: "x86_64".to_string(),
        collection_metadata: CollectionMetadata {
            command_args: vec!["test".to_string()],
            collection_duration_ms: 10,
            anomalies: None,
        },
    };
    
    // 序列化应该成功
    let json = serde_json::to_string(&metadata).unwrap();
    
    // anomalies字段不应该出现在JSON中
    assert!(!json.contains("anomalies"), "anomalies field should be skipped when None");
}

#[test]
fn test_partial_failure_does_not_prevent_serialization() {
    // 验证即使某些字段使用默认值,整个结构仍然可以序列化
    let metadata = SystemMetadata {
        hostname: "unknown".to_string(), // 模拟hostname采集失败
        kernel_version: "unknown".to_string(), // 模拟kernel_version采集失败
        architecture: "x86_64".to_string(),
        collection_metadata: CollectionMetadata {
            command_args: vec!["test".to_string()],
            collection_duration_ms: 10,
            anomalies: Some(vec![
                "Failed to get hostname: No such file or directory".to_string(),
                "Failed to get kernel version: No such file or directory".to_string(),
            ]),
        },
    };
    
    // 序列化应该成功
    let json_result = serde_json::to_string_pretty(&metadata);
    assert!(json_result.is_ok(), "Serialization should succeed even with default values");
    
    let json = json_result.unwrap();
    
    // 验证JSON结构完整
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["hostname"].as_str().unwrap(), "unknown");
    assert_eq!(parsed["kernel_version"].as_str().unwrap(), "unknown");
    assert_eq!(parsed["architecture"].as_str().unwrap(), "x86_64");
    
    // 验证anomalies记录了失败信息
    assert!(parsed["collection_metadata"]["anomalies"].is_array());
    let anomalies = parsed["collection_metadata"]["anomalies"].as_array().unwrap();
    assert_eq!(anomalies.len(), 2);
}

#[test]
fn test_real_system_metadata_collection() {
    // 在真实系统上测试metadata采集
    let metadata = collect_system_metadata();
    
    // 在正常系统上,hostname和kernel_version应该不是"unknown"
    // 但如果是"unknown",应该有anomalies记录
    if metadata.hostname == "unknown" {
        assert!(
            metadata.collection_metadata.anomalies.is_some(),
            "If hostname is 'unknown', anomalies should be present"
        );
        let anomalies = metadata.collection_metadata.anomalies.as_ref().unwrap();
        assert!(
            anomalies.iter().any(|a| a.contains("hostname")),
            "Anomalies should mention hostname failure"
        );
    }
    
    if metadata.kernel_version == "unknown" {
        assert!(
            metadata.collection_metadata.anomalies.is_some(),
            "If kernel_version is 'unknown', anomalies should be present"
        );
        let anomalies = metadata.collection_metadata.anomalies.as_ref().unwrap();
        assert!(
            anomalies.iter().any(|a| a.contains("kernel version")),
            "Anomalies should mention kernel version failure"
        );
    }
    
    // architecture永远不应该是"unknown"(来自编译时常量)
    assert_ne!(metadata.architecture, "unknown");
    
    // 验证可以序列化
    let json_result = serde_json::to_string(&metadata);
    assert!(json_result.is_ok(), "Real metadata should be serializable");
}

#[test]
fn test_anomalies_field_structure() {
    // 验证anomalies字段的结构符合规范
    let metadata = CollectionMetadata {
        command_args: vec!["ps".to_string(), "--json".to_string()],
        collection_duration_ms: 15,
        anomalies: Some(vec![
            "Failed to get hostname: Permission denied".to_string(),
            "Failed to read /proc/version: No such file or directory".to_string(),
        ]),
    };
    
    let json = serde_json::to_string_pretty(&metadata).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    
    // 验证anomalies是字符串数组
    assert!(parsed["anomalies"].is_array());
    let anomalies = parsed["anomalies"].as_array().unwrap();
    assert_eq!(anomalies.len(), 2);
    
    // 验证每个anomaly都是字符串
    for anomaly in anomalies {
        assert!(anomaly.is_string());
        let msg = anomaly.as_str().unwrap();
        assert!(!msg.is_empty());
        // 验证错误信息格式: "Failed to ... : ..."
        assert!(msg.contains("Failed to") || msg.contains("Error"));
    }
}
