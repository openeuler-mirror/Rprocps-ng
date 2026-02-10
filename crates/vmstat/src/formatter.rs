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
    pub fn new(
        mode: OutputMode,
        wide: bool,
        timestamp: bool,
        active: bool,
        unit: DisplayUnit,
    ) -> Self {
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
            OutputMode::SlabInfo => {
                String::from("Cache                       Num  Total   Size  Pages")
            }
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

    /// 格式化系统统计信息（用于 -s 选项）
    ///
    /// 按照原生 vmstat -s 的格式输出 28 行统计信息
    pub fn format_system_stats(&self, stats: &crate::types::SystemStatsInfo) -> String {
        let mut output = String::new();

        // 格式：{:>12} {description}
        // 1. 总内存
        output.push_str(&format!("{:>12} K total memory\n", stats.mem_total));

        // 2. 已用内存
        output.push_str(&format!("{:>12} K used memory\n", stats.mem_used));

        // 3. 活跃内存
        output.push_str(&format!("{:>12} K active memory\n", stats.mem_active));

        // 4. 非活跃内存
        output.push_str(&format!("{:>12} K inactive memory\n", stats.mem_inactive));

        // 5. 空闲内存
        output.push_str(&format!("{:>12} K free memory\n", stats.mem_free));

        // 6. 缓冲区内存
        output.push_str(&format!("{:>12} K buffer memory\n", stats.mem_buffer));

        // 7. 交换缓存
        output.push_str(&format!("{:>12} K swap cache\n", stats.swap_cache));

        // 8. 总交换空间
        output.push_str(&format!("{:>12} K total swap\n", stats.swap_total));

        // 9. 已用交换空间
        output.push_str(&format!("{:>12} K used swap\n", stats.swap_used));

        // 10. 空闲交换空间
        output.push_str(&format!("{:>12} K free swap\n", stats.swap_free));

        // 11-20. CPU 时间统计（jiffies）
        output.push_str(&format!("{:>12} non-nice user cpu ticks\n", stats.cpu_user));
        output.push_str(&format!("{:>12} nice user cpu ticks\n", stats.cpu_nice));
        output.push_str(&format!("{:>12} system cpu ticks\n", stats.cpu_system));
        output.push_str(&format!("{:>12} idle cpu ticks\n", stats.cpu_idle));
        output.push_str(&format!("{:>12} IO-wait cpu ticks\n", stats.cpu_iowait));
        output.push_str(&format!("{:>12} IRQ cpu ticks\n", stats.cpu_irq));
        output.push_str(&format!("{:>12} softirq cpu ticks\n", stats.cpu_softirq));
        output.push_str(&format!("{:>12} stolen cpu ticks\n", stats.cpu_steal));
        output.push_str(&format!(
            "{:>12} non-nice guest cpu ticks\n",
            stats.cpu_guest
        ));
        output.push_str(&format!(
            "{:>12} nice guest cpu ticks\n",
            stats.cpu_guest_nice
        ));

        // 21-24. IO 统计
        output.push_str(&format!("{:>12} K paged in\n", stats.pages_paged_in));
        output.push_str(&format!("{:>12} K paged out\n", stats.pages_paged_out));
        output.push_str(&format!(
            "{:>12} pages swapped in\n",
            stats.pages_swapped_in
        ));
        output.push_str(&format!(
            "{:>12} pages swapped out\n",
            stats.pages_swapped_out
        ));

        // 25-26. 系统统计
        output.push_str(&format!("{:>12} interrupts\n", stats.interrupts));
        output.push_str(&format!(
            "{:>12} CPU context switches\n",
            stats.context_switches
        ));

        // 27. 启动时间
        output.push_str(&format!("{:>12} boot time\n", stats.boot_time));

        // 28. fork 数
        output.push_str(&format!("{:>12} forks\n", stats.forks));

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
                disk.io_time / 1000, // io_time 转换为秒
            ));
        }

        output
    }

    /// 格式化磁盘统计摘要
    ///
    /// 计算所有磁盘的汇总统计信息
    pub fn format_disk_summary(&self, stats: &[DiskStats]) -> String {
        let mut output = String::new();

        // 计算汇总
        let total_reads: u64 = stats.iter().map(|s| s.reads).sum();
        let total_reads_merged: u64 = stats.iter().map(|s| s.reads_merged).sum();
        let total_sectors_read: u64 = stats.iter().map(|s| s.sectors_read).sum();
        let total_read_time: u64 = stats.iter().map(|s| s.read_time).sum();
        let total_writes: u64 = stats.iter().map(|s| s.writes).sum();
        let total_writes_merged: u64 = stats.iter().map(|s| s.writes_merged).sum();
        let total_sectors_written: u64 = stats.iter().map(|s| s.sectors_written).sum();
        let total_write_time: u64 = stats.iter().map(|s| s.write_time).sum();
        let total_io_in_progress: u64 = stats.iter().map(|s| s.io_in_progress).sum();
        let total_io_time: u64 = stats.iter().map(|s| s.io_time).sum();

        // 格式化输出
        output.push_str(&format!(
            "{:>7} disks\n",
            stats.len()
        ));
        output.push_str(&format!(
            "{:>7} partitions\n",
            0 // 这里只统计磁盘，不包括分区
        ));
        output.push_str(&format!(
            "{:>7} total reads\n",
            total_reads
        ));
        output.push_str(&format!(
            "{:>7} merged reads\n",
            total_reads_merged
        ));
        output.push_str(&format!(
            "{:>7} read sectors\n",
            total_sectors_read
        ));
        output.push_str(&format!(
            "{:>7} milli reading\n",
            total_read_time
        ));
        output.push_str(&format!(
            "{:>7} writes\n",
            total_writes
        ));
        output.push_str(&format!(
            "{:>7} merged writes\n",
            total_writes_merged
        ));
        output.push_str(&format!(
            "{:>7} written sectors\n",
            total_sectors_written
        ));
        output.push_str(&format!(
            "{:>7} milli writing\n",
            total_write_time
        ));
        output.push_str(&format!(
            "{:>7} inprogress IO\n",
            total_io_in_progress
        ));
        output.push_str(&format!(
            "{:>7} milli spent IO\n",
            total_io_time
        ));

        output
    }

    /// 格式化分区统计
    ///
    /// 显示指定分区的统计信息
    pub fn format_partition_stats(&self, stats: &DiskStats) -> String {
        format!(
            "{:<10} {:>9} {:>14} {:>9} {:>18}\n",
            stats.device,
            stats.reads,
            stats.sectors_read,
            stats.writes,
            stats.sectors_written
        )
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
                slab.name, slab.num_objs, slab.total_objs, slab.obj_size, slab.objs_per_slab,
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
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
        assert_eq!(formatter.mode, OutputMode::Default);
        assert!(!formatter.wide);
        assert!(!formatter.timestamp);
    }

    #[test]
    fn test_format_default_header() {
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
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
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            true,
            false,
            false,
            DisplayUnit::default(),
        );
        let header = formatter.format_header();

        assert!(header.contains("procs"));
        assert!(header.contains("memory"));
        assert!(header.contains("buff"));
        assert!(header.contains("cache"));
    }

    #[test]
    fn test_format_vmstats_standard() {
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
        let stats = create_test_vmstats();
        let output = formatter.format_vmstats(&stats, false);

        // 检查输出包含关键数值
        assert!(output.contains("2")); // running
        assert!(output.contains("0")); // blocked
    }

    #[test]
    fn test_format_vmstats_wide() {
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            true,
            false,
            false,
            DisplayUnit::default(),
        );
        let stats = create_test_vmstats();
        let output = formatter.format_vmstats(&stats, false);

        // 宽格式应该有更多空间
        assert!(!output.is_empty());
    }

    #[test]
    fn test_format_vmstats_with_active() {
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            false,
            false,
            true,
            DisplayUnit::default(),
        );
        let stats = create_test_vmstats();
        let output = formatter.format_vmstats(&stats, true);

        // 应该包含活跃/非活跃内存
        assert!(!output.is_empty());
    }

    #[test]
    fn test_format_vmstats_with_timestamp() {
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            false,
            true,
            false,
            DisplayUnit::default(),
        );
        let stats = create_test_vmstats();
        let output = formatter.format_vmstats(&stats, false);

        // 应该包含时间戳
        assert!(output.contains("-")); // 日期分隔符
        assert!(output.contains(":")); // 时间分隔符
    }

    #[test]
    fn test_format_memory_stats() {
        let formatter = VmstatFormatter::new(
            OutputMode::MemoryStats,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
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
        let formatter = VmstatFormatter::new(
            OutputMode::DiskStats,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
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
        let formatter = VmstatFormatter::new(
            OutputMode::DiskStats,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
        let header = formatter.format_header();

        assert!(header.contains("disk"));
        assert!(header.contains("reads"));
        assert!(header.contains("writes"));
    }

    #[test]
    fn test_format_timestamp() {
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            false,
            true,
            false,
            DisplayUnit::default(),
        );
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

    #[test]
    fn test_format_disk_summary() {
        let formatter = VmstatFormatter::new(
            OutputMode::DiskSummary,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
        let stats = vec![
            DiskStats {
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
            },
            DiskStats {
                device: "sdb".to_string(),
                reads: 500,
                reads_merged: 50,
                sectors_read: 25000,
                read_time: 2500,
                writes: 1000,
                writes_merged: 100,
                sectors_written: 50000,
                write_time: 5000,
                io_in_progress: 1,
                io_time: 7500,
                io_time_weighted: 7500,
            },
        ];

        let output = formatter.format_disk_summary(&stats);

        // 验证汇总包含正确的总数
        assert!(output.contains("2 disks"));
        assert!(output.contains("1500 total reads")); // 1000 + 500
        assert!(output.contains("3000 writes")); // 2000 + 1000
    }

    #[test]
    fn test_format_partition_stats() {
        let formatter = VmstatFormatter::new(
            OutputMode::PartitionStats,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
        let stats = DiskStats {
            device: "sda1".to_string(),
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
        };

        let output = formatter.format_partition_stats(&stats);

        assert!(output.contains("sda1"));
        assert!(output.contains("1000"));
        assert!(output.contains("50000"));
        assert!(output.contains("2000"));
        assert!(output.contains("100000"));
    }

    #[test]
    fn test_format_forks() {
        let formatter = VmstatFormatter::new(
            OutputMode::Forks,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
        let output = formatter.format_forks(123456);

        assert!(output.contains("123456"));
        assert!(output.contains("forks"));
    }

    #[test]
    fn test_format_slab_info() {
        let formatter = VmstatFormatter::new(
            OutputMode::SlabInfo,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
        let slabs = vec![
            SlabInfo {
                name: "kmalloc-8".to_string(),
                num_objs: 1000,
                total_objs: 2000,
                obj_size: 8,
                objs_per_slab: 512,
            },
            SlabInfo {
                name: "kmalloc-16".to_string(),
                num_objs: 500,
                total_objs: 1000,
                obj_size: 16,
                objs_per_slab: 256,
            },
        ];

        let output = formatter.format_slab_info(&slabs);

        assert!(output.contains("kmalloc-8"));
        assert!(output.contains("kmalloc-16"));
        assert!(output.contains("1000"));
        assert!(output.contains("500"));
    }

    #[test]
    fn test_format_system_stats() {
        let formatter = VmstatFormatter::new(
            OutputMode::MemoryStats,
            false,
            false,
            false,
            DisplayUnit::default(),
        );
        let stats = crate::types::SystemStatsInfo {
            mem_total: 16000000,
            mem_used: 8000000,
            mem_active: 4000000,
            mem_inactive: 2000000,
            mem_free: 8000000,
            mem_buffer: 500000,
            swap_cache: 100000,
            swap_total: 4000000,
            swap_used: 1000000,
            swap_free: 3000000,
            cpu_user: 1000000,
            cpu_nice: 10000,
            cpu_system: 500000,
            cpu_idle: 8000000,
            cpu_iowait: 100000,
            cpu_irq: 10000,
            cpu_softirq: 20000,
            cpu_steal: 5000,
            cpu_guest: 0,
            cpu_guest_nice: 0,
            pages_paged_in: 1000000,
            pages_paged_out: 2000000,
            pages_swapped_in: 10000,
            pages_swapped_out: 20000,
            interrupts: 5000000,
            context_switches: 10000000,
            boot_time: 1234567890,
            forks: 123456,
        };

        let output = formatter.format_system_stats(&stats);

        assert!(output.contains("16000000 K total memory"));
        assert!(output.contains("8000000 K used memory"));
        assert!(output.contains("123456 forks"));
    }

    #[test]
    fn test_convert_memory() {
        let formatter = VmstatFormatter::new(
            OutputMode::Default,
            false,
            false,
            false,
            DisplayUnit::Kibibyte,
        );
        let kb = 1024;
        let converted = formatter.convert_memory(kb);
        assert_eq!(converted, 1000); // 1024 KB = 1000 KiB
    }
}
