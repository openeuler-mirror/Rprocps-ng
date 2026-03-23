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
    ContainerId,
    PodName,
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
            "CTID" => Some(Self::ContainerId),
            "POD" => Some(Self::PodName),
            _ => None,
        }
    }

    /// 获取所有可用字段名
    pub fn all_field_names() -> &'static [&'static str] {
        &[
            "PID", "USER", "PR", "NI", "VIRT", "RES", "SHR", "S", "%CPU", "%MEM", "TIME+",
            "COMMAND", "CTID", "POD",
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
    /// 容器 ID (短格式, 前 12 字符)
    pub container_id: Option<String>,
    /// Pod 名称
    pub pod_name: Option<String>,
    /// Kubernetes Namespace
    pub namespace: Option<String>,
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
            container_id: None,
            pod_name: None,
            namespace: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // RunMode 测试
    #[test]
    fn test_run_mode_default() {
        assert_eq!(RunMode::default(), RunMode::Interactive);
    }

    // SortKey 测试
    #[test]
    fn test_sort_key_default() {
        assert_eq!(SortKey::default(), SortKey::Cpu);
    }

    #[test]
    fn test_sort_key_from_field_name_valid() {
        assert_eq!(SortKey::from_field_name("PID"), Some(SortKey::Pid));
        assert_eq!(SortKey::from_field_name("USER"), Some(SortKey::User));
        assert_eq!(SortKey::from_field_name("PR"), Some(SortKey::Priority));
        assert_eq!(SortKey::from_field_name("NI"), Some(SortKey::Nice));
        assert_eq!(SortKey::from_field_name("VIRT"), Some(SortKey::Virt));
        assert_eq!(SortKey::from_field_name("RES"), Some(SortKey::Res));
        assert_eq!(SortKey::from_field_name("SHR"), Some(SortKey::Shr));
        assert_eq!(SortKey::from_field_name("S"), Some(SortKey::State));
        assert_eq!(SortKey::from_field_name("%CPU"), Some(SortKey::Cpu));
        assert_eq!(SortKey::from_field_name("%MEM"), Some(SortKey::Mem));
        assert_eq!(SortKey::from_field_name("TIME+"), Some(SortKey::Time));
        assert_eq!(SortKey::from_field_name("COMMAND"), Some(SortKey::Command));
    }

    #[test]
    fn test_sort_key_from_field_name_case_insensitive() {
        assert_eq!(SortKey::from_field_name("pid"), Some(SortKey::Pid));
        assert_eq!(SortKey::from_field_name("user"), Some(SortKey::User));
        assert_eq!(SortKey::from_field_name("command"), Some(SortKey::Command));
    }

    #[test]
    fn test_sort_key_from_field_name_invalid() {
        assert_eq!(SortKey::from_field_name("INVALID"), None);
        assert_eq!(SortKey::from_field_name(""), None);
        assert_eq!(SortKey::from_field_name("CPU"), None); // 需要 %CPU
    }

    #[test]
    fn test_sort_key_all_field_names() {
        let names = SortKey::all_field_names();
        assert_eq!(names.len(), 14);
        assert!(names.contains(&"PID"));
        assert!(names.contains(&"USER"));
        assert!(names.contains(&"%CPU"));
        assert!(names.contains(&"%MEM"));
        assert!(names.contains(&"COMMAND"));
        assert!(names.contains(&"CTID"));
        assert!(names.contains(&"POD"));
    }

    // MemoryScale 测试
    #[test]
    fn test_memory_scale_default() {
        assert_eq!(MemoryScale::default(), MemoryScale::Kibibytes);
    }

    #[test]
    fn test_memory_scale_from_char_valid() {
        assert_eq!(MemoryScale::from_char('k'), Some(MemoryScale::Kibibytes));
        assert_eq!(MemoryScale::from_char('m'), Some(MemoryScale::Mebibytes));
        assert_eq!(MemoryScale::from_char('g'), Some(MemoryScale::Gibibytes));
        assert_eq!(MemoryScale::from_char('t'), Some(MemoryScale::Tebibytes));
        assert_eq!(MemoryScale::from_char('p'), Some(MemoryScale::Pebibytes));
        assert_eq!(MemoryScale::from_char('e'), Some(MemoryScale::Exbibytes));
    }

    #[test]
    fn test_memory_scale_from_char_case_insensitive() {
        assert_eq!(MemoryScale::from_char('K'), Some(MemoryScale::Kibibytes));
        assert_eq!(MemoryScale::from_char('M'), Some(MemoryScale::Mebibytes));
        assert_eq!(MemoryScale::from_char('G'), Some(MemoryScale::Gibibytes));
    }

    #[test]
    fn test_memory_scale_from_char_invalid() {
        assert_eq!(MemoryScale::from_char('x'), None);
        assert_eq!(MemoryScale::from_char('0'), None);
        assert_eq!(MemoryScale::from_char(' '), None);
    }

    #[test]
    fn test_memory_scale_divisor() {
        assert_eq!(MemoryScale::Kibibytes.divisor(), 1);
        assert_eq!(MemoryScale::Mebibytes.divisor(), 1024);
        assert_eq!(MemoryScale::Gibibytes.divisor(), 1024 * 1024);
        assert_eq!(MemoryScale::Tebibytes.divisor(), 1024 * 1024 * 1024);
        assert_eq!(MemoryScale::Pebibytes.divisor(), 1024 * 1024 * 1024 * 1024);
        assert_eq!(
            MemoryScale::Exbibytes.divisor(),
            1024 * 1024 * 1024 * 1024 * 1024
        );
    }

    // TaskStats 测试
    #[test]
    fn test_task_stats_default() {
        let stats = TaskStats::default();
        assert_eq!(stats.total, 0);
        assert_eq!(stats.running, 0);
        assert_eq!(stats.sleeping, 0);
        assert_eq!(stats.stopped, 0);
        assert_eq!(stats.zombie, 0);
    }

    // CpuStats 测试
    #[test]
    fn test_cpu_stats_default() {
        let stats = CpuStats::default();
        assert_eq!(stats.us, 0.0);
        assert_eq!(stats.sy, 0.0);
        assert_eq!(stats.ni, 0.0);
        assert_eq!(stats.id, 0.0);
        assert_eq!(stats.wa, 0.0);
        assert_eq!(stats.hi, 0.0);
        assert_eq!(stats.si, 0.0);
        assert_eq!(stats.st, 0.0);
    }

    // MemoryStats 测试
    #[test]
    fn test_memory_stats_default() {
        let stats = MemoryStats::default();
        assert_eq!(stats.total, 0);
        assert_eq!(stats.free, 0);
        assert_eq!(stats.used, 0);
        assert_eq!(stats.buff_cache, 0);
    }

    // SwapStats 测试
    #[test]
    fn test_swap_stats_default() {
        let stats = SwapStats::default();
        assert_eq!(stats.total, 0);
        assert_eq!(stats.free, 0);
        assert_eq!(stats.used, 0);
        assert_eq!(stats.avail_mem, 0);
    }

    // SystemSummary 测试
    #[test]
    fn test_system_summary_default() {
        let summary = SystemSummary::default();
        assert_eq!(summary.current_time, "");
        assert_eq!(summary.uptime, Duration::ZERO);
        assert_eq!(summary.users, 0);
        assert_eq!(summary.load_average, (0.0, 0.0, 0.0));
    }

    // ProcessInfo 测试
    #[test]
    fn test_process_info_default() {
        let info = ProcessInfo::default();
        assert_eq!(info.pid, 0);
        assert_eq!(info.user, "");
        assert_eq!(info.priority, 0);
        assert_eq!(info.nice, 0);
        assert_eq!(info.virt, 0);
        assert_eq!(info.res, 0);
        assert_eq!(info.shr, 0);
        assert_eq!(info.state, 'S');
        assert_eq!(info.cpu_percent, 0.0);
        assert_eq!(info.mem_percent, 0.0);
        assert_eq!(info.time, Duration::ZERO);
        assert_eq!(info.command, "");
        assert!(info.cmdline.is_empty());
    }
}
