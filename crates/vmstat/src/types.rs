//! vmstat 核心类型定义

/// 显示单位
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayUnit {
    /// 1000 字节 (KB)
    Kilobyte,
    /// 1024 字节 (KiB)
    Kibibyte,
    /// 1000000 字节 (MB)
    Megabyte,
    /// 1048576 字节 (MiB)
    Mebibyte,
}

impl DisplayUnit {
    /// 从字符创建单位
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'k' => Some(Self::Kilobyte),
            'K' => Some(Self::Kibibyte),
            'm' => Some(Self::Megabyte),
            'M' => Some(Self::Mebibyte),
            _ => None,
        }
    }

    /// 获取除数（用于将 KB 转换为目标单位）
    pub fn divisor(&self) -> u64 {
        match self {
            Self::Kilobyte => 1,    // KB (已经是 KB)
            Self::Kibibyte => 1,    // KiB (需要特殊处理：KB * 1000 / 1024)
            Self::Megabyte => 1000, // MB
            Self::Mebibyte => 1024, // MiB
        }
    }

    /// 是否使用 1024 为基数
    pub fn is_binary(&self) -> bool {
        matches!(self, Self::Kibibyte | Self::Mebibyte)
    }

    /// 转换值（从 KB）
    pub fn convert_from_kb(&self, kb: u64) -> u64 {
        match self {
            Self::Kilobyte => kb,
            Self::Kibibyte => (kb * 1000) / 1024,
            Self::Megabyte => kb / 1000,
            Self::Mebibyte => (kb * 1000) / (1024 * 1024),
        }
    }
}

impl Default for DisplayUnit {
    fn default() -> Self {
        Self::Kibibyte // 默认使用 KiB (与原生 vmstat 一致)
    }
}

/// 输出模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// 默认 VM 统计
    Default,
    /// Fork 统计
    Forks,
    /// 内存统计表
    MemoryStats,
    /// 磁盘统计
    DiskStats,
    /// 磁盘统计摘要
    DiskSummary,
    /// 分区统计
    PartitionStats,
    /// Slab 信息
    SlabInfo,
}

impl Default for OutputMode {
    fn default() -> Self {
        Self::Default
    }
}

/// VM 统计数据
#[derive(Clone, Debug, Default)]
pub struct VmStats {
    /// 进程统计
    pub procs: ProcsStats,
    /// 内存统计
    pub memory: MemoryStats,
    /// 交换统计
    pub swap: SwapStats,
    /// IO 统计
    pub io: IoStats,
    /// 系统统计
    pub system: SystemStats,
    /// CPU 统计
    pub cpu: CpuStats,
}

/// 进程统计
#[derive(Clone, Debug, Default)]
pub struct ProcsStats {
    /// 运行中的进程数
    pub running: u64,
    /// 阻塞的进程数
    pub blocked: u64,
}

/// 内存统计
#[derive(Clone, Debug, Default)]
pub struct MemoryStats {
    /// 交换空间使用 (KB)
    pub swpd: u64,
    /// 空闲内存 (KB)
    pub free: u64,
    /// 缓冲区 (KB)
    pub buff: u64,
    /// 缓存 (KB)
    pub cache: u64,
    /// 非活跃内存 (KB)
    pub inactive: u64,
    /// 活跃内存 (KB)
    pub active: u64,
}

/// 交换统计
#[derive(Clone, Debug, Default)]
pub struct SwapStats {
    /// 换入 (KB/s)
    pub si: u64,
    /// 换出 (KB/s)
    pub so: u64,
}

/// IO 统计
#[derive(Clone, Debug, Default)]
pub struct IoStats {
    /// 从块设备读入的块数 (blocks/s)
    pub bi: u64,
    /// 写出到块设备的块数 (blocks/s)
    pub bo: u64,
}

/// 系统统计
#[derive(Clone, Debug, Default)]
pub struct SystemStats {
    /// 每秒中断数
    pub interrupts: u64,
    /// 每秒上下文切换数
    pub context_switches: u64,
}

/// CPU 统计
#[derive(Clone, Debug, Default)]
pub struct CpuStats {
    /// 用户态时间百分比
    pub us: u64,
    /// 系统态时间百分比
    pub sy: u64,
    /// 空闲时间百分比
    pub id: u64,
    /// 等待 IO 时间百分比
    pub wa: u64,
    /// 窃取时间百分比
    pub st: u64,
    /// Guest 时间百分比（运行虚拟机的时间）
    pub gu: u64,
}

/// 完整的系统统计信息（用于 -s 选项）
#[derive(Clone, Debug, Default)]
pub struct SystemStatsInfo {
    /// 总内存 (KB)
    pub mem_total: u64,
    /// 已用内存 (KB)
    pub mem_used: u64,
    /// 活跃内存 (KB)
    pub mem_active: u64,
    /// 非活跃内存 (KB)
    pub mem_inactive: u64,
    /// 空闲内存 (KB)
    pub mem_free: u64,
    /// 缓冲区内存 (KB)
    pub mem_buffer: u64,
    /// 交换缓存 (KB)
    pub swap_cache: u64,
    /// 总交换空间 (KB)
    pub swap_total: u64,
    /// 已用交换空间 (KB)
    pub swap_used: u64,
    /// 空闲交换空间 (KB)
    pub swap_free: u64,

    /// CPU 时间统计（jiffies）
    pub cpu_user: u64,
    pub cpu_nice: u64,
    pub cpu_system: u64,
    pub cpu_idle: u64,
    pub cpu_iowait: u64,
    pub cpu_irq: u64,
    pub cpu_softirq: u64,
    pub cpu_steal: u64,
    pub cpu_guest: u64,
    pub cpu_guest_nice: u64,

    /// IO 统计
    pub pages_paged_in: u64,
    pub pages_paged_out: u64,
    pub pages_swapped_in: u64,
    pub pages_swapped_out: u64,

    /// 系统统计
    pub interrupts: u64,
    pub context_switches: u64,
    pub boot_time: u64,
    pub forks: u64,
}

/// 磁盘统计
#[derive(Clone, Debug)]
pub struct DiskStats {
    /// 设备名
    pub device: String,
    /// 读操作数
    pub reads: u64,
    /// 合并读操作数
    pub reads_merged: u64,
    /// 读扇区数
    pub sectors_read: u64,
    /// 读时间（毫秒）
    pub read_time: u64,
    /// 写操作数
    pub writes: u64,
    /// 合并写操作数
    pub writes_merged: u64,
    /// 写扇区数
    pub sectors_written: u64,
    /// 写时间（毫秒）
    pub write_time: u64,
    /// 当前正在进行的 I/O 数
    pub io_in_progress: u64,
    /// I/O 时间（毫秒）
    pub io_time: u64,
    /// 加权 I/O 时间（毫秒）
    pub io_time_weighted: u64,
}

/// Slab 信息
#[derive(Clone, Debug)]
pub struct SlabInfo {
    /// 缓存名称
    pub name: String,
    /// 活跃对象数
    pub num_objs: u64,
    /// 总对象数
    pub total_objs: u64,
    /// 对象大小（字节）
    pub obj_size: u64,
    /// 每个 slab 的对象数
    pub objs_per_slab: u64,
}

impl SlabInfo {
    /// 创建新的 SlabInfo 实例
    pub fn new(name: String) -> Self {
        Self {
            name,
            num_objs: 0,
            total_objs: 0,
            obj_size: 0,
            objs_per_slab: 0,
        }
    }
}

impl DiskStats {
    /// 创建新的 DiskStats 实例
    pub fn new(device: String) -> Self {
        Self {
            device,
            reads: 0,
            reads_merged: 0,
            sectors_read: 0,
            read_time: 0,
            writes: 0,
            writes_merged: 0,
            sectors_written: 0,
            write_time: 0,
            io_in_progress: 0,
            io_time: 0,
            io_time_weighted: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_mode_default() {
        assert_eq!(OutputMode::default(), OutputMode::Default);
    }

    #[test]
    fn test_output_mode_equality() {
        assert_eq!(OutputMode::Default, OutputMode::Default);
        assert_ne!(OutputMode::Default, OutputMode::MemoryStats);
    }

    #[test]
    fn test_vmstats_default() {
        let stats = VmStats::default();
        assert_eq!(stats.procs.running, 0);
        assert_eq!(stats.procs.blocked, 0);
        assert_eq!(stats.memory.free, 0);
        assert_eq!(stats.cpu.us, 0);
        assert_eq!(stats.cpu.gu, 0);
    }

    #[test]
    fn test_procs_stats_default() {
        let procs = ProcsStats::default();
        assert_eq!(procs.running, 0);
        assert_eq!(procs.blocked, 0);
    }

    #[test]
    fn test_memory_stats_default() {
        let mem = MemoryStats::default();
        assert_eq!(mem.swpd, 0);
        assert_eq!(mem.free, 0);
        assert_eq!(mem.buff, 0);
        assert_eq!(mem.cache, 0);
        assert_eq!(mem.inactive, 0);
        assert_eq!(mem.active, 0);
    }

    #[test]
    fn test_swap_stats_default() {
        let swap = SwapStats::default();
        assert_eq!(swap.si, 0);
        assert_eq!(swap.so, 0);
    }

    #[test]
    fn test_io_stats_default() {
        let io = IoStats::default();
        assert_eq!(io.bi, 0);
        assert_eq!(io.bo, 0);
    }

    #[test]
    fn test_system_stats_default() {
        let sys = SystemStats::default();
        assert_eq!(sys.interrupts, 0);
        assert_eq!(sys.context_switches, 0);
    }

    #[test]
    fn test_cpu_stats_default() {
        let cpu = CpuStats::default();
        assert_eq!(cpu.us, 0);
        assert_eq!(cpu.sy, 0);
        assert_eq!(cpu.id, 0);
        assert_eq!(cpu.wa, 0);
        assert_eq!(cpu.st, 0);
        assert_eq!(cpu.gu, 0);
    }

    #[test]
    fn test_disk_stats_new() {
        let disk = DiskStats::new("sda".to_string());
        assert_eq!(disk.device, "sda");
        assert_eq!(disk.reads, 0);
        assert_eq!(disk.writes, 0);
    }

    #[test]
    fn test_disk_stats_clone() {
        let disk1 = DiskStats::new("sda".to_string());
        let disk2 = disk1.clone();
        assert_eq!(disk1.device, disk2.device);
        assert_eq!(disk1.reads, disk2.reads);
    }

    #[test]
    fn test_vmstats_clone() {
        let stats1 = VmStats::default();
        let stats2 = stats1.clone();
        assert_eq!(stats1.procs.running, stats2.procs.running);
        assert_eq!(stats1.memory.free, stats2.memory.free);
    }

    #[test]
    fn test_system_stats_info_default() {
        let stats = SystemStatsInfo::default();
        assert_eq!(stats.mem_total, 0);
        assert_eq!(stats.forks, 0);
    }

    // DisplayUnit tests
    #[test]
    fn test_display_unit_from_char_valid() {
        assert_eq!(DisplayUnit::from_char('k'), Some(DisplayUnit::Kilobyte));
        assert_eq!(DisplayUnit::from_char('K'), Some(DisplayUnit::Kibibyte));
        assert_eq!(DisplayUnit::from_char('m'), Some(DisplayUnit::Megabyte));
        assert_eq!(DisplayUnit::from_char('M'), Some(DisplayUnit::Mebibyte));
    }

    #[test]
    fn test_display_unit_from_char_invalid() {
        assert_eq!(DisplayUnit::from_char('x'), None);
        assert_eq!(DisplayUnit::from_char('g'), None);
        assert_eq!(DisplayUnit::from_char('G'), None);
        assert_eq!(DisplayUnit::from_char('1'), None);
        assert_eq!(DisplayUnit::from_char(' '), None);
    }

    #[test]
    fn test_display_unit_convert_from_kb_kilobyte() {
        let unit = DisplayUnit::Kilobyte;
        assert_eq!(unit.convert_from_kb(0), 0);
        assert_eq!(unit.convert_from_kb(1), 1);
        assert_eq!(unit.convert_from_kb(1000), 1000);
        assert_eq!(unit.convert_from_kb(1024), 1024);
    }

    #[test]
    fn test_display_unit_convert_from_kb_kibibyte() {
        let unit = DisplayUnit::Kibibyte;
        assert_eq!(unit.convert_from_kb(0), 0);
        assert_eq!(unit.convert_from_kb(1024), 1000);
        assert_eq!(unit.convert_from_kb(2048), 2000);
        assert_eq!(unit.convert_from_kb(10240), 10000);
    }

    #[test]
    fn test_display_unit_convert_from_kb_megabyte() {
        let unit = DisplayUnit::Megabyte;
        assert_eq!(unit.convert_from_kb(0), 0);
        assert_eq!(unit.convert_from_kb(1000), 1);
        assert_eq!(unit.convert_from_kb(2000), 2);
        assert_eq!(unit.convert_from_kb(1000000), 1000);
    }

    #[test]
    fn test_display_unit_convert_from_kb_mebibyte() {
        let unit = DisplayUnit::Mebibyte;
        assert_eq!(unit.convert_from_kb(0), 0);
        assert_eq!(unit.convert_from_kb(1048576), 1000);
        assert_eq!(unit.convert_from_kb(2097152), 2000);
    }

    #[test]
    fn test_display_unit_default() {
        assert_eq!(DisplayUnit::default(), DisplayUnit::Kibibyte);
    }
}
