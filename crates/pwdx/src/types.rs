//! pwdx 类型定义
//!
//! 定义 pwdx 使用的所有数据结构和类型

use std::fmt;

/// pwdx 配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 要查询的 PID 列表
    pub pids: Vec<i32>,
    
    /// 输出格式
    pub output_format: OutputFormat,
    
    /// 过滤选项
    pub filter_options: FilterOptions,
    
    /// 监控模式配置
    pub watch_mode: Option<WatchConfig>,
    
    /// 安静模式
    pub quiet: bool,
    
    /// 显示帮助
    pub help: bool,
    
    /// 显示版本
    pub version: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            pids: Vec::new(),
            output_format: OutputFormat::Standard,
            filter_options: FilterOptions::default(),
            watch_mode: None,
            quiet: false,
            help: false,
            version: false,
        }
    }
}

/// 输出格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// 标准格式: "pid: /path"
    Standard,
    
    /// JSON 格式
    Json,
    
    /// 表格格式
    Table,
    
    /// 简洁格式: 只输出路径
    PathOnly,
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Standard
    }
}

/// 过滤选项
#[derive(Debug, Clone, Default)]
pub struct FilterOptions {
    /// 只显示存在的进程
    pub only_existing: bool,
    
    /// 只显示有权限访问的进程
    pub only_accessible: bool,
    
    /// 路径前缀过滤
    pub path_prefix: Option<String>,
    
    /// 排序方式
    pub sort_by: SortBy,
}

/// 排序方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    /// 按 PID 排序（默认）
    #[default]
    Pid,
    
    /// 按路径排序
    Path,
    
    /// 不排序（保持输入顺序）
    None,
}

impl SortBy {
    /// 从字符串解析排序方式
    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "pid" => Ok(Self::Pid),
            "path" => Ok(Self::Path),
            "none" => Ok(Self::None),
            _ => Err(format!("Invalid sort option: {}", s)),
        }
    }
}

/// 监控模式配置
#[derive(Debug, Clone)]
pub struct WatchConfig {
    /// 刷新间隔（秒）
    pub interval: u64,
    
    /// 最大迭代次数（None 表示无限）
    pub max_iterations: Option<usize>,
    
    /// 清屏
    pub clear_screen: bool,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            interval: 1,
            max_iterations: None,
            clear_screen: false,
        }
    }
}

/// 查询结果
#[derive(Debug, Clone)]
pub enum CwdResult {
    /// 成功获取工作目录
    Success {
        pid: i32,
        cwd: String,
        metadata: CwdMetadata,
    },
    
    /// 进程不存在
    NotFound {
        pid: i32,
    },
    
    /// 权限不足
    PermissionDenied {
        pid: i32,
    },
    
    /// 符号链接无效
    InvalidSymlink {
        pid: i32,
        error: String,
    },
}

impl CwdResult {
    /// 获取 PID
    pub fn pid(&self) -> i32 {
        match self {
            Self::Success { pid, .. } => *pid,
            Self::NotFound { pid } => *pid,
            Self::PermissionDenied { pid } => *pid,
            Self::InvalidSymlink { pid, .. } => *pid,
        }
    }
    
    /// 是否成功
    pub fn is_success(&self) -> bool {
        matches!(self, Self::Success { .. })
    }
    
    /// 获取 CWD（如果成功）
    pub fn cwd(&self) -> Option<&str> {
        match self {
            Self::Success { cwd, .. } => Some(cwd),
            _ => None,
        }
    }
    
    /// 获取元数据（如果成功）
    #[allow(dead_code)]
    pub fn metadata(&self) -> Option<&CwdMetadata> {
        match self {
            Self::Success { metadata, .. } => Some(metadata),
            _ => None,
        }
    }
}

impl fmt::Display for CwdResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Success { pid, cwd, .. } => write!(f, "{}: {}", pid, cwd),
            Self::NotFound { pid } => write!(f, "{}: No such process", pid),
            Self::PermissionDenied { pid } => write!(f, "{}: Permission denied", pid),
            Self::InvalidSymlink { pid, error } => write!(f, "{}: {}", pid, error),
        }
    }
}

/// CWD 元数据
#[derive(Debug, Clone, Default)]
pub struct CwdMetadata {
    /// 进程命令名
    pub comm: Option<String>,
    
    /// 进程状态
    pub state: Option<char>,
    
    /// 是否是僵尸进程
    #[allow(dead_code)]
    pub is_zombie: bool,
}

impl CwdMetadata {
    /// 创建新的元数据
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::default()
    }
    
    /// 设置命令名
    #[allow(dead_code)]
    pub fn with_comm(mut self, comm: String) -> Self {
        self.comm = Some(comm);
        self
    }
    
    /// 设置状态
    #[allow(dead_code)]
    pub fn with_state(mut self, state: char) -> Self {
        self.state = Some(state);
        self.is_zombie = state == 'Z';
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(config.pids.is_empty());
        assert_eq!(config.output_format, OutputFormat::Standard);
        assert!(!config.quiet);
        assert!(!config.help);
        assert!(!config.version);
    }

    #[test]
    fn test_sort_by_from_str() {
        assert_eq!(SortBy::from_str("pid").unwrap(), SortBy::Pid);
        assert_eq!(SortBy::from_str("path").unwrap(), SortBy::Path);
        assert_eq!(SortBy::from_str("none").unwrap(), SortBy::None);
        assert_eq!(SortBy::from_str("PID").unwrap(), SortBy::Pid);
        assert!(SortBy::from_str("invalid").is_err());
    }

    #[test]
    fn test_cwd_result_pid() {
        let result = CwdResult::Success {
            pid: 1234,
            cwd: "/home/user".to_string(),
            metadata: CwdMetadata::new(),
        };
        assert_eq!(result.pid(), 1234);
        
        let result = CwdResult::NotFound { pid: 5678 };
        assert_eq!(result.pid(), 5678);
    }

    #[test]
    fn test_cwd_result_is_success() {
        let result = CwdResult::Success {
            pid: 1234,
            cwd: "/home/user".to_string(),
            metadata: CwdMetadata::new(),
        };
        assert!(result.is_success());
        
        let result = CwdResult::NotFound { pid: 5678 };
        assert!(!result.is_success());
    }

    #[test]
    fn test_cwd_result_cwd() {
        let result = CwdResult::Success {
            pid: 1234,
            cwd: "/home/user".to_string(),
            metadata: CwdMetadata::new(),
        };
        assert_eq!(result.cwd(), Some("/home/user"));
        
        let result = CwdResult::NotFound { pid: 5678 };
        assert_eq!(result.cwd(), None);
    }

    #[test]
    fn test_cwd_metadata() {
        let metadata = CwdMetadata::new()
            .with_comm("bash".to_string())
            .with_state('R');
        
        assert_eq!(metadata.comm, Some("bash".to_string()));
        assert_eq!(metadata.state, Some('R'));
        assert!(!metadata.is_zombie);
        
        let metadata = CwdMetadata::new().with_state('Z');
        assert!(metadata.is_zombie);
    }

    #[test]
    fn test_watch_config_default() {
        let config = WatchConfig::default();
        assert_eq!(config.interval, 1);
        assert_eq!(config.max_iterations, None);
        assert!(!config.clear_screen);
    }
}