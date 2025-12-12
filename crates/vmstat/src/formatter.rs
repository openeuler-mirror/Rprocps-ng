//! 输出格式化模块
//!
//! 负责将 VM 统计信息格式化为用户可读的输出

use crate::types::*;
use chrono::Local;

/// Vmstat 输出格式化器
pub struct VmstatFormatter {
    /// 输出模式
    mode: OutputMode,
    /// 是否使用宽格式
    wide: bool,
    /// 是否显示时间戳
    timestamp: bool,
    /// 是否显示活跃/非活跃内存
    active: bool,
    /// 显示单位
    unit: DisplayUnit,
}

impl VmstatFormatter {
    /// 创建新的格式化器
    pub fn new(mode: OutputMode, wide: bool, timestamp: bool, active: bool, unit: DisplayUnit) -> Self {
        Self {
            mode,
            wide,
            timestamp,
            active,
            unit,
        }
    }

    /// 转换内存值（从 KB 到目标单位）
    fn convert_memory(&self, kb: u64) -> u64 {
        self.unit.convert_from_kb(kb)
    }

    /// 格式化标题
    pub fn format_header(&self) -> String {
        match self.mode {
            OutputMode::Default => self.format_default_header(),
            OutputMode::MemoryStats => String::new(), // 内存统计表不需要标题
            OutputMode::DiskStats => self.format_disk_header(),
            OutputMode::DiskSummary => self.format_disk_summary_header(),
            OutputMode::PartitionStats => self.format_partition_header(),
            OutputMode::SlabInfo => String::from("Cache                       Num  Total   Size  Pages"),
            OutputMode::Forks => String::new(), // forks 模式不需要标题
        }
    }

    /// 格式化 VM 统计
    pub fn format_vmstats(&self, stats: &VmStats, show_active: bool) -> String {
        let mut output = String::new();

        // 转换内存值
        let swpd = self.convert_memory(stats.memory.swpd);
        let free = self.convert_memory(stats.memory.free);
        let buff = self.convert_memory(stats.memory.buff);
        let cache = self.convert_memory(stats.memory.cache);
        let inactive = self.convert_memory(stats.memory.inactive);
        let active = self.convert_memory(stats.memory.active);

        if self.wide {
            // 宽格式
            if show_active {
                output.push_str(&format!(
                    "{:>2} {:>2} {:>11} {:>11} {:>11} {:>11} {:>4} {:>4} {:>5} {:>5} {:>5} {:>5} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2}",
                    stats.procs.running,
                    stats.procs.blocked,
                    swpd,
                    free,
                    inactive,
                    active,
                    stats.swap.si,
                    stats.swap.so,
                    stats.io.bi,
                    stats.io.bo,
                    stats.system.interrupts,
                    stats.system.context_switches,
                    stats.cpu.us,
                    stats.cpu.sy,
                    stats.cpu.id,
                    stats.cpu.wa,
                    stats.cpu.st,
                    stats.cpu.gu,
                ));
            } else {
                output.push_str(&format!(
                    "{:>2} {:>2} {:>11} {:>11} {:>11} {:>11} {:>9} {:>9} {:>5} {:>5} {:>5} {:>5} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2}",
                    stats.procs.running,
                    stats.procs.blocked,
                    swpd,
                    free,
                    buff,
                    cache,
                    stats.swap.si,
                    stats.swap.so,
                    stats.io.bi,
                    stats.io.bo,
                    stats.system.interrupts,
                    stats.system.context_switches,
                    stats.cpu.us,
                    stats.cpu.sy,
                    stats.cpu.id,
                    stats.cpu.wa,
                    stats.cpu.st,
                    stats.cpu.gu,
                ));
            }
        } else {
            // 标准格式
            if show_active {
                output.push_str(&format!(
                    "{:>2} {:>2} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>4} {:>4} {:>5} {:>5} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2}",
                    stats.procs.running,
                    stats.procs.blocked,
                    swpd,
                    free,
                    inactive,
                    active,
                    stats.swap.si,
                    stats.swap.so,
                    stats.io.bi,
                    stats.io.bo,
                    stats.system.interrupts,
                    stats.system.context_switches,
                    stats.cpu.us,
                    stats.cpu.sy,
                    stats.cpu.id,
                    stats.cpu.wa,
                    stats.cpu.st,
                    stats.cpu.gu,
                ));
            } else {
                output.push_str(&format!(
                    "{:>2} {:>2} {:>6} {:>6} {:>6} {:>6} {:>4} {:>4} {:>5} {:>5} {:>5} {:>5} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2}",
                    stats.procs.running,
                    stats.procs.blocked,
                    swpd,
                    free,
                    buff,
                    cache,
                    stats.swap.si,
                    stats.swap.so,
                    stats.io.bi,
                    stats.io.bo,
                    stats.system.interrupts,
                    stats.system.context_switches,
                    stats.cpu.us,
                    stats.cpu.sy,
                    stats.cpu.id,
                    stats.cpu.wa,
                    stats.cpu.st,
                    stats.cpu.gu,
                ));
            }
        }

        // 添加时间戳（如果需要）- 放在行尾
        if self.timestamp {
            output.push(' ');
            output.push_str(&self.format_timestamp());
        }

        output
    }

    /// 格式化内存统计表
    pub fn format_memory_stats(&self, stats: &[(String, u64)]) -> String {
        let mut output = String::new();

        for (name, value) in stats {
            output.push_str(&format!("{:>20}: {:>12} kB\n", name, value));
        }

        output
    }

    /// 格式化磁盘统计
    pub fn format_disk_stats(&self, stats: &[DiskStats]) -> String {
        let mut output = String::new();

        for disk in stats {
            output.push_str(&format!(
                "{:<6} {:>7} {:>6} {:>7} {:>7} {:>7} {:>6} {:>7} {:>7} {:>6} {:>6}\n",
                disk.device,
                disk.reads,
                disk.reads_merged,
                disk.sectors_read,
                disk.read_time,
                disk.writes,
                disk.writes_merged,
                disk.sectors_written,
                disk.write_time,
                disk.io_in_progress,
                disk.io_time / 1000,  // io_time 转换为秒
            ));
        }

        output
    }

    /// 格式化 fork 统计
    ///
    /// 显示自系统启动以来的 fork 总数
    pub fn format_forks(&self, forks: u64) -> String {
        format!("{:>13} forks", forks)
    }

    /// 格式化 slab 信息
    ///
    /// 显示 slab 缓存信息
    pub fn format_slab_info(&self, slabs: &[SlabInfo]) -> String {
        let mut output = String::new();
        let header = "Cache                       Num  Total   Size  Pages";

        for (i, slab) in slabs.iter().enumerate() {
            // 每 22 行重复一次标题（与原生 vmstat 一致）
            if i > 0 && i % 22 == 0 {
                output.push_str(header);
                output.push('\n');
            }

            output.push_str(&format!(
                "{:<27} {:>4} {:>6} {:>6} {:>6}\n",
                slab.name,
                slab.num_objs,
                slab.total_objs,
                slab.obj_size,
                slab.objs_per_slab,
            ));
        }

        output
    }

    /// 格式化时间戳
    pub fn format_timestamp(&self) -> String {
        let now = Local::now();
        now.format("%Y-%m-%d %H:%M:%S").to_string()
    }

    /// 格式化默认模式标题
    fn format_default_header(&self) -> String {
        let mut header = String::new();

        if self.wide {
            // 宽格式标题
            if self.active {
                header.push_str("--procs-- -----------------------memory---------------------- ---swap-- -----io---- -system-- ----------cpu----------");
                if self.timestamp {
                    header.push_str(" -----timestamp-----");
                }
                header.push('\n');
                header.push_str("   r    b         swpd         free        inact       active   si   so    bi    bo   in   cs  us  sy  id  wa  st  gu");
                if self.timestamp {
                    header.push_str("                 CST");
                }
            } else {
                header.push_str("--procs-- -----------------------memory---------------------- ---swap-- -----io---- -system-- ----------cpu----------");
                if self.timestamp {
                    header.push_str(" -----timestamp-----");
                }
                header.push('\n');
                header.push_str("   r    b         swpd         free         buff        cache   si   so    bi    bo   in   cs  us  sy  id  wa  st  gu");
                if self.timestamp {
                    header.push_str("                 CST");
                }
            }
        } else {
            // 标准格式标题
            if self.active {
                header.push_str("procs -----------memory---------- ---swap-- -----io---- -system-- -------cpu-------");
                if self.timestamp {
                    header.push_str(" -----timestamp-----");
                }
                header.push('\n');
                header.push_str(" r  b   swpd   free  inact active   si   so    bi    bo   in   cs us sy id wa st gu");
                if self.timestamp {
                    header.push_str("                 CST");
                }
            } else {
                header.push_str("procs -----------memory---------- ---swap-- -----io---- -system-- -------cpu-------");
                if self.timestamp {
                    header.push_str(" -----timestamp-----");
                }
                header.push('\n');
                header.push_str(" r  b   swpd   free   buff  cache   si   so    bi    bo   in   cs us sy id wa st gu");
                if self.timestamp {
                    header.push_str("                 CST");
                }
            }
        }

        header
    }

    /// 格式化磁盘统计标题
    fn format_disk_header(&self) -> String {
        String::from("disk- ------------reads------------ ------------writes----------- -----IO------\n       total merged sectors      ms  total merged sectors      ms    cur    sec")
    }

    /// 格式化磁盘统计摘要标题
    fn format_disk_summary_header(&self) -> String {
        String::from("           total merged     sectors      ms  total merged     sectors      ms    cur    sec")
    }

    /// 格式化分区统计标题
    fn format_partition_header(&self) -> String {
        String::from("partition      reads   read sectors  writes    requested writes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_vmstats() -> VmStats {
        VmStats {
            procs: ProcsStats {
                running: 2,
                blocked: 0,
            },
            memory: MemoryStats {
                swpd: 1024,
                free: 4096000,
                buff: 512000,
                cache: 2048000,
                inactive: 1024000,
                active: 3072000,
            },
            swap: SwapStats { si: 0, so: 0 },
            io: IoStats { bi: 100, bo: 200 },
            system: SystemStats {
                interrupts: 1000,
                context_switches: 5000,
            },
            cpu: CpuStats {
                us: 10,
                sy: 5,
                id: 80,
                wa: 3,
                st: 2,
                gu: 0,
            },
        }
    }

    #[test]
    fn test_formatter_new() {
        let formatter = VmstatFormatter::new(OutputMode::Default, false, false, false, DisplayUnit::default());
        assert_eq!(formatter.mode, OutputMode::Default);
        assert!(!formatter.wide);
        assert!(!formatter.timestamp);
    }

    #[test]
    fn test_format_default_header() {
        let formatter = VmstatFormatter::new(OutputMode::Default, false, false, false, DisplayUnit::default());
        let header = formatter.format_header();
        
        assert!(header.contains("procs"));
        assert!(header.contains("memory"));
        assert!(header.contains("swap"));
        assert!(header.contains("io"));
        assert!(header.contains("system"));
        assert!(header.contains("cpu"));
    }

    #[test]
    fn test_format_default_header_wide() {
        let formatter = VmstatFormatter::new(OutputMode::Default, true, false, false, DisplayUnit::default());
        let header = formatter.format_header();
        
        assert!(header.contains("procs"));
        assert!(header.contains("memory"));
        assert!(header.contains("buff"));
        assert!(header.contains("cache"));
    }

    #[test]
    fn test_format_vmstats_standard() {
        let formatter = VmstatFormatter::new(OutputMode::Default, false, false, false, DisplayUnit::default());
        let stats = create_test_vmstats();
        let output = formatter.format_vmstats(&stats, false);
        
        // 检查输出包含关键数值
        assert!(output.contains("2")); // running
        assert!(output.contains("0")); // blocked
    }

    #[test]
    fn test_format_vmstats_wide() {
        let formatter = VmstatFormatter::new(OutputMode::Default, true, false, false, DisplayUnit::default());
        let stats = create_test_vmstats();
        let output = formatter.format_vmstats(&stats, false);
        
        // 宽格式应该有更多空间
        assert!(!output.is_empty());
    }

    #[test]
    fn test_format_vmstats_with_active() {
        let formatter = VmstatFormatter::new(OutputMode::Default, false, false, true, DisplayUnit::default());
        let stats = create_test_vmstats();
        let output = formatter.format_vmstats(&stats, true);
        
        // 应该包含活跃/非活跃内存
        assert!(!output.is_empty());
    }

    #[test]
    fn test_format_vmstats_with_timestamp() {
        let formatter = VmstatFormatter::new(OutputMode::Default, false, true, false, DisplayUnit::default());
        let stats = create_test_vmstats();
        let output = formatter.format_vmstats(&stats, false);
        
        // 应该包含时间戳
        assert!(output.contains("-")); // 日期分隔符
        assert!(output.contains(":")); // 时间分隔符
    }

    #[test]
    fn test_format_memory_stats() {
        let formatter = VmstatFormatter::new(OutputMode::MemoryStats, false, false, false, DisplayUnit::default());
        let stats = vec![
            ("MemTotal".to_string(), 16000000),
            ("MemFree".to_string(), 4000000),
            ("Buffers".to_string(), 500000),
        ];
        
        let output = formatter.format_memory_stats(&stats);
        
        assert!(output.contains("MemTotal"));
        assert!(output.contains("MemFree"));
        assert!(output.contains("Buffers"));
        assert!(output.contains("16000000"));
    }

    #[test]
    fn test_format_disk_stats() {
        let formatter = VmstatFormatter::new(OutputMode::DiskStats, false, false, false, DisplayUnit::default());
        let stats = vec![DiskStats {
            device: "sda".to_string(),
            reads: 1000,
            reads_merged: 100,
            sectors_read: 50000,
            read_time: 5000,
            writes: 2000,
            writes_merged: 200,
            sectors_written: 100000,
            write_time: 10000,
            io_in_progress: 0,
            io_time: 15000,
            io_time_weighted: 15000,
        }];
        
        let output = formatter.format_disk_stats(&stats);
        
        assert!(output.contains("sda"));
        assert!(output.contains("1000"));
        assert!(output.contains("2000"));
    }

    #[test]
    fn test_format_disk_header() {
        let formatter = VmstatFormatter::new(OutputMode::DiskStats, false, false, false, DisplayUnit::default());
        let header = formatter.format_header();
        
        assert!(header.contains("disk"));
        assert!(header.contains("reads"));
        assert!(header.contains("writes"));
    }

    #[test]
    fn test_format_timestamp() {
        let formatter = VmstatFormatter::new(OutputMode::Default, false, true, false, DisplayUnit::default());
        let timestamp = formatter.format_timestamp();
        
        // 时间戳应该包含日期和时间
        assert!(timestamp.contains("-"));
        assert!(timestamp.contains(":"));
        assert!(timestamp.len() > 10);
    }

    #[test]
    fn test_different_output_modes() {
        let modes = vec![
            OutputMode::Default,
            OutputMode::MemoryStats,
            OutputMode::DiskStats,
            OutputMode::DiskSummary,
            OutputMode::PartitionStats,
            OutputMode::SlabInfo,
        ];
        
        for mode in modes {
            let formatter = VmstatFormatter::new(mode, false, false, false, DisplayUnit::default());
            let _header = formatter.format_header();
            // 确保每种模式都能生成标题
        }
    }
}