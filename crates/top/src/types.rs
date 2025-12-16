//! top 核心类型定义

use std::time::Duration;

/// 运行模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunMode {
    /// 交互模式（默认）
    #[default]
    Interactive,
    /// 批处理模式
    Batch,
}

/// 排序键
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortKey {
    Pid,
    User,
    Priority,
    Nice,
    Virt,
    Res,
    Shr,
    State,
    #[default]
    Cpu,
    Mem,
    Time,
    Command,
}

impl SortKey {
    /// 从字段名解析排序键
    pub fn from_field_name(name: &str) -> Option<Self> {
        match name.to_uppercase().as_str() {
            "PID" => Some(Self::Pid),
            "USER" => Some(Self::User),
            "PR" => Some(Self::Priority),
            "NI" => Some(Self::Nice),
            "VIRT" => Some(Self::Virt),
            "RES" => Some(Self::Res),
            "SHR" => Some(Self::Shr),
            "S" => Some(Self::State),
            "%CPU" => Some(Self::Cpu),
            "%MEM" => Some(Self::Mem),
            "TIME+" => Some(Self::Time),
            "COMMAND" => Some(Self::Command),
            _ => None,
        }
    }

    /// 获取所有可用字段名
    pub fn all_field_names() -> &'static [&'static str] {
        &[
            "PID", "USER", "PR", "NI", "VIRT", "RES", "SHR", "S", "%CPU", "%MEM", "TIME+",
            "COMMAND",
        ]
    }
}

/// 内存单位
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MemoryScale {
    #[default]
    Kibibytes, // k
    Mebibytes, // m
    Gibibytes, // g
    Tebibytes, // t
    Pebibytes, // p
    Exbibytes, // e (仅摘要区)
}

impl MemoryScale {
    /// 从字符解析内存单位
    pub fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_lowercase() {
            'k' => Some(Self::Kibibytes),
            'm' => Some(Self::Mebibytes),
            'g' => Some(Self::Gibibytes),
            't' => Some(Self::Tebibytes),
            'p' => Some(Self::Pebibytes),
            'e' => Some(Self::Exbibytes),
            _ => None,
        }
    }

    /// 获取除数（从 KiB 转换）
    pub fn divisor(&self) -> u64 {
        match self {
            Self::Kibibytes => 1,
            Self::Mebibytes => 1024,
            Self::Gibibytes => 1024 * 1024,
            Self::Tebibytes => 1024 * 1024 * 1024,
            Self::Pebibytes => 1024 * 1024 * 1024 * 1024,
            Self::Exbibytes => 1024 * 1024 * 1024 * 1024 * 1024,
        }
    }
}

/// 任务统计
#[derive(Clone, Debug, Default)]
pub struct TaskStats {
    pub total: u32,
    pub running: u32,
    pub sleeping: u32,
    pub stopped: u32,
    pub zombie: u32,
}

/// CPU 统计（百分比）
#[derive(Clone, Debug, Default)]
pub struct CpuStats {
    /// 用户态
    pub us: f64,
    /// 系统态
    pub sy: f64,
    /// nice 进程
    pub ni: f64,
    /// 空闲
    pub id: f64,
    /// I/O 等待
    pub wa: f64,
    /// 硬中断
    pub hi: f64,
    /// 软中断
    pub si: f64,
    /// 虚拟机偷取
    pub st: f64,
}

/// 内存统计（KiB）
#[derive(Clone, Debug, Default)]
pub struct MemoryStats {
    pub total: u64,
    pub free: u64,
    pub used: u64,
    pub buff_cache: u64,
}

/// 交换统计（KiB）
#[derive(Clone, Debug, Default)]
pub struct SwapStats {
    pub total: u64,
    pub free: u64,
    pub used: u64,
    pub avail_mem: u64,
}

/// 系统摘要
#[derive(Clone, Debug, Default)]
pub struct SystemSummary {
    /// 当前时间字符串
    pub current_time: String,
    /// 运行时间
    pub uptime: Duration,
    /// 用户数
    pub users: u32,
    /// 负载平均值 (1分钟, 5分钟, 15分钟)
    pub load_average: (f64, f64, f64),
    /// 任务统计
    pub tasks: TaskStats,
    /// CPU 统计
    pub cpu: CpuStats,
    /// 内存统计
    pub memory: MemoryStats,
    /// 交换统计
    pub swap: SwapStats,
}

/// 进程信息
#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub pid: i32,
    pub user: String,
    pub priority: i32,
    pub nice: i32,
    /// 虚拟内存 (KiB)
    pub virt: u64,
    /// 常驻内存 (KiB)
    pub res: u64,
    /// 共享内存 (KiB)
    pub shr: u64,
    pub state: char,
    pub cpu_percent: f64,
    pub mem_percent: f64,
    pub time: Duration,
    pub command: String,
    pub cmdline: Vec<String>,
}

impl Default for ProcessInfo {
    fn default() -> Self {
        Self {
            pid: 0,
            user: String::new(),
            priority: 0,
            nice: 0,
            virt: 0,
            res: 0,
            shr: 0,
            state: 'S',
            cpu_percent: 0.0,
            mem_percent: 0.0,
            time: Duration::ZERO,
            command: String::new(),
            cmdline: Vec::new(),
        }
    }
}
