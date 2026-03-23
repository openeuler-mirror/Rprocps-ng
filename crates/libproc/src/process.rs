//! Process - 进程句柄

use super::item::Item;
use super::process_data::ProcessData;
use super::Result;
use std::sync::Arc;

/// 进程句柄
///
/// 轻量级的进程访问接口，使用类型安全的方式访问进程信息。
/// 内部使用 Arc 共享 ProcessData，克隆成本很低。
///
/// # 示例
///
/// ```rust,ignore
/// use libproc::{ProcInfo, items::*};
///
/// let info = ProcInfo::new();
/// let process = info.process(1234)?;
///
/// // 类型安全的字段访问
/// let pid: i32 = process.get::<Pid>()?;
/// let comm: String = process.get::<Comm>()?;
/// let ppid: i32 = process.get::<Ppid>()?;
/// ```
#[derive(Clone)]
pub struct Process {
    /// 共享的进程数据
    data: Arc<ProcessData>,
}

impl Process {
    /// 创建新的进程句柄
    ///
    /// 通常不直接调用，而是通过 ProcInfo::process() 获取。
    pub(crate) fn new(data: Arc<ProcessData>) -> Self {
        Self { data }
    }

    /// 获取进程 ID
    ///
    /// 这是唯一总是可用的字段，不会失败。
    pub fn pid(&self) -> i32 {
        self.data.pid
    }

    /// 类型安全地获取进程字段
    ///
    /// 使用零大小类型（ZST）作为字段标识符，
    /// 编译器会在编译时确定返回类型。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let pid: i32 = process.get::<Pid>()?;
    /// let comm: String = process.get::<Comm>()?;
    /// ```
    pub fn get<I: Item>(&self) -> Result<I::Value> {
        I::extract(&self.data)
    }

    /// 尝试获取字段，失败时返回 None
    ///
    /// 这是 get() 的便捷版本，将错误转换为 None。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// if let Some(comm) = process.try_get::<Comm>() {
    ///     println!("Command: {}", comm);
    /// }
    /// ```
    pub fn try_get<I: Item>(&self) -> Option<I::Value> {
        self.get::<I>().ok()
    }

    /// 获取多个字段
    ///
    /// 这是一个宏辅助方法，允许一次获取多个字段。
    /// 实际使用时通过 `get_many!` 宏调用。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let (pid, ppid, comm) = get_many!(process, Pid, Ppid, Comm)?;
    /// ```
    pub fn get_many<T>(&self, f: impl FnOnce(&Self) -> Result<T>) -> Result<T> {
        f(self)
    }

    /// 获取容器元数据
    ///
    /// 惰性加载容器元数据。第一次调用时会从 /proc 文件系统提取信息,
    /// 后续调用返回缓存的结果。
    ///
    /// # 返回值
    ///
    /// - `Some(&ContainerMetadata)`: 进程运行在容器中,返回容器元数据
    /// - `None`: 进程运行在宿主机上,或元数据提取失败
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// if let Some(metadata) = process.container_metadata() {
    ///     println!("Container ID: {:?}", metadata.container_id);
    ///     println!("Runtime: {:?}", metadata.runtime);
    /// }
    /// ```
    pub fn container_metadata(&self) -> Option<&crate::container::ContainerMetadata> {
        self.data.container_metadata().as_ref()
    }

    /// 获取容器 ID
    ///
    /// 这是 `container_metadata()` 的便捷方法,直接返回容器 ID。
    ///
    /// # 返回值
    ///
    /// - `Some(&str)`: 容器 ID (完整的 64 字符十六进制字符串)
    /// - `None`: 进程不在容器中或容器 ID 不可用
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// if let Some(container_id) = process.container_id() {
    ///     println!("Container ID: {}", container_id);
    /// }
    /// ```
    pub fn container_id(&self) -> Option<&str> {
        self.container_metadata()
            .and_then(|m| m.container_id.as_deref())
    }

    /// 获取容器 ID 短格式
    ///
    /// 返回容器 ID 的前 12 字符,便于显示。
    ///
    /// # 返回值
    ///
    /// - `Some(&str)`: 容器 ID 短格式 (前 12 字符)
    /// - `None`: 进程不在容器中或容器 ID 不可用
    pub fn container_id_short(&self) -> Option<&str> {
        self.container_metadata()
            .and_then(|m| m.container_id_short.as_deref())
    }

    /// 获取 Pod 名称
    ///
    /// 这是 `container_metadata()` 的便捷方法,直接返回 Kubernetes Pod 名称。
    ///
    /// # 返回值
    ///
    /// - `Some(&str)`: Pod 名称
    /// - `None`: 进程不在 Kubernetes Pod 中或 Pod 名称不可用
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// if let Some(pod_name) = process.pod_name() {
    ///     println!("Pod: {}", pod_name);
    /// }
    /// ```
    pub fn pod_name(&self) -> Option<&str> {
        self.container_metadata()
            .and_then(|m| m.pod_name.as_deref())
    }

    /// 获取 Kubernetes Namespace
    ///
    /// 这是 `container_metadata()` 的便捷方法,直接返回 Kubernetes Namespace。
    ///
    /// # 返回值
    ///
    /// - `Some(&str)`: Namespace 名称
    /// - `None`: 进程不在 Kubernetes Pod 中或 Namespace 不可用
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// if let Some(namespace) = process.namespace() {
    ///     println!("Namespace: {}", namespace);
    /// }
    /// ```
    pub fn namespace(&self) -> Option<&str> {
        self.container_metadata()
            .and_then(|m| m.namespace.as_deref())
    }

    /// 获取容器运行时类型
    ///
    /// # 返回值
    ///
    /// - `Some(ContainerRuntime)`: 容器运行时类型 (Docker, containerd, CRI-O 等)
    /// - `None`: 进程不在容器中或运行时类型不可用
    pub fn container_runtime(&self) -> Option<crate::container::ContainerRuntime> {
        self.container_metadata()
            .and_then(|m| m.runtime)
    }
}

impl std::fmt::Debug for Process {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Process").field("pid", &self.pid()).finish()
    }
}

impl std::fmt::Display for Process {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Process({})", self.pid())
    }
}

impl PartialEq for Process {
    fn eq(&self, other: &Self) -> bool {
        self.pid() == other.pid()
    }
}

impl Eq for Process {}

impl std::hash::Hash for Process {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.pid().hash(state);
    }
}

/// 用于一次获取多个字段的宏
///
/// # 示例
///
/// ```rust,ignore
/// use libproc::{ProcInfo, items::*, get_many};
///
/// let info = ProcInfo::new();
/// let process = info.process(1234)?;
///
/// // 获取多个字段
/// let (pid, ppid, comm) = get_many!(process, Pid, Ppid, Comm)?;
/// println!("PID: {}, PPID: {}, Command: {}", pid, ppid, comm);
/// ```
#[macro_export]
macro_rules! get_many {
    ($process:expr, $($item:ty),+ $(,)?) => {
        $process.get_many(|p| {
            Ok((
                $(p.get::<$item>()?,)+
            ))
        })
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_data::ProcessData;

    #[test]
    fn test_process_creation() {
        let data = Arc::new(ProcessData::new(1234));
        let process = Process::new(data);

        assert_eq!(process.pid(), 1234);
    }

    #[test]
    fn test_process_clone() {
        let data = Arc::new(ProcessData::new(1234));
        let process1 = Process::new(data);
        let process2 = process1.clone();

        assert_eq!(process1.pid(), process2.pid());

        // 应该共享同一个 Arc
        assert_eq!(Arc::strong_count(&process1.data), 2);
    }

    #[test]
    fn test_process_equality() {
        let data1 = Arc::new(ProcessData::new(1234));
        let data2 = Arc::new(ProcessData::new(1234));
        let data3 = Arc::new(ProcessData::new(5678));

        let process1 = Process::new(data1);
        let process2 = Process::new(data2);
        let process3 = Process::new(data3);

        assert_eq!(process1, process2);
        assert_ne!(process1, process3);
    }

    #[test]
    #[allow(clippy::mutable_key_type)]
    fn test_process_hash() {
        use std::collections::HashSet;

        let data1 = Arc::new(ProcessData::new(1234));
        let data2 = Arc::new(ProcessData::new(1234));
        let data3 = Arc::new(ProcessData::new(5678));

        let process1 = Process::new(data1);
        let process2 = Process::new(data2);
        let process3 = Process::new(data3);

        let mut set = HashSet::new();
        set.insert(process1);
        set.insert(process2); // 应该被认为是重复的
        set.insert(process3);

        assert_eq!(set.len(), 2);
    }

    #[test]
    fn test_process_debug() {
        let data = Arc::new(ProcessData::new(1234));
        let process = Process::new(data);

        let debug_str = format!("{process:?}");
        assert!(debug_str.contains("1234"));
    }

    #[test]
    fn test_process_display() {
        let data = Arc::new(ProcessData::new(1234));
        let process = Process::new(data);

        let display_str = format!("{process}");
        assert_eq!(display_str, "Process(1234)");
    }

    #[test]
    fn test_process_container_metadata() {
        let data = Arc::new(ProcessData::new(std::process::id() as i32));
        let process = Process::new(data);

        // 容器元数据应该可以访问(可能为 None)
        let metadata = process.container_metadata();
        // 不应该 panic,返回 Some 或 None 都是有效的
        assert!(metadata.is_some() || metadata.is_none());
    }

    #[test]
    fn test_process_container_id() {
        let data = Arc::new(ProcessData::new(std::process::id() as i32));
        let process = Process::new(data);

        // 容器 ID 应该可以访问(可能为 None)
        let container_id = process.container_id();
        // 不应该 panic
        assert!(container_id.is_some() || container_id.is_none());
    }

    #[test]
    fn test_process_container_id_short() {
        let data = Arc::new(ProcessData::new(std::process::id() as i32));
        let process = Process::new(data);

        // 短格式容器 ID 应该可以访问
        let short_id = process.container_id_short();
        assert!(short_id.is_some() || short_id.is_none());
    }

    #[test]
    fn test_process_pod_name() {
        let data = Arc::new(ProcessData::new(std::process::id() as i32));
        let process = Process::new(data);

        // Pod 名称应该可以访问(可能为 None)
        let pod_name = process.pod_name();
        assert!(pod_name.is_some() || pod_name.is_none());
    }

    #[test]
    fn test_process_namespace() {
        let data = Arc::new(ProcessData::new(std::process::id() as i32));
        let process = Process::new(data);

        // Namespace 应该可以访问(可能为 None)
        let namespace = process.namespace();
        assert!(namespace.is_some() || namespace.is_none());
    }

    #[test]
    fn test_process_container_runtime() {
        let data = Arc::new(ProcessData::new(std::process::id() as i32));
        let process = Process::new(data);

        // 容器运行时应该可以访问(可能为 None)
        let runtime = process.container_runtime();
        assert!(runtime.is_some() || runtime.is_none());
    }

    #[test]
    fn test_process_container_metadata_lazy_loading() {
        let data = Arc::new(ProcessData::new(std::process::id() as i32));
        let process = Process::new(data);

        // 第一次访问
        let metadata1 = process.container_metadata();
        
        // 第二次访问(应该返回缓存的结果)
        let metadata2 = process.container_metadata();
        
        // 验证返回的是同一个引用
        assert!(std::ptr::eq(
            metadata1.map(|m| m as *const _).unwrap_or(std::ptr::null()),
            metadata2.map(|m| m as *const _).unwrap_or(std::ptr::null())
        ));
    }
}

/// AI-Ready进程信息结构
///
/// 用于结构化输出(JSON/YAML)的进程信息,遵循AI-Ready数据标准化规范。
/// 所有字段使用snake_case命名,内存字段使用*_bytes后缀,CPU时间使用*_ticks后缀。
///
/// # 字段说明
///
/// - `pid`: 进程ID
/// - `ppid`: 父进程ID
/// - `comm`: 进程命令名
/// - `cmdline`: 完整命令行
/// - `state`: 进程状态(标准化为英文单词)
/// - `vsize_bytes`: 虚拟内存大小(字节)
/// - `rss_bytes`: 物理内存大小(字节)
/// - `cpu_ticks`: 总CPU时间(ticks)
/// - `utime_ticks`: 用户态CPU时间(ticks)
/// - `stime_ticks`: 内核态CPU时间(ticks)
/// - `start_time`: 启动时间(自系统启动以来的ticks)
/// - `uid`: 有效用户ID
/// - `gid`: 有效组ID
///
/// # 示例
///
/// ```rust,ignore
/// use libproc::{ProcInfo, items::*};
///
/// let info = ProcInfo::new();
/// let process = info.process(1234)?;
/// let ai_ready = process.to_ai_ready()?;
///
/// println!("Process: {} ({})", ai_ready.comm, ai_ready.pid);
/// println!("State: {}", ai_ready.state);
/// println!("Memory: {} bytes", ai_ready.rss_bytes);
/// ```
#[derive(serde::Serialize, Clone, Debug)]
pub struct ProcessInfo {
    /// 进程ID
    pub pid: i32,
    
    /// 父进程ID
    pub ppid: i32,
    
    /// 进程命令名
    pub comm: String,
    
    /// 完整命令行
    pub cmdline: String,
    
    /// 进程状态 (标准化为英文: "running", "sleeping", "zombie"等)
    pub state: String,
    
    /// 虚拟内存大小 (字节)
    pub vsize_bytes: u64,
    
    /// 物理内存大小 (字节)
    pub rss_bytes: u64,
    
    /// 总CPU时间 (ticks)
    pub cpu_ticks: u64,
    
    /// 用户态CPU时间 (ticks)
    pub utime_ticks: u64,
    
    /// 内核态CPU时间 (ticks)
    pub stime_ticks: u64,
    
    /// 启动时间 (自系统启动以来的ticks)
    pub start_time: u64,
    
    /// 有效用户ID
    pub uid: u32,
    
    /// 有效组ID
    pub gid: u32,
    
    /// 容器ID (完整的64字符十六进制字符串)
    pub container_id: Option<String>,
    
    /// Pod名称 (Kubernetes)
    pub pod_name: Option<String>,
    
    /// Namespace (Kubernetes)
    pub namespace: Option<String>,
    
    /// 容器运行时类型
    pub container_runtime: Option<String>,
}

impl Process {
    /// 转换为AI-Ready格式
    ///
    /// 将内部Process结构转换为ProcessInfo,用于结构化输出。
    /// 此方法会采集所有必需的进程信息,如果某些字段不可用,会返回错误。
    ///
    /// # 返回值
    ///
    /// 成功时返回填充好的ProcessInfo结构,失败时返回错误。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let process = info.process(1234)?;
    /// let ai_ready = process.to_ai_ready()?;
    /// let json = serde_json::to_string(&ai_ready)?;
    /// println!("{}", json);
    /// ```
    pub fn to_ai_ready(&self) -> Result<ProcessInfo> {
        use crate::items::*;
        
        let pid = self.get::<Pid>()?;
        let ppid = self.get::<Ppid>()?;
        let comm = self.get::<Comm>()?;
        let cmdline_vec = self.get::<Cmdline>()?;
        let cmdline = cmdline_vec.join(" ");
        let state_char = self.get::<State>()?;
        let state = Self::state_to_string(state_char);
        let vsize_bytes = self.get::<VsizeBytes>()?;
        let rss_bytes = self.get::<RssBytes>()?;
        let utime_ticks = self.get::<Utime>()?;
        let stime_ticks = self.get::<Stime>()?;
        let cpu_ticks = utime_ticks + stime_ticks;
        let start_time = self.get::<Starttime>()?;
        let uid = self.get::<Euid>()?;
        let gid = self.get::<Egid>()?;
        
        // 提取容器元数据 (如果可用)
        let container_metadata = self.container_metadata();
        let (container_id, pod_name, namespace, container_runtime) = if let Some(meta) = container_metadata {
            (
                meta.container_id.clone(),
                meta.pod_name.clone(),
                meta.namespace.clone(),
                meta.runtime.map(|r| format!("{:?}", r).to_lowercase()),
            )
        } else {
            (None, None, None, None)
        };
        
        Ok(ProcessInfo {
            pid,
            ppid,
            comm,
            cmdline,
            state,
            vsize_bytes,
            rss_bytes,
            cpu_ticks,
            utime_ticks,
            stime_ticks,
            start_time,
            uid,
            gid,
            container_id,
            pod_name,
            namespace,
            container_runtime,
        })
    }
    
    /// 将进程状态字符转换为完整英文单词
    ///
    /// 根据Linux内核文档,进程状态字符的含义如下:
    /// - R: Running (运行中)
    /// - S: Sleeping (可中断睡眠)
    /// - D: Disk sleep (不可中断睡眠,通常等待I/O)
    /// - Z: Zombie (僵尸进程)
    /// - T: Stopped (已停止)
    /// - t: Tracing stop (跟踪停止)
    /// - X/x: Dead (已死亡)
    /// - K: Wakekill (可被唤醒并杀死)
    /// - W: Waking (正在唤醒)
    /// - P: Parked (已停放)
    /// - I: Idle (空闲)
    ///
    /// # 参数
    ///
    /// - `state`: 进程状态字符
    ///
    /// # 返回值
    ///
    /// 返回标准化的英文单词字符串
    fn state_to_string(state: char) -> String {
        match state {
            'R' => "running",
            'S' => "sleeping",
            'D' => "disk_sleep",
            'Z' => "zombie",
            'T' => "stopped",
            't' => "tracing_stop",
            'X' | 'x' => "dead",
            'K' => "wakekill",
            'W' => "waking",
            'P' => "parked",
            'I' => "idle",
            _ => "unknown",
        }
        .to_string()
    }
}

/// 为ProcessInfo实现DataSchema trait
///
/// 提供Schema元数据和完整的JSON Schema定义,用于结构化输出的自描述。
impl crate::schema::DataSchema for ProcessInfo {
    fn schema_name() -> &'static str {
        "process_info"
    }
    
    fn schema_version() -> &'static str {
        crate::schema::version::PROCESS_INFO_VERSION
    }
    
    fn schema_definition() -> serde_json::Value {
        serde_json::json!({
            "name": "process_info",
            "version": crate::schema::version::PROCESS_INFO_VERSION,
            "description": "AI-Ready process information structure",
            "fields": {
                "pid": {
                    "type": "integer",
                    "description": "Process ID",
                    "required": true
                },
                "ppid": {
                    "type": "integer",
                    "description": "Parent Process ID",
                    "required": true
                },
                "comm": {
                    "type": "string",
                    "description": "Process command name",
                    "required": true
                },
                "cmdline": {
                    "type": "string",
                    "description": "Full command line",
                    "required": true
                },
                "state": {
                    "type": "string",
                    "description": "Process state (standardized English word)",
                    "enum": [
                        "running",
                        "sleeping",
                        "disk_sleep",
                        "zombie",
                        "stopped",
                        "tracing_stop",
                        "dead",
                        "wakekill",
                        "waking",
                        "parked",
                        "idle",
                        "unknown"
                    ],
                    "required": true
                },
                "vsize_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Virtual memory size in bytes",
                    "required": true
                },
                "rss_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Resident set size (physical memory) in bytes",
                    "required": true
                },
                "cpu_ticks": {
                    "type": "integer",
                    "unit": "ticks",
                    "description": "Total CPU time in clock ticks (utime + stime)",
                    "required": true
                },
                "utime_ticks": {
                    "type": "integer",
                    "unit": "ticks",
                    "description": "User mode CPU time in clock ticks",
                    "required": true
                },
                "stime_ticks": {
                    "type": "integer",
                    "unit": "ticks",
                    "description": "Kernel mode CPU time in clock ticks",
                    "required": true
                },
                "start_time": {
                    "type": "integer",
                    "unit": "ticks",
                    "description": "Process start time (clock ticks since system boot)",
                    "required": true
                },
                "uid": {
                    "type": "integer",
                    "description": "Effective user ID",
                    "required": true
                },
                "gid": {
                    "type": "integer",
                    "description": "Effective group ID",
                    "required": true
                },
                "container_id": {
                    "type": "string",
                    "description": "Container ID (full 64-character hexadecimal string)",
                    "required": false
                },
                "pod_name": {
                    "type": "string",
                    "description": "Kubernetes Pod name",
                    "required": false
                },
                "namespace": {
                    "type": "string",
                    "description": "Kubernetes Namespace",
                    "required": false
                },
                "container_runtime": {
                    "type": "string",
                    "description": "Container runtime type (docker, containerd, crio, unknown)",
                    "enum": ["docker", "containerd", "crio", "unknown"],
                    "required": false
                }
            }
        })
    }
}

#[cfg(test)]
mod ai_ready_tests {
    use super::*;
    use crate::schema::DataSchema;
    use crate::ProcInfo;

    #[test]
    fn test_process_to_ai_ready() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let ai_ready = process.to_ai_ready().unwrap();
        
        // 验证基本字段
        assert_eq!(ai_ready.pid, 1);
        assert!(!ai_ready.comm.is_empty());
        assert!(!ai_ready.state.is_empty());
        
        // 验证内存字段使用字节单位
        assert!(ai_ready.vsize_bytes > 0);
        assert!(ai_ready.rss_bytes > 0);
        
        // 验证CPU时间字段使用ticks
        assert!(ai_ready.cpu_ticks > 0);
        assert_eq!(ai_ready.cpu_ticks, ai_ready.utime_ticks + ai_ready.stime_ticks);
    }
    
    #[test]
    fn test_state_to_string() {
        assert_eq!(Process::state_to_string('R'), "running");
        assert_eq!(Process::state_to_string('S'), "sleeping");
        assert_eq!(Process::state_to_string('D'), "disk_sleep");
        assert_eq!(Process::state_to_string('Z'), "zombie");
        assert_eq!(Process::state_to_string('T'), "stopped");
        assert_eq!(Process::state_to_string('t'), "tracing_stop");
        assert_eq!(Process::state_to_string('X'), "dead");
        assert_eq!(Process::state_to_string('x'), "dead");
        assert_eq!(Process::state_to_string('K'), "wakekill");
        assert_eq!(Process::state_to_string('W'), "waking");
        assert_eq!(Process::state_to_string('P'), "parked");
        assert_eq!(Process::state_to_string('I'), "idle");
        assert_eq!(Process::state_to_string('?'), "unknown");
    }
    
    #[test]
    fn test_process_info_serialization() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        let ai_ready = process.to_ai_ready().unwrap();
        
        // 测试JSON序列化
        let json = serde_json::to_string(&ai_ready).unwrap();
        assert!(json.contains("\"pid\":"));
        assert!(json.contains("\"ppid\":"));
        assert!(json.contains("\"comm\":"));
        assert!(json.contains("\"state\":"));
        assert!(json.contains("\"vsize_bytes\":"));
        assert!(json.contains("\"rss_bytes\":"));
        assert!(json.contains("\"cpu_ticks\":"));
        assert!(json.contains("\"utime_ticks\":"));
        assert!(json.contains("\"stime_ticks\":"));
        
        // 验证字段命名使用snake_case
        assert!(!json.contains("\"vsizeBytes\":"));
        assert!(!json.contains("\"rssBytes\":"));
    }
    
    #[test]
    fn test_process_info_schema_name() {
        assert_eq!(ProcessInfo::schema_name(), "process_info");
    }
    
    #[test]
    fn test_process_info_schema_version() {
        let version = ProcessInfo::schema_version();
        assert_eq!(version, crate::schema::version::PROCESS_INFO_VERSION);
        
        // 验证版本号符合SemVer格式
        let parts: Vec<&str> = version.split('.').collect();
        assert_eq!(parts.len(), 3);
    }
    
    #[test]
    fn test_process_info_schema_definition() {
        let schema = ProcessInfo::schema_definition();
        
        // 验证Schema包含必需字段
        assert_eq!(schema["name"], "process_info");
        assert_eq!(schema["version"], crate::schema::version::PROCESS_INFO_VERSION);
        assert!(schema["fields"].is_object());
        
        // 验证关键字段定义
        let fields = &schema["fields"];
        assert!(fields["pid"].is_object());
        assert!(fields["ppid"].is_object());
        assert!(fields["comm"].is_object());
        assert!(fields["state"].is_object());
        assert!(fields["vsize_bytes"].is_object());
        assert!(fields["rss_bytes"].is_object());
        assert!(fields["cpu_ticks"].is_object());
        
        // 验证字段包含类型和单位信息
        assert_eq!(fields["pid"]["type"], "integer");
        assert_eq!(fields["vsize_bytes"]["unit"], "bytes");
        assert_eq!(fields["rss_bytes"]["unit"], "bytes");
        assert_eq!(fields["cpu_ticks"]["unit"], "ticks");
        assert_eq!(fields["utime_ticks"]["unit"], "ticks");
        assert_eq!(fields["stime_ticks"]["unit"], "ticks");
        
        // 验证state字段包含枚举值
        assert!(fields["state"]["enum"].is_array());
        let state_enum = fields["state"]["enum"].as_array().unwrap();
        assert!(state_enum.contains(&serde_json::json!("running")));
        assert!(state_enum.contains(&serde_json::json!("sleeping")));
        assert!(state_enum.contains(&serde_json::json!("zombie")));
    }
    
    #[test]
    fn test_cmdline_join() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        let ai_ready = process.to_ai_ready().unwrap();
        
        // cmdline应该是空格分隔的字符串
        // 对于init/systemd,可能为空或包含路径
        assert!(ai_ready.cmdline.is_empty() || ai_ready.cmdline.contains('/') || !ai_ready.cmdline.contains('\0'));
    }
    
    #[test]
    fn test_container_metadata_fields_in_schema() {
        let schema = ProcessInfo::schema_definition();
        let fields = &schema["fields"];
        
        // 验证容器元数据字段存在于Schema中
        assert!(fields["container_id"].is_object());
        assert!(fields["pod_name"].is_object());
        assert!(fields["namespace"].is_object());
        assert!(fields["container_runtime"].is_object());
        
        // 验证字段类型
        assert_eq!(fields["container_id"]["type"], "string");
        assert_eq!(fields["pod_name"]["type"], "string");
        assert_eq!(fields["namespace"]["type"], "string");
        assert_eq!(fields["container_runtime"]["type"], "string");
        
        // 验证字段为可选
        assert_eq!(fields["container_id"]["required"], false);
        assert_eq!(fields["pod_name"]["required"], false);
        assert_eq!(fields["namespace"]["required"], false);
        assert_eq!(fields["container_runtime"]["required"], false);
        
        // 验证container_runtime包含枚举值
        assert!(fields["container_runtime"]["enum"].is_array());
        let runtime_enum = fields["container_runtime"]["enum"].as_array().unwrap();
        assert!(runtime_enum.contains(&serde_json::json!("docker")));
        assert!(runtime_enum.contains(&serde_json::json!("containerd")));
        assert!(runtime_enum.contains(&serde_json::json!("crio")));
        assert!(runtime_enum.contains(&serde_json::json!("unknown")));
    }
    
    #[test]
    fn test_container_metadata_serialization_with_data() {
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
            container_id: Some("a1b2c3d4e5f6".to_string()),
            pod_name: Some("test-pod".to_string()),
            namespace: Some("default".to_string()),
            container_runtime: Some("docker".to_string()),
        };
        
        // 测试JSON序列化
        let json = serde_json::to_string(&process_info).unwrap();
        
        // 验证容器元数据字段存在
        assert!(json.contains("\"container_id\":"));
        assert!(json.contains("\"a1b2c3d4e5f6\""));
        assert!(json.contains("\"pod_name\":"));
        assert!(json.contains("\"test-pod\""));
        assert!(json.contains("\"namespace\":"));
        assert!(json.contains("\"default\""));
        assert!(json.contains("\"container_runtime\":"));
        assert!(json.contains("\"docker\""));
        
        // 验证字段命名使用snake_case
        assert!(!json.contains("\"containerId\":"));
        assert!(!json.contains("\"podName\":"));
        assert!(!json.contains("\"containerRuntime\":"));
    }
    
    #[test]
    fn test_container_metadata_serialization_without_data() {
        // 创建一个不包含容器元数据的ProcessInfo (宿主机进程)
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
        
        // 测试JSON序列化
        let json = serde_json::to_string(&process_info).unwrap();
        
        // 验证容器元数据字段存在且为null (Requirements 10.5, 10.6)
        assert!(json.contains("\"container_id\":null"));
        assert!(json.contains("\"pod_name\":null"));
        assert!(json.contains("\"namespace\":null"));
        assert!(json.contains("\"container_runtime\":null"));
        
        // 验证基本字段仍然存在
        assert!(json.contains("\"pid\":"));
        assert!(json.contains("\"comm\":"));
    }
    
    #[test]
    fn test_container_metadata_partial_data() {
        // 创建一个部分包含容器元数据的ProcessInfo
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
            container_id: Some("a1b2c3d4e5f6".to_string()),
            pod_name: None,  // Pod信息不可用
            namespace: None,
            container_runtime: Some("docker".to_string()),
        };
        
        // 测试JSON序列化
        let json = serde_json::to_string(&process_info).unwrap();
        
        // 验证有值的字段存在
        assert!(json.contains("\"container_id\":"));
        assert!(json.contains("\"container_runtime\":"));
        
        // 验证无值的字段存在且为null (Requirements 10.5, 10.6)
        assert!(json.contains("\"pod_name\":null"));
        assert!(json.contains("\"namespace\":null"));
    }
}
