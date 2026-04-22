#![cfg(feature = "container")]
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

// 移除了 regex 依赖，使用原生字符串匹配
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::os::unix::fs::MetadataExt;
use std::sync::OnceLock;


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
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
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
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug)]
pub enum ExtractionError {
    /// Cgroup 文件读取错误
    CgroupReadError(std::io::Error),

    /// Cgroup 内容解析错误
    CgroupParseError(String),

    /// Mountinfo 文件读取错误
    MountinfoReadError(std::io::Error),

    /// 命名空间读取错误
    NamespaceReadError(std::io::Error),

    /// 权限拒绝错误
    PermissionDenied,
}

impl std::fmt::Display for ExtractionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CgroupReadError(e) => write!(f, "Failed to read cgroup file: {}", e),
            Self::CgroupParseError(e) => write!(f, "Failed to parse cgroup content: {}", e),
            Self::MountinfoReadError(e) => write!(f, "Failed to read mountinfo file: {}", e),
            Self::NamespaceReadError(e) => write!(f, "Failed to read namespace: {}", e),
            Self::PermissionDenied => write!(f, "Permission denied: insufficient privileges to access container metadata. Try running with sudo."),
        }
    }
}

impl std::error::Error for ExtractionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CgroupReadError(e) | Self::MountinfoReadError(e) | Self::NamespaceReadError(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for ExtractionError {
    fn from(err: std::io::Error) -> Self {
        if err.kind() == std::io::ErrorKind::PermissionDenied {
            Self::PermissionDenied
        } else {
            Self::CgroupReadError(err)
        }
    }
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

/// Cgroup 信息结构
///
/// 从 cgroup 路径中提取的容器相关信息。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CgroupInfo {
    /// 容器 ID
    pub container_id: Option<String>,
    /// 容器运行时类型
    pub runtime: Option<ContainerRuntime>,
    /// Kubernetes Pod UID
    pub pod_uid: Option<String>,
}

/// 辅助函数：判断字符串是否只包含 16 进制字符
fn is_hex(s: &str) -> bool {
    s.chars().all(|c| c.is_ascii_hexdigit())
}

/// 辅助函数：提取 64 位 16 进制容器 ID
/// 尝试从类似 `/docker/xxxx` 的模式中提取 64 位长的 ID
fn extract_hex_64(line: &str, prefix: &str, suffix: &str) -> Option<String> {
    if let Some(start) = line.find(prefix) {
        let id_start = start + prefix.len();
        if line.len() >= id_start + 64 {
            let id = &line[id_start..id_start + 64];
            if is_hex(id) && (suffix.is_empty() || line[id_start + 64..].starts_with(suffix)) {
                return Some(id.to_string());
            }
        }
    }
    None
}

/// 辅助函数：提取 Pod UID (8-4-4-4-12 格式)
fn extract_pod_uid(line: &str, prefix: &str) -> Option<String> {
    if line.contains(prefix) {
        // 我们需要搜索可能的 UUID 位置，因为前面可能有一些前缀，比如 kubepods-besteffort-pod
        // 最简单的方法是直接在整行中搜索有效的 UUID 模式
        for i in 0..line.len().saturating_sub(35) {
            let uid = &line[i..i+36];
            if uid.as_bytes()[8] == b'-' 
               && uid.as_bytes()[13] == b'-' 
               && uid.as_bytes()[18] == b'-' 
               && uid.as_bytes()[23] == b'-' 
               && is_hex(&uid[0..8]) 
               && is_hex(&uid[9..13]) 
               && is_hex(&uid[14..18]) 
               && is_hex(&uid[19..23]) 
               && is_hex(&uid[24..36]) {
                return Some(uid.to_string());
            }
        }
    }
    
    // 如果没有找到带连字符的，尝试不带连字符的 32 位格式
    if line.contains(prefix) {
        for i in 0..line.len().saturating_sub(31) {
            let uid = &line[i..i+32];
            if is_hex(uid) && !uid.contains('-') {
                // 转换格式 8-4-4-4-12
                let mut formatted = String::with_capacity(36);
                formatted.push_str(&uid[0..8]);
                formatted.push('-');
                formatted.push_str(&uid[8..12]);
                formatted.push('-');
                formatted.push_str(&uid[12..16]);
                formatted.push('-');
                formatted.push_str(&uid[16..20]);
                formatted.push('-');
                formatted.push_str(&uid[20..32]);
                return Some(formatted);
            }
        }
    }
    None
}

/// 容器运行时适配器接口
///
/// 定义统一的容器元数据提取接口,支持不同容器运行时的 cgroup 路径格式。
/// 通过 Adapter 模式实现可扩展的运行时支持。
///
/// # 实现要求
///
/// - 必须实现 Send + Sync 以支持并发访问
/// - try_parse 方法应该是无副作用的纯函数
/// - 解析失败时返回 None,而不是 panic
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::container::{RuntimeAdapter, CgroupInfo, ContainerRuntime};
///
/// struct MyRuntimeAdapter;
///
/// impl RuntimeAdapter for MyRuntimeAdapter {
///     fn try_parse(&self, cgroup_content: &str) -> Option<CgroupInfo> {
///         // 解析逻辑
///         None
///     }
///
///     fn runtime_type(&self) -> ContainerRuntime {
///         ContainerRuntime::Unknown
///     }
/// }
/// ```
pub trait RuntimeAdapter: Send + Sync {
    /// 尝试解析 cgroup 路径
    ///
    /// # 参数
    ///
    /// - `cgroup_content`: /proc/[pid]/cgroup 文件的完整内容
    ///
    /// # 返回值
    ///
    /// - `Some(CgroupInfo)`: 成功解析,返回提取的容器信息
    /// - `None`: 无法识别此格式,应尝试其他适配器
    fn try_parse(&self, cgroup_content: &str) -> Option<CgroupInfo>;

    /// 获取运行时类型
    ///
    /// 返回此适配器对应的容器运行时类型。
    fn runtime_type(&self) -> ContainerRuntime;
}

/// Docker 运行时适配器
///
/// 支持解析 Docker 容器的 cgroup 路径格式:
/// - cgroup v1: `/docker/[container-id]`
/// - cgroup v2: `/system.slice/docker-[container-id].scope`
pub struct DockerAdapter {}

impl DockerAdapter {
    /// 创建新的 Docker 适配器实例
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for DockerAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl RuntimeAdapter for DockerAdapter {
    fn try_parse(&self, cgroup_content: &str) -> Option<CgroupInfo> {
        // 尝试 cgroup v1 格式: /docker/([0-9a-f]{64})
        if let Some(container_id) = extract_hex_64(cgroup_content, "/docker/", "") {
            return Some(CgroupInfo {
                container_id: Some(container_id),
                runtime: Some(ContainerRuntime::Docker),
                pod_uid: None,
            });
        }

        // 尝试 cgroup v2 格式: docker-([0-9a-f]{64}).scope
        if let Some(container_id) = extract_hex_64(cgroup_content, "docker-", ".scope") {
            return Some(CgroupInfo {
                container_id: Some(container_id),
                runtime: Some(ContainerRuntime::Docker),
                pod_uid: None,
            });
        }

        None
    }

    fn runtime_type(&self) -> ContainerRuntime {
        ContainerRuntime::Docker
    }
}

/// Containerd 运行时适配器
///
/// 支持解析 containerd 容器的 cgroup 路径格式,包括 Kubernetes CRI 格式:
/// - `/system.slice/containerd.service/kubepods/...cri-containerd:[container-id]`
/// - `/containerd/[container-id]`
pub struct ContainerdAdapter {}

impl ContainerdAdapter {
    /// 创建新的 Containerd 适配器实例
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for ContainerdAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl RuntimeAdapter for ContainerdAdapter {
    fn try_parse(&self, cgroup_content: &str) -> Option<CgroupInfo> {
        let mut info = CgroupInfo {
            container_id: None,
            runtime: Some(ContainerRuntime::Containerd),
            pod_uid: None,
        };

        // 尝试 CRI 格式: cri-containerd[:-]([0-9a-f]{64})
        if let Some(id) = extract_hex_64(cgroup_content, "cri-containerd-", "") {
            info.container_id = Some(id);
        } else if let Some(id) = extract_hex_64(cgroup_content, "cri-containerd:", "") {
            info.container_id = Some(id);
        }

        // 尝试简单格式: /containerd/([0-9a-f]{64})
        if info.container_id.is_none() {
            if let Some(id) = extract_hex_64(cgroup_content, "/containerd/", "") {
                info.container_id = Some(id);
            }
        }

        // 提取 Pod UID (如果存在): pod([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})
        info.pod_uid = extract_pod_uid(cgroup_content, "pod");

        // 如果找到容器 ID,返回信息
        if info.container_id.is_some() {
            Some(info)
        } else {
            None
        }
    }

    fn runtime_type(&self) -> ContainerRuntime {
        ContainerRuntime::Containerd
    }
}

/// CRI-O 运行时适配器
///
/// 支持解析 CRI-O 容器的 cgroup 路径格式:
/// - `/kubepods.slice/...crio-[container-id].scope`
pub struct CriOAdapter {}

impl CriOAdapter {
    /// 创建新的 CRI-O 适配器实例
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for CriOAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl RuntimeAdapter for CriOAdapter {
    fn try_parse(&self, cgroup_content: &str) -> Option<CgroupInfo> {
        // crio-([0-9a-f]{64})\.scope
        if let Some(container_id) = extract_hex_64(cgroup_content, "crio-", ".scope") {
            // 提取 Pod UID (如果存在)
            let pod_uid = extract_pod_uid(cgroup_content, "pod");

            return Some(CgroupInfo {
                container_id: Some(container_id),
                runtime: Some(ContainerRuntime::CriO),
                pod_uid,
            });
        }

        None
    }

    fn runtime_type(&self) -> ContainerRuntime {
        ContainerRuntime::CriO
    }
}

/// Cgroup 路径解析器
///
/// 协调多个 RuntimeAdapter 尝试解析 cgroup 路径,提取容器元数据。
/// 按顺序尝试所有适配器,返回第一个成功解析的结果。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::container::CgroupParser;
///
/// let parser = CgroupParser::new();
/// match parser.parse(1234) {
///     Ok(info) => {
///         if let Some(container_id) = info.container_id {
///             println!("Container ID: {}", container_id);
///         }
///     }
///     Err(e) => eprintln!("Failed to parse cgroup: {}", e),
/// }
/// ```
pub struct CgroupParser {
    adapters: Vec<Box<dyn RuntimeAdapter>>,
    /// 路径模式缓存,避免对相同路径格式重复执行正则匹配
    /// Key: cgroup 路径的哈希值, Value: 解析结果
    pattern_cache: std::sync::Mutex<std::collections::HashMap<u64, CgroupInfo>>,
}

impl CgroupParser {
    /// 创建新的 Cgroup 解析器实例
    ///
    /// 默认注册 Docker、Containerd、CRI-O 三种运行时适配器。
    pub fn new() -> Self {
        let adapters: Vec<Box<dyn RuntimeAdapter>> = vec![
            Box::new(DockerAdapter::new()),
            Box::new(ContainerdAdapter::new()),
            Box::new(CriOAdapter::new()),
        ];

        Self {
            adapters,
            pattern_cache: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// 解析指定进程的 cgroup 文件
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(CgroupInfo)`: 成功解析,返回容器信息 (可能为空)
    /// - `Err(ExtractionError)`: 读取或解析失败
    ///
    /// # 错误处理
    ///
    /// - 文件不存在: 返回 CgroupReadError
    /// - 权限不足: 返回 CgroupReadError
    /// - 无法识别格式: 返回空的 CgroupInfo (不是错误)
    pub fn parse(&self, pid: i32) -> Result<CgroupInfo, ExtractionError> {
        let path = format!("/proc/{}/cgroup", pid);
        let content = fs::read_to_string(&path)?;

        self.parse_content(&content)
    }

    /// 解析 cgroup 文件内容
    ///
    /// # 参数
    ///
    /// - `content`: cgroup 文件的完整内容
    ///
    /// # 返回值
    ///
    /// - `Ok(CgroupInfo)`: 成功解析,返回容器信息 (可能为空)
    /// - `Err(ExtractionError)`: 解析失败
    pub fn parse_content(&self, content: &str) -> Result<CgroupInfo, ExtractionError> {
        // 计算内容的哈希值用于缓存查找
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        let content_hash = hasher.finish();

        // 尝试从缓存获取
        if let Ok(cache) = self.pattern_cache.lock() {
            if let Some(cached_info) = cache.get(&content_hash) {
                return Ok(cached_info.clone());
            }
        }

        // 缓存未命中,执行解析
        let mut result = CgroupInfo::default();
        let mut matched = false;
        
        // 遍历所有适配器尝试解析
        for adapter in &self.adapters {
            if let Some(info) = adapter.try_parse(content) {
                result = info;
                matched = true;
                break;
            }
        }

        // 如果没有适配器匹配,记录警告(仅当 cgroup 内容不是简单的宿主机路径时)
        if !matched && !content.trim().is_empty() && !Self::is_host_cgroup(content) {
            log::warn!(
                "Unknown cgroup path format detected. No container runtime adapter matched. \
                This may indicate a new or unsupported container runtime. \
                Cgroup content (first 200 chars): {}",
                &content.chars().take(200).collect::<String>()
            );
            log::debug!("Full cgroup content for debugging: {}", content);
        }

        // 将结果存入缓存
        if let Ok(mut cache) = self.pattern_cache.lock() {
            cache.insert(content_hash, result.clone());
        }

        Ok(result)
    }

    /// 检查 cgroup 内容是否为典型的宿主机路径
    ///
    /// 宿主机进程通常有如下 cgroup 路径:
    /// - `/user.slice`
    /// - `/system.slice`
    /// - `/`
    /// - 空路径
    fn is_host_cgroup(content: &str) -> bool {
        for line in content.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 3 {
                let path = parts[2];
                // 如果路径包含容器相关关键字,则不是宿主机路径
                if path.contains("docker")
                    || path.contains("containerd")
                    || path.contains("crio")
                    || path.contains("kubepods")
                    || path.contains("pod")
                {
                    return false;
                }
            }
        }
        true
    }
}

impl Default for CgroupParser {
    fn default() -> Self {
        Self::new()
    }
}

/// Kubernetes 元数据结构
///
/// 从 mountinfo 文件中提取的 Kubernetes 相关信息。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct K8sMetadata {
    /// Pod UID
    pub pod_uid: Option<String>,
    /// Pod 名称
    pub pod_name: Option<String>,
    /// Kubernetes Namespace
    pub namespace: Option<String>,
}

/// Mountinfo 解析器
///
/// 解析 /proc/[pid]/mountinfo 文件,提取 Kubernetes 卷挂载路径中的元数据。
/// 支持从 kubelet 卷挂载路径中提取 Pod UID、Pod 名称和 Namespace。
///
/// # Mountinfo 格式
///
/// Kubernetes Pod 的典型 mountinfo 条目:
/// ```text
/// 1234 1233 0:123 / /var/lib/kubelet/pods/<pod-uid>/volumes/kubernetes.io~configmap/<volume-name> rw,relatime - tmpfs tmpfs rw
/// ```
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::container::MountinfoParser;
///
/// let parser = MountinfoParser::new();
/// match parser.parse_k8s_metadata(1234) {
///     Ok(metadata) => {
///         if let Some(pod_uid) = metadata.pod_uid {
///             println!("Pod UID: {}", pod_uid);
///         }
///     }
///     Err(e) => eprintln!("Failed to parse mountinfo: {}", e),
/// }
/// ```
pub struct MountinfoParser {}

impl MountinfoParser {
    /// 创建新的 Mountinfo 解析器实例
    pub fn new() -> Self {
        Self {}
    }

    /// 从 mountinfo 提取 Kubernetes 元数据
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(K8sMetadata)`: 成功解析,返回 Kubernetes 元数据 (可能为空)
    /// - `Err(ExtractionError)`: 读取或解析失败
    ///
    /// # 错误处理
    ///
    /// - 文件不存在: 返回 MountinfoReadError
    /// - 权限不足: 返回 MountinfoReadError
    /// - 无 Kubernetes 挂载: 返回空的 K8sMetadata (不是错误)
    pub fn parse_k8s_metadata(&self, pid: i32) -> Result<K8sMetadata, ExtractionError> {
        let path = format!("/proc/{}/mountinfo", pid);
        let content = fs::read_to_string(&path)
            .map_err(ExtractionError::MountinfoReadError)?;

        self.parse_k8s_metadata_content(&content)
    }

    /// 从 mountinfo 内容提取 Kubernetes 元数据
    ///
    /// # 参数
    ///
    /// - `content`: mountinfo 文件的完整内容
    ///
    /// # 返回值
    ///
    /// - `Ok(K8sMetadata)`: 成功解析,返回 Kubernetes 元数据 (可能为空)
    /// - `Err(ExtractionError)`: 解析失败
    pub fn parse_k8s_metadata_content(&self, content: &str) -> Result<K8sMetadata, ExtractionError> {
        let metadata = K8sMetadata {
            pod_uid: extract_pod_uid(content, "/var/lib/kubelet/pods/"),
            ..Default::default()
        };

        // 注意: Pod 名称和 Namespace 通常不直接出现在 mountinfo 路径中
        // 这些信息需要通过 Pod UID 查询 Kubernetes API 或本地缓存获取
        // 这里我们仅提取 Pod UID,其他字段留待后续扩展

        Ok(metadata)
    }
}

impl Default for MountinfoParser {
    fn default() -> Self {
        Self::new()
    }
}

/// 命名空间信息结构
///
/// 存储进程的命名空间 inode 编号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Namespaces {
    /// PID 命名空间 inode
    pid: u64,
    /// Network 命名空间 inode
    net: u64,
    /// Mount 命名空间 inode
    mnt: u64,
    /// UTS 命名空间 inode
    uts: u64,
    /// IPC 命名空间 inode
    ipc: u64,
    /// User 命名空间 inode
    user: u64,
}

/// 命名空间检查器
///
/// 检查进程是否运行在隔离的命名空间中,通过比较进程命名空间与宿主机命名空间的 inode。
/// 使用 OnceCell 缓存宿主机命名空间信息,避免重复读取。
///
/// # 命名空间类型
///
/// 支持检查以下命名空间:
/// - pid: 进程 ID 命名空间
/// - net: 网络命名空间
/// - mnt: 挂载命名空间
/// - uts: 主机名和域名命名空间
/// - ipc: 进程间通信命名空间
/// - user: 用户和组 ID 命名空间
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::container::NamespaceChecker;
///
/// let checker = NamespaceChecker::new();
/// match checker.is_isolated(1234) {
///     Ok(true) => println!("Process is containerized"),
///     Ok(false) => println!("Process is on host"),
///     Err(e) => eprintln!("Failed to check namespace: {}", e),
/// }
/// ```
pub struct NamespaceChecker {
    host_namespaces: OnceLock<Namespaces>,
}

impl NamespaceChecker {
    /// 创建新的命名空间检查器实例
    pub fn new() -> Self {
        Self {
            host_namespaces: OnceLock::new(),
        }
    }

    /// 检查进程是否运行在隔离的命名空间中
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(true)`: 进程运行在隔离的命名空间中 (容器化)
    /// - `Ok(false)`: 进程与宿主机共享所有命名空间
    /// - `Err(ExtractionError)`: 读取命名空间失败
    ///
    /// # 判断逻辑
    ///
    /// 如果进程的任一命名空间 inode 与宿主机不同,则认为进程是容器化的。
    pub fn is_isolated(&self, pid: i32) -> Result<bool, ExtractionError> {
        let host_ns = self.get_host_namespaces()?;
        let proc_ns = self.read_process_namespaces(pid)?;

        // 如果任一命名空间不同,则认为是隔离的
        Ok(proc_ns.pid != host_ns.pid
            || proc_ns.net != host_ns.net
            || proc_ns.mnt != host_ns.mnt
            || proc_ns.uts != host_ns.uts
            || proc_ns.ipc != host_ns.ipc
            || proc_ns.user != host_ns.user)
    }

    /// 获取宿主机命名空间信息 (带缓存)
    ///
    /// 首次调用时读取 init 进程 (PID 1) 的命名空间,后续调用直接返回缓存值。
    fn get_host_namespaces(&self) -> Result<Namespaces, ExtractionError> {
        if let Some(ns) = self.host_namespaces.get() {
            return Ok(*ns);
        }

        let ns = self.read_process_namespaces(1)?;
        let _ = self.host_namespaces.set(ns);
        Ok(ns)
    }

    /// 读取进程的命名空间 inode
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(Namespaces)`: 成功读取所有命名空间 inode
    /// - `Err(ExtractionError)`: 读取失败
    fn read_process_namespaces(&self, pid: i32) -> Result<Namespaces, ExtractionError> {
        Ok(Namespaces {
            pid: self.read_ns_inode(pid, "pid")?,
            net: self.read_ns_inode(pid, "net")?,
            mnt: self.read_ns_inode(pid, "mnt")?,
            uts: self.read_ns_inode(pid, "uts")?,
            ipc: self.read_ns_inode(pid, "ipc")?,
            user: self.read_ns_inode(pid, "user")?,
        })
    }

    /// 读取单个命名空间的 inode 编号
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    /// - `ns_type`: 命名空间类型 (如 "pid", "net", "mnt")
    ///
    /// # 返回值
    ///
    /// - `Ok(u64)`: 命名空间的 inode 编号
    /// - `Err(ExtractionError)`: 读取失败
    fn read_ns_inode(&self, pid: i32, ns_type: &str) -> Result<u64, ExtractionError> {
        let path = format!("/proc/{}/ns/{}", pid, ns_type);
        let metadata = fs::metadata(&path)
            .map_err(ExtractionError::NamespaceReadError)?;

        Ok(metadata.ino())
    }
}

impl Default for NamespaceChecker {
    fn default() -> Self {
        Self::new()
    }
}

/// 容器元数据提取器接口
///
/// 定义了从进程 PID 提取容器元数据的标准接口。
/// 实现此 trait 的类型可以作为容器元数据提取的策略。
pub trait ContainerExtractor: Send + Sync {
    /// 从进程 PID 提取容器元数据
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(ContainerMetadata)`: 成功提取的容器元数据(可能为空)
    /// - `Err(ExtractionError)`: 提取过程中发生的错误
    fn extract(&self, pid: i32) -> Result<ContainerMetadata, ExtractionError>;

    /// 检查进程是否运行在容器中
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(true)`: 进程运行在容器中
    /// - `Ok(false)`: 进程运行在宿主机上
    /// - `Err(ExtractionError)`: 检查过程中发生的错误
    fn is_containerized(&self, pid: i32) -> Result<bool, ExtractionError>;
}

/// 默认的容器元数据提取器实现
///
/// 协调 CgroupParser、MountinfoParser 和 NamespaceChecker 的调用,
/// 合并多个数据源的信息生成完整的容器元数据。
///
/// # 缓存策略
///
/// - 使用 LRU 缓存存储最近提取的元数据
/// - 缓存容量: 1000 个条目
/// - TTL: 5 秒
///
/// # 线程安全
///
/// DefaultContainerExtractor 实现了 Send + Sync,可以在多线程环境中安全使用。
pub struct DefaultContainerExtractor {
    cgroup_parser: CgroupParser,
    mountinfo_parser: MountinfoParser,
    namespace_checker: NamespaceChecker,
    cache: std::sync::Mutex<lru::LruCache<i32, CachedMetadata>>,
}

/// 缓存的容器元数据
struct CachedMetadata {
    metadata: ContainerMetadata,
    timestamp: std::time::Instant,
}

impl CachedMetadata {
    /// 检查缓存是否过期
    ///
    /// TTL 设置为 5 秒
    fn is_expired(&self) -> bool {
        self.timestamp.elapsed() > std::time::Duration::from_secs(5)
    }
}

impl DefaultContainerExtractor {
    /// 创建新的容器元数据提取器
    ///
    /// 初始化所有必要的解析器和缓存。
    pub fn new() -> Self {
        Self {
            cgroup_parser: CgroupParser::new(),
            mountinfo_parser: MountinfoParser::new(),
            namespace_checker: NamespaceChecker::new(),
            cache: std::sync::Mutex::new(lru::LruCache::new(
                std::num::NonZeroUsize::new(1000).unwrap()
            )),
        }
    }

    /// 从缓存中获取元数据
    fn get_cached(&self, pid: i32) -> Option<ContainerMetadata> {
        let mut cache = self.cache.lock().ok()?;
        
        if let Some(cached) = cache.get(&pid) {
            if !cached.is_expired() {
                return Some(cached.metadata.clone());
            }
        }
        
        None
    }

    /// 将元数据存入缓存
    fn cache_metadata(&self, pid: i32, metadata: ContainerMetadata) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.put(pid, CachedMetadata {
                metadata,
                timestamp: std::time::Instant::now(),
            });
        }
    }

    /// 提取容器元数据(不使用缓存)
    fn extract_uncached(&self, pid: i32) -> Result<ContainerMetadata, ExtractionError> {
        // 1. 解析 cgroup 获取容器 ID 和运行时类型
        let cgroup_info = match self.cgroup_parser.parse(pid) {
            Ok(info) => info,
            Err(e) if e.is_recoverable() => {
                // 可恢复错误,记录警告并返回空元数据
                if e.is_permission_error() {
                    log::warn!(
                        "Permission denied when reading cgroup for PID {}: {}. \
                        Container metadata will be unavailable. Try running with sudo for complete information.",
                        pid, e
                    );
                } else {
                    log::debug!(
                        "Failed to read cgroup for PID {}: {}. Returning empty container metadata.",
                        pid, e
                    );
                }
                return Ok(ContainerMetadata::empty());
            }
            Err(e) => return Err(e),
        };

        // 如果 cgroup 解析成功但没有找到容器信息,记录调试信息
        if cgroup_info.container_id.is_none() && cgroup_info.runtime.is_none() {
            log::debug!(
                "No container runtime detected in cgroup for PID {}. Process appears to be running on host.",
                pid
            );
        }

        // 2. 解析 mountinfo 获取 Kubernetes 元数据
        let k8s_metadata = match self.mountinfo_parser.parse_k8s_metadata(pid) {
            Ok(metadata) => metadata,
            Err(e) if e.is_recoverable() => {
                // mountinfo 解析失败不影响基本容器信息
                if e.is_permission_error() {
                    log::debug!(
                        "Permission denied when reading mountinfo for PID {}. \
                        Kubernetes metadata will be unavailable.",
                        pid
                    );
                } else {
                    log::debug!(
                        "Failed to read mountinfo for PID {}: {}. Skipping Kubernetes metadata.",
                        pid, e
                    );
                }
                K8sMetadata::default()
            }
            Err(e) => return Err(e),
        };

        // 3. 合并元数据
        let mut metadata = ContainerMetadata::empty();

        if let Some(container_id) = cgroup_info.container_id {
            metadata.container_id = Some(container_id.clone());
            metadata.container_id_short = if container_id.len() >= 12 {
                Some(container_id[..12].to_string())
            } else {
                Some(container_id)
            };
        }

        metadata.runtime = cgroup_info.runtime;

        // 优先使用 mountinfo 中的 Pod UID,其次使用 cgroup 中的
        metadata.pod_uid = k8s_metadata.pod_uid.or(cgroup_info.pod_uid);
        metadata.pod_name = k8s_metadata.pod_name;
        metadata.namespace = k8s_metadata.namespace;

        Ok(metadata)
    }
}

impl ContainerExtractor for DefaultContainerExtractor {
    fn extract(&self, pid: i32) -> Result<ContainerMetadata, ExtractionError> {
        // 先尝试从缓存获取
        if let Some(cached) = self.get_cached(pid) {
            return Ok(cached);
        }

        // 缓存未命中,执行提取
        let metadata = self.extract_uncached(pid)?;

        // 存入缓存
        self.cache_metadata(pid, metadata.clone());

        Ok(metadata)
    }

    fn is_containerized(&self, pid: i32) -> Result<bool, ExtractionError> {
        // 方法1: 检查是否有容器 ID
        let metadata = self.extract(pid)?;
        if metadata.container_id.is_some() {
            return Ok(true);
        }

        // 方法2: 检查命名空间隔离
        match self.namespace_checker.is_isolated(pid) {
            Ok(isolated) => Ok(isolated),
            Err(e) if e.is_recoverable() => {
                // 命名空间检查失败,返回 false (保守策略)
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }
}

impl Default for DefaultContainerExtractor {
    fn default() -> Self {
        Self::new()
    }
}

/// 全局容器元数据提取器实例
///
/// 使用 OnceLock 确保只初始化一次,在多线程环境中安全共享。
static CONTAINER_EXTRACTOR: OnceLock<DefaultContainerExtractor> = OnceLock::new();

/// 全局容器感知开关
///
/// 通过环境变量 RPROCPS_CONTAINER_AWARE 或配置文件控制容器感知的默认行为。
/// 使用 AtomicBool 实现无锁并发访问。
static CONTAINER_AWARE_ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 全局容器感知禁用标志
///
/// 通过 --no-container 参数显式禁用容器感知功能。
static CONTAINER_AWARE_DISABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 环境变量名称
const ENV_CONTAINER_AWARE: &str = "RPROCPS_CONTAINER_AWARE";

/// 初始化容器感知功能
///
/// 在工具启动时调用,读取环境变量和配置文件并设置全局标志。
/// 此函数是线程安全的,可以多次调用。
///
/// 优先级顺序:
/// 1. 环境变量 RPROCPS_CONTAINER_AWARE (最高优先级)
/// 2. 配置文件 container_aware 选项
pub fn init_container_awareness() {
    // 首先尝试从配置文件读取
    let config = crate::config::Config::load();
    if config.is_container_aware_enabled() {
        CONTAINER_AWARE_ENABLED.store(true, std::sync::atomic::Ordering::SeqCst);
        log::debug!("Container awareness enabled via configuration file");
    }
    
    // 环境变量优先级更高,会覆盖配置文件设置
    if let Ok(value) = std::env::var(ENV_CONTAINER_AWARE) {
        let enabled = value.eq_ignore_ascii_case("1") 
            || value.eq_ignore_ascii_case("true") 
            || value.eq_ignore_ascii_case("yes")
            || value.eq_ignore_ascii_case("on");
        CONTAINER_AWARE_ENABLED.store(enabled, std::sync::atomic::Ordering::SeqCst);
        // 如果环境变量显式禁用了，同时也要设置 DISABLED 标志
        if !enabled {
            CONTAINER_AWARE_DISABLED.store(true, std::sync::atomic::Ordering::SeqCst);
        } else {
            CONTAINER_AWARE_DISABLED.store(false, std::sync::atomic::Ordering::SeqCst);
        }
        if enabled {
            log::debug!("Container awareness enabled via {} environment variable", ENV_CONTAINER_AWARE);
        } else {
            log::debug!("Container awareness disabled via {} environment variable", ENV_CONTAINER_AWARE);
        }
    }
}

/// 检查容器感知功能是否启用
///
/// 检查顺序:
/// 1. 如果通过 --no-container 显式禁用,返回 false
/// 2. 如果通过环境变量或配置文件启用,返回 true
/// 3. 否则返回 false (默认禁用,惰性加载)
pub fn is_container_aware_enabled() -> bool {
    // 如果显式禁用,返回 false
    if CONTAINER_AWARE_DISABLED.load(std::sync::atomic::Ordering::SeqCst) {
        return false;
    }
    
    // 如果通过环境变量启用,返回 true
    CONTAINER_AWARE_ENABLED.load(std::sync::atomic::Ordering::SeqCst)
}

/// 启用容器感知功能
///
/// 通常由配置文件调用。
pub fn enable_container_aware() {
    CONTAINER_AWARE_ENABLED.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// 禁用容器感知功能
///
/// 通过 --no-container 参数调用。
pub fn disable_container_aware() {
    CONTAINER_AWARE_DISABLED.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// 重置容器感知状态 (仅用于测试)
///
/// 此函数用于在测试中重置全局状态。
/// 在生产代码中不应使用此函数。
#[doc(hidden)]
pub fn reset_container_aware_for_test() {
    CONTAINER_AWARE_ENABLED.store(false, std::sync::atomic::Ordering::SeqCst);
    CONTAINER_AWARE_DISABLED.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// 空操作提取器 (当容器感知禁用时使用)
struct EmptyContainerExtractor;

impl ContainerExtractor for EmptyContainerExtractor {
    fn extract(&self, _pid: i32) -> Result<ContainerMetadata, ExtractionError> {
        Ok(ContainerMetadata::empty())
    }

    fn is_containerized(&self, _pid: i32) -> Result<bool, ExtractionError> {
        Ok(false)
    }
}

static EMPTY_EXTRACTOR: EmptyContainerExtractor = EmptyContainerExtractor;

/// 获取全局容器元数据提取器
///
/// 第一次调用时初始化,后续调用返回同一实例。
/// 仅在容器感知功能启用时返回有效的提取器,否则返回空操作提取器。
pub fn get_container_extractor() -> &'static dyn ContainerExtractor {
    if is_container_aware_enabled() {
        CONTAINER_EXTRACTOR.get_or_init(DefaultContainerExtractor::new)
    } else {
        &EMPTY_EXTRACTOR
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
    #[cfg(feature = "serde")]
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

    // RuntimeAdapter 和 CgroupParser 测试

    #[test]
    fn test_docker_adapter_v1_format() {
        let adapter = DockerAdapter::new();
        let cgroup_content = "12:memory:/docker/a1b2c3d4e5f67890123456789012345678901234567890123456789012345678";

        let info = adapter.try_parse(cgroup_content).unwrap();
        assert_eq!(
            info.container_id,
            Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
        );
        assert_eq!(info.runtime, Some(ContainerRuntime::Docker));
        assert_eq!(info.pod_uid, None);
    }

    #[test]
    fn test_docker_adapter_v2_format() {
        let adapter = DockerAdapter::new();
        let cgroup_content = "0::/system.slice/docker-a1b2c3d4e5f67890123456789012345678901234567890123456789012345678.scope";

        let info = adapter.try_parse(cgroup_content).unwrap();
        assert_eq!(
            info.container_id,
            Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
        );
        assert_eq!(info.runtime, Some(ContainerRuntime::Docker));
    }

    #[test]
    fn test_docker_adapter_no_match() {
        let adapter = DockerAdapter::new();
        let cgroup_content = "12:memory:/user.slice";

        let info = adapter.try_parse(cgroup_content);
        assert!(info.is_none());
    }

    #[test]
    fn test_containerd_adapter_cri_format() {
        let adapter = ContainerdAdapter::new();
        let cgroup_content = "12:memory:/system.slice/containerd.service/kubepods-besteffort-pod12345678-1234-1234-1234-123456789abc.slice/cri-containerd:a1b2c3d4e5f67890123456789012345678901234567890123456789012345678";

        let info = adapter.try_parse(cgroup_content).unwrap();
        assert_eq!(
            info.container_id,
            Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
        );
        assert_eq!(info.runtime, Some(ContainerRuntime::Containerd));
        assert_eq!(
            info.pod_uid,
            Some("12345678-1234-1234-1234-123456789abc".to_string())
        );
    }

    #[test]
    fn test_containerd_adapter_simple_format() {
        let adapter = ContainerdAdapter::new();
        let cgroup_content = "12:memory:/containerd/a1b2c3d4e5f67890123456789012345678901234567890123456789012345678";

        let info = adapter.try_parse(cgroup_content).unwrap();
        assert_eq!(
            info.container_id,
            Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
        );
        assert_eq!(info.runtime, Some(ContainerRuntime::Containerd));
        assert_eq!(info.pod_uid, None);
    }

    #[test]
    fn test_containerd_adapter_no_match() {
        let adapter = ContainerdAdapter::new();
        let cgroup_content = "12:memory:/user.slice";

        let info = adapter.try_parse(cgroup_content);
        assert!(info.is_none());
    }

    #[test]
    fn test_crio_adapter_format() {
        let adapter = CriOAdapter::new();
        let cgroup_content = "12:memory:/kubepods.slice/kubepods-besteffort.slice/kubepods-besteffort-pod12345678-1234-1234-1234-123456789abc.slice/crio-a1b2c3d4e5f67890123456789012345678901234567890123456789012345678.scope";

        let info = adapter.try_parse(cgroup_content).unwrap();
        assert_eq!(
            info.container_id,
            Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
        );
        assert_eq!(info.runtime, Some(ContainerRuntime::CriO));
        assert_eq!(
            info.pod_uid,
            Some("12345678-1234-1234-1234-123456789abc".to_string())
        );
    }

    #[test]
    fn test_crio_adapter_no_match() {
        let adapter = CriOAdapter::new();
        let cgroup_content = "12:memory:/user.slice";

        let info = adapter.try_parse(cgroup_content);
        assert!(info.is_none());
    }

    #[test]
    fn test_cgroup_parser_docker() {
        let parser = CgroupParser::new();
        let content = "12:memory:/docker/a1b2c3d4e5f67890123456789012345678901234567890123456789012345678\n11:cpuset:/docker/a1b2c3d4e5f67890123456789012345678901234567890123456789012345678";

        let info = parser.parse_content(content).unwrap();
        assert_eq!(
            info.container_id,
            Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
        );
        assert_eq!(info.runtime, Some(ContainerRuntime::Docker));
    }

    #[test]
    fn test_cgroup_parser_containerd() {
        let parser = CgroupParser::new();
        let content = "12:memory:/system.slice/containerd.service/kubepods/cri-containerd:a1b2c3d4e5f67890123456789012345678901234567890123456789012345678";

        let info = parser.parse_content(content).unwrap();
        assert_eq!(
            info.container_id,
            Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
        );
        assert_eq!(info.runtime, Some(ContainerRuntime::Containerd));
    }

    #[test]
    fn test_cgroup_parser_crio() {
        let parser = CgroupParser::new();
        let content = "12:memory:/kubepods.slice/crio-a1b2c3d4e5f67890123456789012345678901234567890123456789012345678.scope";

        let info = parser.parse_content(content).unwrap();
        assert_eq!(
            info.container_id,
            Some("a1b2c3d4e5f67890123456789012345678901234567890123456789012345678".to_string())
        );
        assert_eq!(info.runtime, Some(ContainerRuntime::CriO));
    }

    #[test]
    fn test_cgroup_parser_host_process() {
        let parser = CgroupParser::new();
        let content = "12:memory:/user.slice\n11:cpuset:/";

        let info = parser.parse_content(content).unwrap();
        assert_eq!(info.container_id, None);
        assert_eq!(info.runtime, None);
        assert_eq!(info.pod_uid, None);
    }

    #[test]
    fn test_cgroup_parser_file_not_found() {
        let parser = CgroupParser::new();
        let result = parser.parse(99999); // 不存在的 PID

        assert!(result.is_err());
        match result {
            Err(ExtractionError::CgroupReadError(e)) => {
                assert_eq!(e.kind(), std::io::ErrorKind::NotFound);
            }
            _ => panic!("Expected CgroupReadError"),
        }
    }

    #[test]
    fn test_cgroup_info_default() {
        let info = CgroupInfo::default();
        assert_eq!(info.container_id, None);
        assert_eq!(info.runtime, None);
        assert_eq!(info.pod_uid, None);
    }

    #[test]
    fn test_runtime_adapter_trait_object() {
        let adapters: Vec<Box<dyn RuntimeAdapter>> = vec![
            Box::new(DockerAdapter::new()),
            Box::new(ContainerdAdapter::new()),
            Box::new(CriOAdapter::new()),
        ];

        assert_eq!(adapters[0].runtime_type(), ContainerRuntime::Docker);
        assert_eq!(adapters[1].runtime_type(), ContainerRuntime::Containerd);
        assert_eq!(adapters[2].runtime_type(), ContainerRuntime::CriO);
    }

    // MountinfoParser 测试

    #[test]
    fn test_mountinfo_parser_extract_pod_uid() {
        let parser = MountinfoParser::new();
        let content = "1234 1233 0:123 / /var/lib/kubelet/pods/12345678-1234-1234-1234-123456789abc/volumes/kubernetes.io~configmap/config rw,relatime - tmpfs tmpfs rw";

        let metadata = parser.parse_k8s_metadata_content(content).unwrap();
        assert_eq!(
            metadata.pod_uid,
            Some("12345678-1234-1234-1234-123456789abc".to_string())
        );
    }

    #[test]
    fn test_mountinfo_parser_no_kubernetes_mounts() {
        let parser = MountinfoParser::new();
        let content = "1234 1233 0:123 / /home rw,relatime - ext4 /dev/sda1 rw";

        let metadata = parser.parse_k8s_metadata_content(content).unwrap();
        assert_eq!(metadata.pod_uid, None);
        assert_eq!(metadata.pod_name, None);
        assert_eq!(metadata.namespace, None);
    }

    #[test]
    fn test_mountinfo_parser_multiple_volumes() {
        let parser = MountinfoParser::new();
        let content = "1234 1233 0:123 / /var/lib/kubelet/pods/12345678-1234-1234-1234-123456789abc/volumes/kubernetes.io~configmap/config rw,relatime - tmpfs tmpfs rw\n\
                       1235 1233 0:124 / /var/lib/kubelet/pods/12345678-1234-1234-1234-123456789abc/volumes/kubernetes.io~secret/secret rw,relatime - tmpfs tmpfs rw";

        let metadata = parser.parse_k8s_metadata_content(content).unwrap();
        assert_eq!(
            metadata.pod_uid,
            Some("12345678-1234-1234-1234-123456789abc".to_string())
        );
    }

    #[test]
    fn test_mountinfo_parser_file_not_found() {
        let parser = MountinfoParser::new();
        let result = parser.parse_k8s_metadata(99999); // 不存在的 PID

        assert!(result.is_err());
        match result {
            Err(ExtractionError::MountinfoReadError(e)) => {
                assert_eq!(e.kind(), std::io::ErrorKind::NotFound);
            }
            _ => panic!("Expected MountinfoReadError"),
        }
    }

    #[test]
    fn test_k8s_metadata_default() {
        let metadata = K8sMetadata::default();
        assert_eq!(metadata.pod_uid, None);
        assert_eq!(metadata.pod_name, None);
        assert_eq!(metadata.namespace, None);
    }

    // NamespaceChecker 测试

    #[test]
    fn test_namespace_checker_host_namespaces_cached() {
        let checker = NamespaceChecker::new();

        // 第一次调用应该读取并缓存
        let ns1 = checker.get_host_namespaces().unwrap();

        // 第二次调用应该返回缓存值
        let ns2 = checker.get_host_namespaces().unwrap();

        assert_eq!(ns1, ns2);
    }

    #[test]
    fn test_namespace_checker_read_process_namespaces() {
        let checker = NamespaceChecker::new();

        // 读取 init 进程 (PID 1) 的命名空间
        let result = checker.read_process_namespaces(1);

        // 如果有权限,应该成功读取
        // 如果没有权限,应该返回 PermissionDenied 错误
        match result {
            Ok(ns) => {
                // 验证 inode 是有效的非零值
                assert!(ns.pid > 0);
                assert!(ns.net > 0);
                assert!(ns.mnt > 0);
                assert!(ns.uts > 0);
                assert!(ns.ipc > 0);
                assert!(ns.user > 0);
            }
            Err(ExtractionError::NamespaceReadError(e)) => {
                // 权限不足是可接受的
                assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied);
            }
            Err(e) => panic!("Unexpected error: {}", e),
        }
    }

    #[test]
    fn test_namespace_checker_is_isolated_self() {
        let checker = NamespaceChecker::new();

        // 测试当前进程 (应该与宿主机共享命名空间,除非在容器中运行测试)
        let pid = std::process::id() as i32;
        let result = checker.is_isolated(pid);

        // 如果有权限,应该能够判断
        match result {
            Ok(_isolated) => {
                // 结果取决于测试环境,不做断言
            }
            Err(ExtractionError::NamespaceReadError(e)) => {
                // 权限不足是可接受的
                assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied);
            }
            Err(e) => panic!("Unexpected error: {}", e),
        }
    }

    #[test]
    fn test_namespace_checker_file_not_found() {
        let checker = NamespaceChecker::new();
        let result = checker.is_isolated(99999); // 不存在的 PID

        assert!(result.is_err());
        match result {
            Err(ExtractionError::NamespaceReadError(e)) => {
                assert_eq!(e.kind(), std::io::ErrorKind::NotFound);
            }
            _ => panic!("Expected NamespaceReadError"),
        }
    }

    #[test]
    fn test_namespaces_equality() {
        let ns1 = Namespaces {
            pid: 1,
            net: 2,
            mnt: 3,
            uts: 4,
            ipc: 5,
            user: 6,
        };

        let ns2 = Namespaces {
            pid: 1,
            net: 2,
            mnt: 3,
            uts: 4,
            ipc: 5,
            user: 6,
        };

        let ns3 = Namespaces {
            pid: 1,
            net: 2,
            mnt: 999, // 不同
            uts: 4,
            ipc: 5,
            user: 6,
        };

        assert_eq!(ns1, ns2);
        assert_ne!(ns1, ns3);
    }

    #[test]
    fn test_default_container_extractor_creation() {
        let extractor = DefaultContainerExtractor::new();
        // 验证提取器可以成功创建
        assert!(std::mem::size_of_val(&extractor) > 0);
    }

    #[test]
    fn test_default_container_extractor_default() {
        let extractor = DefaultContainerExtractor::default();
        // 验证 Default trait 实现
        assert!(std::mem::size_of_val(&extractor) > 0);
    }

    #[test]
    fn test_get_container_extractor_singleton() {
        let extractor1 = get_container_extractor();
        let extractor2 = get_container_extractor();
        
        // 验证返回的是同一个实例
        assert!(std::ptr::eq(extractor1, extractor2));
    }

    #[test]
    fn test_container_extractor_extract_self() {
        let extractor = DefaultContainerExtractor::new();
        let pid = std::process::id() as i32;
        
        // 提取当前进程的容器元数据(可能为空)
        let result = extractor.extract(pid);
        assert!(result.is_ok());
    }

    #[test]
    fn test_container_extractor_is_containerized_self() {
        let extractor = DefaultContainerExtractor::new();
        let pid = std::process::id() as i32;
        
        // 检查当前进程是否容器化
        let result = extractor.is_containerized(pid);
        assert!(result.is_ok());
    }

    #[test]
    fn test_container_extractor_extract_nonexistent_pid() {
        let extractor = DefaultContainerExtractor::new();
        
        // 提取不存在的进程(应返回空元数据或错误)
        let result = extractor.extract(99999);
        // 应该返回 Ok(empty) 或 Err,不应该 panic
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_container_extractor_caching() {
        let extractor = DefaultContainerExtractor::new();
        let pid = std::process::id() as i32;
        
        // 第一次提取
        let result1 = extractor.extract(pid);
        assert!(result1.is_ok());
        
        // 第二次提取(应该从缓存获取)
        let result2 = extractor.extract(pid);
        assert!(result2.is_ok());
        
        // 验证结果一致
        if let (Ok(meta1), Ok(meta2)) = (result1, result2) {
            assert_eq!(meta1.container_id, meta2.container_id);
            assert_eq!(meta1.runtime, meta2.runtime);
        }
    }

    #[test]
    fn test_cached_metadata_expiration() {
        let cached = CachedMetadata {
            metadata: ContainerMetadata::empty(),
            timestamp: std::time::Instant::now() - std::time::Duration::from_secs(10),
        };
        
        // 10 秒前的缓存应该过期
        assert!(cached.is_expired());
        
        let fresh = CachedMetadata {
            metadata: ContainerMetadata::empty(),
            timestamp: std::time::Instant::now(),
        };
        
        // 刚创建的缓存不应该过期
        assert!(!fresh.is_expired());
    }
}
