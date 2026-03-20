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
        "1.0.0"
    }
    
    fn schema_definition() -> serde_json::Value {
        serde_json::json!({
            "name": "process_list",
            "version": "1.0.0",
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
}
