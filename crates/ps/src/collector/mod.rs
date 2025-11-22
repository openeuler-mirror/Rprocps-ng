//! Collector 层：进程数据采集

pub mod process;
pub mod mapper;

pub use process::ProcessCollector;
pub use mapper::DataMapper;

/// 原始进程数据（从 libproc 获取）
#[derive(Debug, Clone)]
pub struct ProcessData {
    pub pid: i32,
    pub ppid: Option<i32>,
    pub comm: Option<String>,
    pub cmdline: Option<Vec<String>>,
    pub state: Option<String>,
    pub tty_nr: Option<i32>,
    pub uid: Option<u32>,
    pub euid: Option<u32>,
    pub gid: Option<u32>,
    pub egid: Option<u32>,
    // 更多字段...
}

/// 采集错误
#[derive(Debug)]
pub enum CollectionError {
    IoError(std::io::Error),
    ParseError(String),
    AccessDenied(i32),
}

impl std::fmt::Display for CollectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CollectionError::IoError(e) => write!(f, "IO error: {}", e),
            CollectionError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            CollectionError::AccessDenied(pid) => write!(f, "Access denied for PID {}", pid),
        }
    }
}

impl std::error::Error for CollectionError {}

impl From<std::io::Error> for CollectionError {
    fn from(e: std::io::Error) -> Self {
        CollectionError::IoError(e)
    }
}