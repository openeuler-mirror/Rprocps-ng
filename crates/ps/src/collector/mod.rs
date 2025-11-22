//! Collector 层：进程数据采集
//!
//! 负责使用 libproc 采集进程数据并转换为中间格式。

pub mod process;
pub mod mapper;

pub use process::ProcessCollector;
pub use mapper::DataMapper;

/// 原始进程数据（从 libproc 获取）
#[derive(Debug, Clone, Default)]
pub struct ProcessData {
    // 基本信息
    pub pid: i32,
    pub ppid: i32,
    pub pgid: i32,
    pub sid: i32,
    
    // 用户和组
    pub uid: u32,
    pub euid: u32,
    pub gid: u32,
    pub egid: u32,
    
    // 状态
    pub state: char,
    pub nice: i32,
    pub priority: i32,
    
    // 时间
    pub start_time: u64,
    pub utime: u64,
    pub stime: u64,
    pub cpu_time: u64,
    
    // 内存
    pub vsize: u64,
    pub rss: u64,
    
    // TTY
    pub tty_nr: i32,
    
    // 命令
    pub comm: String,
    pub cmdline: Vec<String>,
    pub exe: Option<String>,
    
    // 线程
    pub num_threads: i32,
    
    // 其他
    pub flags: u32,
}

/// 采集错误
#[derive(Debug)]
pub enum CollectionError {
    LibprocError(libproc::Error),
    IoError(std::io::Error),
    ParseError(String),
    AccessDenied(i32),
    ProcessNotFound(i32),
}

impl std::fmt::Display for CollectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CollectionError::LibprocError(e) => write!(f, "Libproc error: {}", e),
            CollectionError::IoError(e) => write!(f, "IO error: {}", e),
            CollectionError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            CollectionError::AccessDenied(pid) => write!(f, "Access denied for PID {}", pid),
            CollectionError::ProcessNotFound(pid) => write!(f, "Process {} not found", pid),
        }
    }
}

impl std::error::Error for CollectionError {}

impl From<std::io::Error> for CollectionError {
    fn from(e: std::io::Error) -> Self {
        CollectionError::IoError(e)
    }
}

impl From<libproc::Error> for CollectionError {
    fn from(e: libproc::Error) -> Self {
        CollectionError::LibprocError(e)
    }
}