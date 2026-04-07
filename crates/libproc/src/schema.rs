#![cfg(feature = "json")]
//! AI-Ready数据标准化 - Schema基础设施
//!
//! 本模块提供统一的数据Schema定义和序列化接口,为所有工具的结构化输出提供基础支持。
//!
//! # 核心概念
//!
//! - **DataSchema Trait**: 所有可序列化的数据结构必须实现此trait
//! - **Output<T>**: 统一的顶层输出结构,包含schema、timestamp、metadata和data
//! - **SystemMetadata**: 系统元数据,包含hostname、kernel_version、architecture等
//! - **CollectionMetadata**: 采集元数据,包含命令参数、采集耗时和异常标记
//!
//! # 使用示例
//!
//! ```rust,no_run
//! use libproc::schema::{DataSchema, Output, collect_system_metadata};
//! use serde::Serialize;
//!
//! #[derive(Serialize)]
//! struct MyData {
//!     value: i32,
//! }
//!
//! impl DataSchema for MyData {
//!     fn schema_name() -> &'static str {
//!         "my_data"
//!     }
//!     
//!     fn schema_version() -> &'static str {
//!         "1.0.0"
//!     }
//!     
//!     fn schema_definition() -> serde_json::Value {
//!         serde_json::json!({
//!             "name": "my_data",
//!             "version": "1.0.0",
//!             "fields": {
//!                 "value": {"type": "integer"}
//!             }
//!         })
//!     }
//! }
//! ```

use serde::Serialize;

/// Schema版本管理常量
///
/// 定义所有AI-Ready输出的统一Schema版本号。
/// 版本变更规则遵循语义化版本(SemVer):
/// - Major版本: 不兼容的变更(删除字段、改变字段含义、改变字段类型)
/// - Minor版本: 向后兼容的新增(新增可选字段)
/// - Patch版本: 向后兼容的修复(文档更新、内部优化)
pub mod version {
    /// 进程信息Schema版本
    pub const PROCESS_INFO_VERSION: &str = "1.0.0";
    
    /// 进程列表Schema版本
    pub const PROCESS_LIST_VERSION: &str = "1.0.0";
    
    /// 获取所有Schema版本信息
    ///
    /// 返回包含所有Schema名称和版本的映射表,用于版本查询和兼容性检查。
    pub fn all_versions() -> Vec<(&'static str, &'static str)> {
        vec![
            ("process_info", PROCESS_INFO_VERSION),
            ("process_list", PROCESS_LIST_VERSION),
        ]
    }
    
    /// 验证版本号格式是否符合SemVer规范
    ///
    /// # 参数
    ///
    /// - `version`: 待验证的版本号字符串
    ///
    /// # 返回值
    ///
    /// 如果版本号符合SemVer格式(如"1.0.0"),返回true;否则返回false。
    pub fn is_valid_semver(version: &str) -> bool {
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() != 3 {
            return false;
        }
        
        parts.iter().all(|part| part.parse::<u32>().is_ok())
    }
}

/// 统一数据Schema Trait
///
/// 所有可序列化的数据结构必须实现此Trait,以提供Schema元数据和定义。
pub trait DataSchema: Serialize {
    /// 获取Schema名称
    ///
    /// 返回该数据结构的唯一标识符,如"process_info"、"memory_info"等。
    fn schema_name() -> &'static str;
    
    /// 获取Schema版本 (SemVer格式)
    ///
    /// 返回语义化版本号,如"1.0.0"。版本变更规则:
    /// - Major版本: 不兼容的变更(删除字段、改变字段含义)
    /// - Minor版本: 向后兼容的新增(新增可选字段)
    /// - Patch版本: 向后兼容的修复(文档更新、内部优化)
    fn schema_version() -> &'static str;
    
    /// 获取Schema定义 (用于--schema-version查询)
    ///
    /// 返回完整的JSON Schema定义,包含字段名、类型、单位和描述。
    fn schema_definition() -> serde_json::Value;
}

/// 顶层输出结构
///
/// 所有工具的结构化输出都遵循此格式,确保跨工具一致性。
///
/// # 字段说明
///
/// - `schema`: Schema元数据,包含名称和版本
/// - `timestamp`: 采集时间戳(UTC, RFC3339格式)
/// - `metadata`: 系统元数据,包含主机信息和采集元数据
/// - `data`: 实际数据,类型由泛型参数T指定
#[derive(Serialize)]
pub struct Output<T: DataSchema> {
    /// Schema元数据
    pub schema: SchemaMetadata,
    
    /// 采集时间戳 (UTC, RFC3339格式)
    pub timestamp: String,
    
    /// 系统元数据
    pub metadata: SystemMetadata,
    
    /// 实际数据
    pub data: T,
}

/// Schema元数据
///
/// 包含Schema的名称和版本信息,用于数据契约管理。
#[derive(Serialize)]
pub struct SchemaMetadata {
    /// Schema名称 (如 "process_list", "memory_info")
    pub name: String,
    
    /// Schema版本 (SemVer, 如 "1.0.0")
    pub version: String,
}

/// 系统元数据
///
/// 包含数据来源主机的标识信息和采集元数据。
#[derive(Serialize)]
pub struct SystemMetadata {
    /// 主机名
    pub hostname: String,
    
    /// 内核版本
    pub kernel_version: String,
    
    /// CPU架构 (如 "x86_64")
    pub architecture: String,
    
    /// 采集元数据
    pub collection_metadata: CollectionMetadata,
}

/// 采集元数据
///
/// 记录数据采集的上下文信息,包括命令参数、耗时和异常标记。
#[derive(Serialize)]
pub struct CollectionMetadata {
    /// 命令行参数
    pub command_args: Vec<String>,
    
    /// 采集耗时 (毫秒)
    pub collection_duration_ms: u64,
    
    /// 异常标记 (如果有)
    ///
    /// 当部分字段采集失败或出现异常时,在此记录详细信息。
    /// 使用skip_serializing_if避免在无异常时输出null。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anomalies: Option<Vec<String>>,
}

/// 采集系统元数据
///
/// 自动采集hostname、kernel_version和architecture信息。
/// 如果采集失败,使用默认值并在anomalies中标记。
///
/// # 返回值
///
/// 返回填充好的SystemMetadata结构,collection_metadata需要调用者填充。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::schema::collect_system_metadata;
///
/// let mut metadata = collect_system_metadata();
/// metadata.collection_metadata.collection_duration_ms = 15;
/// println!("Hostname: {}", metadata.hostname);
/// ```
pub fn collect_system_metadata() -> SystemMetadata {
    let mut anomalies = Vec::new();
    
    let hostname = get_hostname().unwrap_or_else(|e| {
        anomalies.push(format!("Failed to get hostname: {}", e));
        "unknown".to_string()
    });
    
    let kernel_version = get_kernel_version().unwrap_or_else(|e| {
        anomalies.push(format!("Failed to get kernel version: {}", e));
        "unknown".to_string()
    });
    
    let architecture = get_architecture();
    
    SystemMetadata {
        hostname,
        kernel_version,
        architecture,
        collection_metadata: CollectionMetadata {
            command_args: std::env::args().collect(),
            collection_duration_ms: 0, // 由调用者填充
            anomalies: if anomalies.is_empty() {
                None
            } else {
                Some(anomalies)
            },
        },
    }
}

/// 获取主机名
///
/// 从/proc/sys/kernel/hostname读取主机名。
fn get_hostname() -> Result<String, std::io::Error> {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
}

/// 获取内核版本
///
/// 从/proc/version读取内核版本信息,提取版本号部分。
fn get_kernel_version() -> Result<String, std::io::Error> {
    let version_str = std::fs::read_to_string("/proc/version")?;
    
    // 提取版本号 (通常是第三个字段)
    // 例如: "Linux version 5.15.0-91-generic ..."
    Ok(version_str
        .split_whitespace()
        .nth(2)
        .unwrap_or("unknown")
        .to_string())
}

/// 获取CPU架构
///
/// 使用Rust标准库的ARCH常量获取编译目标架构。
fn get_architecture() -> String {
    std::env::consts::ARCH.to_string()
}

/// 进程列表包装器
///
/// 用于为Vec<ProcessInfo>实现DataSchema trait,使其可以作为Output<T>的数据类型。
#[derive(Serialize)]
pub struct ProcessList {
    /// 进程列表
    pub processes: Vec<crate::process::ProcessInfo>,
}

impl DataSchema for ProcessList {
    fn schema_name() -> &'static str {
        "process_list"
    }
    
    fn schema_version() -> &'static str {
        version::PROCESS_LIST_VERSION
    }
    
    fn schema_definition() -> serde_json::Value {
        serde_json::json!({
            "name": "process_list",
            "version": version::PROCESS_LIST_VERSION,
            "description": "List of processes in AI-Ready format",
            "fields": {
                "processes": {
                    "type": "array",
                    "items": crate::process::ProcessInfo::schema_definition()
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_system_metadata() {
        let metadata = collect_system_metadata();
        
        // 验证字段非空
        assert!(!metadata.hostname.is_empty());
        assert!(!metadata.kernel_version.is_empty());
        assert!(!metadata.architecture.is_empty());
        
        // 验证command_args包含当前程序名
        assert!(!metadata.collection_metadata.command_args.is_empty());
    }
    
    #[test]
    fn test_get_architecture() {
        let arch = get_architecture();
        assert!(!arch.is_empty());
        // 常见架构: x86_64, aarch64, etc.
        assert!(arch.len() > 0);
    }
    
    #[test]
    fn test_schema_metadata_serialization() {
        let schema = SchemaMetadata {
            name: "test_schema".to_string(),
            version: "1.0.0".to_string(),
        };
        
        let json = serde_json::to_string(&schema).unwrap();
        assert!(json.contains("test_schema"));
        assert!(json.contains("1.0.0"));
    }
    
    #[test]
    fn test_collection_metadata_skip_none_anomalies() {
        let metadata = CollectionMetadata {
            command_args: vec!["test".to_string()],
            collection_duration_ms: 10,
            anomalies: None,
        };
        
        let json = serde_json::to_string(&metadata).unwrap();
        // anomalies字段应该被跳过,不出现在JSON中
        assert!(!json.contains("anomalies"));
    }
    
    #[test]
    fn test_collection_metadata_with_anomalies() {
        let metadata = CollectionMetadata {
            command_args: vec!["test".to_string()],
            collection_duration_ms: 10,
            anomalies: Some(vec!["test error".to_string()]),
        };
        
        let json = serde_json::to_string(&metadata).unwrap();
        // anomalies字段应该出现在JSON中
        assert!(json.contains("anomalies"));
        assert!(json.contains("test error"));
    }
    
    #[test]
    fn test_fault_tolerance_hostname_failure() {
        // 测试hostname采集失败时的容错机制
        // 即使无法读取hostname,函数也应该返回有效的SystemMetadata
        let metadata = collect_system_metadata();
        
        // hostname应该有值(要么是真实值,要么是"unknown")
        assert!(!metadata.hostname.is_empty());
        
        // 如果hostname是"unknown",应该在anomalies中有记录
        if metadata.hostname == "unknown" {
            assert!(metadata.collection_metadata.anomalies.is_some());
            let anomalies = metadata.collection_metadata.anomalies.as_ref().unwrap();
            assert!(anomalies.iter().any(|a| a.contains("hostname")));
        }
    }
    
    #[test]
    fn test_fault_tolerance_kernel_version_failure() {
        // 测试kernel_version采集失败时的容错机制
        let metadata = collect_system_metadata();
        
        // kernel_version应该有值(要么是真实值,要么是"unknown")
        assert!(!metadata.kernel_version.is_empty());
        
        // 如果kernel_version是"unknown",应该在anomalies中有记录
        if metadata.kernel_version == "unknown" {
            assert!(metadata.collection_metadata.anomalies.is_some());
            let anomalies = metadata.collection_metadata.anomalies.as_ref().unwrap();
            assert!(anomalies.iter().any(|a| a.contains("kernel version")));
        }
    }
    
    #[test]
    fn test_partial_field_failure_does_not_prevent_output() {
        // 验证部分字段失败不会导致整体失败
        // collect_system_metadata应该总是返回有效的SystemMetadata
        let metadata = collect_system_metadata();
        
        // 所有必需字段都应该有值
        assert!(!metadata.hostname.is_empty());
        assert!(!metadata.kernel_version.is_empty());
        assert!(!metadata.architecture.is_empty());
        
        // architecture永远不会失败(来自编译时常量)
        assert_ne!(metadata.architecture, "unknown");
        
        // 验证结构可以被序列化
        let json = serde_json::to_string(&metadata).unwrap();
        assert!(json.contains("hostname"));
        assert!(json.contains("kernel_version"));
        assert!(json.contains("architecture"));
    }
    
    #[test]
    fn test_anomalies_format() {
        // 测试anomalies字段的格式
        let mut anomalies = Vec::new();
        anomalies.push("Failed to get hostname: No such file or directory".to_string());
        
        let metadata = CollectionMetadata {
            command_args: vec!["test".to_string()],
            collection_duration_ms: 10,
            anomalies: Some(anomalies),
        };
        
        let json = serde_json::to_string(&metadata).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        
        // 验证anomalies是数组
        assert!(parsed["anomalies"].is_array());
        
        // 验证anomalies包含错误信息
        let anomalies_array = parsed["anomalies"].as_array().unwrap();
        assert_eq!(anomalies_array.len(), 1);
        assert!(anomalies_array[0].as_str().unwrap().contains("hostname"));
    }
    
    #[test]
    fn test_version_constants() {
        // 验证版本常量存在且格式正确
        assert_eq!(version::PROCESS_INFO_VERSION, "1.0.0");
        assert_eq!(version::PROCESS_LIST_VERSION, "1.0.0");
        
        // 验证版本号符合SemVer格式
        assert!(version::is_valid_semver(version::PROCESS_INFO_VERSION));
        assert!(version::is_valid_semver(version::PROCESS_LIST_VERSION));
    }
    
    #[test]
    fn test_all_versions() {
        // 验证all_versions返回所有Schema版本
        let versions = version::all_versions();
        assert!(versions.len() >= 2);
        
        // 验证包含process_info和process_list
        assert!(versions.iter().any(|(name, _)| *name == "process_info"));
        assert!(versions.iter().any(|(name, _)| *name == "process_list"));
        
        // 验证所有版本号都符合SemVer格式
        for (_, ver) in versions {
            assert!(version::is_valid_semver(ver));
        }
    }
    
    #[test]
    fn test_semver_validation() {
        // 测试有效的SemVer版本号
        assert!(version::is_valid_semver("1.0.0"));
        assert!(version::is_valid_semver("2.1.3"));
        assert!(version::is_valid_semver("10.20.30"));
        
        // 测试无效的版本号
        assert!(!version::is_valid_semver("1.0"));
        assert!(!version::is_valid_semver("1.0.0.0"));
        assert!(!version::is_valid_semver("v1.0.0"));
        assert!(!version::is_valid_semver("1.0.a"));
        assert!(!version::is_valid_semver(""));
    }
    
    #[test]
    fn test_process_list_uses_version_constant() {
        // 验证ProcessList使用统一的版本常量
        assert_eq!(ProcessList::schema_version(), version::PROCESS_LIST_VERSION);
        
        // 验证schema_definition中的版本号与常量一致
        let definition = ProcessList::schema_definition();
        assert_eq!(
            definition["version"].as_str().unwrap(),
            version::PROCESS_LIST_VERSION
        );
    }
}
