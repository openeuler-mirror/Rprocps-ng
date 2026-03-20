//! 容器感知 (Container Awareness) 模块
//!
//! 该模块提供容器元数据提取功能,支持识别进程所属的容器 ID、Pod 名称和 Namespace。
//! 通过解析 /proc 文件系统实现轻量级的容器识别,不依赖容器运行时 SDK。
//!
//! # 支持的容器运行时
//!
//! - Docker
//! - containerd
//! - CRI-O
//!
//! # 使用示例
//!
//! ```rust,no_run
//! use libproc::container::{ContainerMetadata, ContainerRuntime};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 容器元数据通常通过 Process 结构体访问
//! // 这里展示数据结构的基本用法
//! let metadata = ContainerMetadata {
//!     container_id: Some("a1b2c3d4e5f6...".to_string()),
//!     container_id_short: Some("a1b2c3d4e5f6".to_string()),
//!     runtime: Some(ContainerRuntime::Docker),
//!     pod_name: Some("my-pod".to_string()),
//!     namespace: Some("default".to_string()),
//!     pod_uid: Some("12345678-1234-1234-1234-123456789abc".to_string()),
//! };
//!
//! println!("Container ID: {:?}", metadata.container_id);
//! println!("Runtime: {:?}", metadata.runtime);
//! # Ok(())
//! # }
//! ```

use serde::Serialize;
use thiserror::Error;

/// 容器元数据结构
///
/// 包含从 /proc 文件系统提取的容器相关信息,包括容器 ID、运行时类型、
/// Kubernetes Pod 信息等。所有字段均为 Option 类型,以支持部分信息不可用的场景。
///
/// # 字段说明
///
/// - `container_id`: 完整的容器 ID (通常为 64 字符十六进制字符串)
/// - `container_id_short`: 容器 ID 短格式 (前 12 字符),便于显示
/// - `runtime`: 容器运行时类型 (Docker, containerd, CRI-O 等)
/// - `pod_name`: Kubernetes Pod 名称
/// - `namespace`: Kubernetes Namespace
/// - `pod_uid`: Kubernetes Pod UID
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContainerMetadata {
    /// 容器 ID (完整的 64 字符十六进制字符串)
    pub container_id: Option<String>,

    /// 容器 ID 短格式 (前 12 字符)
    pub container_id_short: Option<String>,

    /// 容器运行时类型
    pub runtime: Option<ContainerRuntime>,

    /// Kubernetes Pod 名称
    pub pod_name: Option<String>,

    /// Kubernetes Namespace
    pub namespace: Option<String>,

    /// Pod UID
    pub pod_uid: Option<String>,
}

impl ContainerMetadata {
    /// 创建一个空的容器元数据实例
    ///
    /// 所有字段均为 None,表示进程不在容器中运行或元数据不可用。
    pub fn empty() -> Self {
        Self {
            container_id: None,
            container_id_short: None,
            runtime: None,
            pod_name: None,
            namespace: None,
            pod_uid: None,
        }
    }

    /// 从完整的容器 ID 创建元数据
    ///
    /// 自动生成短格式 ID (前 12 字符)。
    ///
    /// # 参数
    ///
    /// - `container_id`: 完整的容器 ID
    /// - `runtime`: 容器运行时类型
    pub fn from_container_id(container_id: String, runtime: ContainerRuntime) -> Self {
        let container_id_short = if container_id.len() >= 12 {
            Some(container_id[..12].to_string())
        } else {
            Some(container_id.clone())
        };

        Self {
            container_id: Some(container_id),
            container_id_short,
            runtime: Some(runtime),
            pod_name: None,
            namespace: None,
            pod_uid: None,
        }
    }

    /// 检查是否包含任何容器信息
    ///
    /// 如果至少有一个字段不为 None,则返回 true。
    pub fn has_container_info(&self) -> bool {
        self.container_id.is_some()
            || self.runtime.is_some()
            || self.pod_name.is_some()
            || self.namespace.is_some()
            || self.pod_uid.is_some()
    }
}

impl Default for ContainerMetadata {
    fn default() -> Self {
        Self::empty()
    }
}

/// 容器运行时枚举
///
/// 标识进程所属容器的运行时类型。
///
/// # 变体
///
/// - `Docker`: Docker 容器运行时
/// - `Containerd`: containerd 容器运行时 (常用于 Kubernetes)
/// - `CriO`: CRI-O 容器运行时 (Kubernetes 原生)
/// - `Unknown`: 未知或无法识别的运行时
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ContainerRuntime {
    /// Docker 容器运行时
    Docker,
    /// containerd 容器运行时
    Containerd,
    /// CRI-O 容器运行时
    CriO,
    /// 未知或无法识别的运行时
    Unknown,
}

impl ContainerRuntime {
    /// 获取运行时的字符串表示
    pub fn as_str(&self) -> &'static str {
        match self {
            ContainerRuntime::Docker => "docker",
            ContainerRuntime::Containerd => "containerd",
            ContainerRuntime::CriO => "cri-o",
            ContainerRuntime::Unknown => "unknown",
        }
    }
}

impl std::fmt::Display for ContainerRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// 容器元数据提取错误类型
///
/// 定义了容器元数据提取过程中可能发生的各种错误。
/// 使用 thiserror crate 实现错误消息格式化。
///
/// # 错误处理策略
///
/// 容器感知功能遵循"优雅降级"原则:
/// - 可恢复错误 (如文件不存在、权限不足) 应返回空元数据并记录警告
/// - 不可恢复错误 (如系统资源耗尽) 应向上传播
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::container::ExtractionError;
/// use std::io;
///
/// fn extract_metadata(pid: i32) -> Result<(), ExtractionError> {
///     // 模拟 cgroup 文件读取失败
///     Err(ExtractionError::CgroupReadError(
///         io::Error::new(io::ErrorKind::NotFound, "file not found")
///     ))
/// }
///
/// match extract_metadata(1234) {
///     Err(ExtractionError::CgroupReadError(e)) => {
///         eprintln!("Warning: Failed to read cgroup: {}", e);
///         // 返回空元数据,继续执行
///     }
///     Err(e) => {
///         eprintln!("Error: {}", e);
///     }
///     Ok(_) => {}
/// }
/// ```
#[derive(Debug, Error)]
pub enum ExtractionError {
    /// Cgroup 文件读取错误
    ///
    /// 当无法读取 /proc/[pid]/cgroup 文件时返回此错误。
    /// 常见原因:
    /// - 进程已退出 (文件不存在)
    /// - 权限不足 (非 root 用户)
    /// - 文件系统错误
    #[error("Failed to read cgroup file: {0}")]
    CgroupReadError(#[from] std::io::Error),

    /// Cgroup 内容解析错误
    ///
    /// 当 cgroup 文件内容格式异常或无法识别时返回此错误。
    /// 包含详细的错误描述信息。
    #[error("Failed to parse cgroup content: {0}")]
    CgroupParseError(String),

    /// Mountinfo 文件读取错误
    ///
    /// 当无法读取 /proc/[pid]/mountinfo 文件时返回此错误。
    /// 常见原因与 CgroupReadError 类似。
    #[error("Failed to read mountinfo file: {0}")]
    MountinfoReadError(std::io::Error),

    /// 命名空间读取错误
    ///
    /// 当无法读取 /proc/[pid]/ns/* 符号链接时返回此错误。
    /// 常见原因:
    /// - 权限不足
    /// - 进程已退出
    /// - 内核不支持某些命名空间类型
    #[error("Failed to read namespace: {0}")]
    NamespaceReadError(std::io::Error),

    /// 权限拒绝错误
    ///
    /// 当因权限不足无法访问必要的 /proc 文件时返回此错误。
    /// 建议用户使用 sudo 运行工具以获取完整信息。
    #[error("Permission denied: insufficient privileges to access container metadata. Try running with sudo.")]
    PermissionDenied,
}

impl ExtractionError {
    /// 检查错误是否为可恢复错误
    ///
    /// 可恢复错误包括:
    /// - 文件不存在 (进程已退出)
    /// - 权限不足
    /// - 格式无法识别
    ///
    /// 对于可恢复错误,调用者应返回空元数据并继续执行。
    pub fn is_recoverable(&self) -> bool {
        match self {
            ExtractionError::CgroupReadError(e) => {
                matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
                )
            }
            ExtractionError::MountinfoReadError(e) => {
                matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
                )
            }
            ExtractionError::NamespaceReadError(e) => {
                matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
                )
            }
            ExtractionError::PermissionDenied => true,
            ExtractionError::CgroupParseError(_) => true,
        }
    }

    /// 检查错误是否为权限相关错误
    pub fn is_permission_error(&self) -> bool {
        match self {
            ExtractionError::CgroupReadError(e) => {
                e.kind() == std::io::ErrorKind::PermissionDenied
            }
            ExtractionError::MountinfoReadError(e) => {
                e.kind() == std::io::ErrorKind::PermissionDenied
            }
            ExtractionError::NamespaceReadError(e) => {
                e.kind() == std::io::ErrorKind::PermissionDenied
            }
            ExtractionError::PermissionDenied => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_container_metadata_empty() {
        let metadata = ContainerMetadata::empty();
        assert_eq!(metadata.container_id, None);
        assert_eq!(metadata.container_id_short, None);
        assert_eq!(metadata.runtime, None);
        assert_eq!(metadata.pod_name, None);
        assert_eq!(metadata.namespace, None);
        assert_eq!(metadata.pod_uid, None);
        assert!(!metadata.has_container_info());
    }

    #[test]
    fn test_container_metadata_from_container_id() {
        let full_id = "a1b2c3d4e5f6789012345678901234567890123456789012345678901234abcd".to_string();
        let metadata = ContainerMetadata::from_container_id(full_id.clone(), ContainerRuntime::Docker);

        assert_eq!(metadata.container_id, Some(full_id));
        assert_eq!(metadata.container_id_short, Some("a1b2c3d4e5f6".to_string()));
        assert_eq!(metadata.runtime, Some(ContainerRuntime::Docker));
        assert!(metadata.has_container_info());
    }

    #[test]
    fn test_container_metadata_from_short_id() {
        let short_id = "abc123".to_string();
        let metadata = ContainerMetadata::from_container_id(short_id.clone(), ContainerRuntime::Containerd);

        assert_eq!(metadata.container_id, Some(short_id.clone()));
        assert_eq!(metadata.container_id_short, Some(short_id));
        assert_eq!(metadata.runtime, Some(ContainerRuntime::Containerd));
    }

    #[test]
    fn test_container_runtime_as_str() {
        assert_eq!(ContainerRuntime::Docker.as_str(), "docker");
        assert_eq!(ContainerRuntime::Containerd.as_str(), "containerd");
        assert_eq!(ContainerRuntime::CriO.as_str(), "cri-o");
        assert_eq!(ContainerRuntime::Unknown.as_str(), "unknown");
    }

    #[test]
    fn test_container_runtime_display() {
        assert_eq!(format!("{}", ContainerRuntime::Docker), "docker");
        assert_eq!(format!("{}", ContainerRuntime::Containerd), "containerd");
        assert_eq!(format!("{}", ContainerRuntime::CriO), "cri-o");
        assert_eq!(format!("{}", ContainerRuntime::Unknown), "unknown");
    }

    #[test]
    fn test_extraction_error_is_recoverable() {
        let not_found = ExtractionError::CgroupReadError(
            std::io::Error::new(std::io::ErrorKind::NotFound, "not found")
        );
        assert!(not_found.is_recoverable());

        let permission_denied = ExtractionError::PermissionDenied;
        assert!(permission_denied.is_recoverable());

        let parse_error = ExtractionError::CgroupParseError("invalid format".to_string());
        assert!(parse_error.is_recoverable());
    }

    #[test]
    fn test_extraction_error_is_permission_error() {
        let permission_denied = ExtractionError::PermissionDenied;
        assert!(permission_denied.is_permission_error());

        let io_permission = ExtractionError::CgroupReadError(
            std::io::Error::new(std::io::ErrorKind::PermissionDenied, "permission denied")
        );
        assert!(io_permission.is_permission_error());

        let not_found = ExtractionError::CgroupReadError(
            std::io::Error::new(std::io::ErrorKind::NotFound, "not found")
        );
        assert!(!not_found.is_permission_error());
    }

    #[test]
    fn test_container_metadata_serialization() {
        let metadata = ContainerMetadata {
            container_id: Some("abc123".to_string()),
            container_id_short: Some("abc123".to_string()),
            runtime: Some(ContainerRuntime::Docker),
            pod_name: Some("my-pod".to_string()),
            namespace: Some("default".to_string()),
            pod_uid: Some("12345678-1234-1234-1234-123456789abc".to_string()),
        };

        let json = serde_json::to_string(&metadata).unwrap();
        assert!(json.contains("abc123"));
        assert!(json.contains("Docker"));
        assert!(json.contains("my-pod"));
        assert!(json.contains("default"));
    }

    #[test]
    fn test_container_metadata_has_container_info() {
        let mut metadata = ContainerMetadata::empty();
        assert!(!metadata.has_container_info());

        metadata.container_id = Some("abc123".to_string());
        assert!(metadata.has_container_info());

        metadata = ContainerMetadata::empty();
        metadata.pod_name = Some("my-pod".to_string());
        assert!(metadata.has_container_info());
    }
}
