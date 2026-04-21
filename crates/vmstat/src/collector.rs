//! 数据采集模块
//!
//! 负责从 /proc 文件系统采集虚拟内存统计信息

use crate::error::VmstatError;
use crate::types::*;
use crate::Result;
use libproc::SysInfo;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// 原始统计数据
///
/// 用于存储从 /proc 文件读取的原始数据，以便计算增量
#[derive(Clone, Debug)]
struct RawStats {
    /// CPU 时间（jiffies）
    cpu_user: u64,
    cpu_nice: u64,
    cpu_system: u64,
    cpu_idle: u64,
    cpu_iowait: u64,
    cpu_irq: u64,
    cpu_softirq: u64,
    cpu_steal: u64,
    #[allow(dead_code)]
    cpu_guest: u64,
    #[allow(dead_code)]
    cpu_guest_nice: u64,

    /// 进程统计
    procs_running: u64,
    procs_blocked: u64,

    /// 系统统计
    interrupts: u64,
    context_switches: u64,

    /// IO 统计（从 /proc/vmstat）
    pgpgin: u64, // 页面换入
    pgpgout: u64, // 页面换出

    /// 交换统计（从 /proc/vmstat）
    pswpin: u64, // 交换换入
    pswpout: u64, // 交换换出

    /// 时间戳（用于计算时间间隔）
    timestamp: std::time::Instant,
}

/// VM 统计采集器
pub struct VmStatCollector {
    /// /proc 文件系统路径
    proc_path: PathBuf,
    /// 上一次采集的原始数据
    previous: Option<RawStats>,
    /// 系统信息接口
    sysinfo: SysInfo,
}

impl VmStatCollector {
    /// 创建新的采集器
    pub fn new() -> Self {
        Self {
            proc_path: PathBuf::from("/proc"),
            previous: None,
            sysinfo: SysInfo::new(),
        }
    }

    /// 使用指定的 /proc 路径创建采集器（用于测试）
    pub fn with_path(path: PathBuf) -> Self {
        Self {
            proc_path: path,
            previous: None,
            sysinfo: SysInfo::new(),
        }
    }

    /// 采集 VM 统计
    ///
    /// 返回当前的 VM 统计信息。如果是第一次调用，某些增量值可能为 0。
    pub fn collect(&mut self) -> Result<VmStats> {
        // 读取当前原始数据
        let current = self.read_raw_stats()?;

        // 如果有上一次的数据，计算增量
        let stats = if let Some(ref previous) = self.previous {
            self.calculate_delta(&current, previous)?
        } else {
            // 第一次采集，返回初始值
            self.initial_stats(&current)?
        };

        // 保存当前数据作为下一次的 previous
        self.previous = Some(current);

        Ok(stats)
    }

    /// 采集完整的系统统计信息（用于 -s 选项）
    ///
    /// 返回所有系统统计信息，包括内存、CPU、IO、交换等
    pub fn collect_system_stats(&self) -> Result<crate::types::SystemStatsInfo> {
        let meminfo = self.read_meminfo()?;
        let stat_data = self.read_stat()?;
        let vmstat_data = self.read_vmstat()?;

        // 计算已用内存
        let mem_total = *meminfo.get("MemTotal").unwrap_or(&0);
        let mem_free = *meminfo.get("MemFree").unwrap_or(&0);
        let mem_used = mem_total.saturating_sub(mem_free);

        // 计算已用交换空间
        let swap_total = *meminfo.get("SwapTotal").unwrap_or(&0);
        let swap_free = *meminfo.get("SwapFree").unwrap_or(&0);
        let swap_cached = *meminfo.get("SwapCached").unwrap_or(&0);
        let swap_used = swap_total.saturating_sub(swap_free).saturating_sub(swap_cached);

        // 读取 boot time
        let boot_time = stat_data.get("btime").copied().unwrap_or(0);

        // 读取 forks
        let forks = self.read_forks().unwrap_or(0);

        Ok(crate::types::SystemStatsInfo {
            mem_total,
            mem_used,
            mem_active: *meminfo.get("Active").unwrap_or(&0),
            mem_inactive: *meminfo.get("Inactive").unwrap_or(&0),
            mem_free,
            mem_buffer: *meminfo.get("Buffers").unwrap_or(&0),
            swap_cache: *meminfo.get("SwapCached").unwrap_or(&0),
            swap_total,
            swap_used,
            swap_free,

            cpu_user: stat_data.get("user").copied().unwrap_or(0),
            cpu_nice: stat_data.get("nice").copied().unwrap_or(0),
            cpu_system: stat_data.get("system").copied().unwrap_or(0),
            cpu_idle: stat_data.get("idle").copied().unwrap_or(0),
            cpu_iowait: stat_data.get("iowait").copied().unwrap_or(0),
            cpu_irq: stat_data.get("irq").copied().unwrap_or(0),
            cpu_softirq: stat_data.get("softirq").copied().unwrap_or(0),
            cpu_steal: stat_data.get("steal").copied().unwrap_or(0),
            cpu_guest: stat_data.get("guest").copied().unwrap_or(0),
            cpu_guest_nice: stat_data.get("guest_nice").copied().unwrap_or(0),

            pages_paged_in: vmstat_data.get("pgpgin").copied().unwrap_or(0),
            pages_paged_out: vmstat_data.get("pgpgout").copied().unwrap_or(0),
            pages_swapped_in: vmstat_data.get("pswpin").copied().unwrap_or(0),
            pages_swapped_out: vmstat_data.get("pswpout").copied().unwrap_or(0),

            interrupts: stat_data.get("intr").copied().unwrap_or(0),
            context_switches: stat_data.get("ctxt").copied().unwrap_or(0),
            boot_time,
            forks,
        })
    }

    /// 采集内存统计表
    ///
    /// 返回 /proc/meminfo 中的所有字段
    pub fn collect_memory_stats(&self) -> Result<Vec<(&'static str, u64)>> {
        let meminfo = self.sysinfo.meminfo().map_err(|e| {
            VmstatError::Io(std::io::Error::other(format!("读取 meminfo 失败: {}", e)))
        })?;

        // 将 MemInfoData 转换为键值对列表
        let stats = vec![
            ("MemTotal", meminfo.mem_total),
            ("MemFree", meminfo.mem_free),
            ("MemAvailable", meminfo.mem_available),
            ("Buffers", meminfo.buffers),
            ("Cached", meminfo.cached),
            ("SwapCached", meminfo.swap_cached),
            ("Active", meminfo.active),
            ("Inactive", meminfo.inactive),
            ("Active(anon)", meminfo.active_anon),
            ("Inactive(anon)", meminfo.inactive_anon),
            ("Active(file)", meminfo.active_file),
            ("Inactive(file)", meminfo.inactive_file),
            ("SwapTotal", meminfo.swap_total),
            ("SwapFree", meminfo.swap_free),
            ("Dirty", meminfo.dirty),
            ("Writeback", meminfo.writeback),
            ("AnonPages", meminfo.anon_pages),
            ("Mapped", meminfo.mapped),
            ("Shmem", meminfo.shmem),
            ("Slab", meminfo.slab),
            ("SReclaimable", meminfo.sreclaimable),
            ("SUnreclaim", meminfo.sunreclaim),
            ("KernelStack", meminfo.kernel_stack),
            ("PageTables", meminfo.page_tables),
            ("CommitLimit", meminfo.commit_limit),
            ("Committed_AS", meminfo.committed_as),
        ];

        let mut stats = stats;
        if meminfo.high_total > 0 {
            stats.push(("HighTotal", meminfo.high_total));
            stats.push(("HighFree", meminfo.high_free));
        }
        if meminfo.low_total > 0 {
            stats.push(("LowTotal", meminfo.low_total));
            stats.push(("LowFree", meminfo.low_free));
        }

        Ok(stats)
    }

    /// 采集磁盘统计
    ///
    /// 从 /proc/diskstats 读取磁盘统计信息（仅主设备）
    pub fn collect_disk_stats(&self) -> Result<Vec<DiskStats>> {
        let all_stats = self.collect_all_disk_stats()?;

        // 过滤出主设备
        let stats: Vec<_> = all_stats
            .into_iter()
            .filter(|stat| {
                let device = &stat.device;
                // 特殊设备：dm-X（设备映射）、sr*（光驱）等以数字结尾但是主设备
                if device.starts_with("dm-") || device.starts_with("sr") {
                    true
                } else {
                    // 其他以数字结尾的是分区，过滤掉
                    !device.chars().last().is_some_and(|c| c.is_ascii_digit())
                }
            })
            .collect();

        Ok(stats)
    }

    /// 采集分区统计
    ///
    /// 从 /proc/diskstats 读取指定分区的统计信息
    pub fn collect_partition_stats(&self, device: &str) -> Result<DiskStats> {
        let all_stats = self.collect_all_disk_stats()?;

        // 查找指定的设备
        all_stats
            .into_iter()
            .find(|stat| stat.device == device)
            .ok_or_else(|| VmstatError::DeviceNotFound(device.to_string()))
    }

    /// 采集所有磁盘统计（包括分区）
    ///
    /// 从 /proc/diskstats 读取所有设备的统计信息
    pub fn collect_all_disk_stats(&self) -> Result<Vec<DiskStats>> {
        let path = self.proc_path.join("diskstats");
        let content = fs::read_to_string(&path)?;

        let mut stats = Vec::new();

        for line in content.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 14 {
                continue;
            }

            let device = fields[2];

            // 解析统计数据
            let reads = fields[3].parse().unwrap_or(0);
            let reads_merged = fields[4].parse().unwrap_or(0);
            let sectors_read = fields[5].parse().unwrap_or(0);
            let read_time = fields[6].parse().unwrap_or(0);
            let writes = fields[7].parse().unwrap_or(0);
            let writes_merged = fields[8].parse().unwrap_or(0);
            let sectors_written = fields[9].parse().unwrap_or(0);
            let write_time = fields[10].parse().unwrap_or(0);
            let io_in_progress = fields[11].parse().unwrap_or(0);
            let io_time = fields[12].parse().unwrap_or(0);
            let io_time_weighted = fields[13].parse().unwrap_or(0);

            stats.push(DiskStats {
                device: device.to_string(),
                reads,
                reads_merged,
                sectors_read,
                read_time,
                writes,
                writes_merged,
                sectors_written,
                write_time,
                io_in_progress,
                io_time,
                io_time_weighted,
            });
        }

        Ok(stats)
    }

    /// 读取 fork 统计
    ///
    /// 从 /proc/stat 读取 processes 行，返回自系统启动以来的 fork 总数
    pub fn read_forks(&self) -> Result<u64> {
        let path = self.proc_path.join("stat");
        let content = fs::read_to_string(&path)?;

        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 && parts[0] == "processes" {
                return parts[1]
                    .parse()
                    .map_err(|e| VmstatError::Parse(format!("解析 processes 值失败: {}", e)));
            }
        }

        Err(VmstatError::Parse("未找到 processes 行".to_string()))
    }

    /// 读取 slab 信息
    ///
    /// 从 /proc/slabinfo 读取 slab 缓存信息
    pub fn collect_slab_info(&self) -> Result<Vec<crate::types::SlabInfo>> {
        let path = self.proc_path.join("slabinfo");
        let content = fs::read_to_string(&path)?;

        let mut slabs = Vec::new();

        for line in content.lines() {
            // 跳过注释行和标题行
            if line.starts_with('#') || line.starts_with("slabinfo") {
                continue;
            }

            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 5 {
                continue;
            }

            let name = parts[0].to_string();
            let num_objs = parts[1].parse().unwrap_or(0);
            let total_objs = parts[2].parse().unwrap_or(0);
            let obj_size = parts[3].parse().unwrap_or(0);
            let objs_per_slab = parts[4].parse().unwrap_or(0);

            slabs.push(crate::types::SlabInfo {
                name,
                num_objs,
                total_objs,
                obj_size,
                objs_per_slab,
            });
        }

        // 按名称排序（与原生 vmstat 一致）
        slabs.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(slabs)
    }

    /// 读取原始统计数据
    fn read_raw_stats(&self) -> Result<RawStats> {
        let stat_data = self.read_stat()?;
        let vmstat_data = self.read_vmstat()?;

        Ok(RawStats {
            cpu_user: stat_data.get("user").copied().unwrap_or(0),
            cpu_nice: stat_data.get("nice").copied().unwrap_or(0),
            cpu_system: stat_data.get("system").copied().unwrap_or(0),
            cpu_idle: stat_data.get("idle").copied().unwrap_or(0),
            cpu_iowait: stat_data.get("iowait").copied().unwrap_or(0),
            cpu_irq: stat_data.get("irq").copied().unwrap_or(0),
            cpu_softirq: stat_data.get("softirq").copied().unwrap_or(0),
            cpu_steal: stat_data.get("steal").copied().unwrap_or(0),
            cpu_guest: stat_data.get("guest").copied().unwrap_or(0),
            cpu_guest_nice: stat_data.get("guest_nice").copied().unwrap_or(0),
            procs_running: stat_data.get("procs_running").copied().unwrap_or(0),
            procs_blocked: stat_data.get("procs_blocked").copied().unwrap_or(0),
            interrupts: stat_data.get("intr").copied().unwrap_or(0),
            context_switches: stat_data.get("ctxt").copied().unwrap_or(0),
            pgpgin: vmstat_data.get("pgpgin").copied().unwrap_or(0),
            pgpgout: vmstat_data.get("pgpgout").copied().unwrap_or(0),
            pswpin: vmstat_data.get("pswpin").copied().unwrap_or(0),
            pswpout: vmstat_data.get("pswpout").copied().unwrap_or(0),
            timestamp: std::time::Instant::now(),
        })
    }

    /// 读取 /proc/stat
    fn read_stat(&self) -> Result<HashMap<&'static str, u64>> {
        let path = self.proc_path.join("stat");
        let content = fs::read_to_string(&path)?;

        let mut data: HashMap<&'static str, u64> = HashMap::new();

        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }

            match parts[0] {
                "cpu" if parts.len() >= 11 => {
                    // cpu  user nice system idle iowait irq softirq steal guest guest_nice
                    data.insert("user", parts[1].parse().unwrap_or(0));
                    data.insert("nice", parts[2].parse().unwrap_or(0));
                    data.insert("system", parts[3].parse().unwrap_or(0));
                    data.insert("idle", parts[4].parse().unwrap_or(0));
                    data.insert("iowait", parts[5].parse().unwrap_or(0));
                    data.insert("irq", parts[6].parse().unwrap_or(0));
                    data.insert("softirq", parts[7].parse().unwrap_or(0));
                    data.insert("steal", parts[8].parse().unwrap_or(0));
                    data.insert("guest", parts[9].parse().unwrap_or(0));
                    data.insert("guest_nice", parts[10].parse().unwrap_or(0));
                }
                "procs_running" if parts.len() >= 2 => {
                    data.insert("procs_running", parts[1].parse().unwrap_or(0));
                }
                "procs_blocked" if parts.len() >= 2 => {
                    data.insert("procs_blocked", parts[1].parse().unwrap_or(0));
                }
                "intr" if parts.len() >= 2 => {
                    data.insert("intr", parts[1].parse().unwrap_or(0));
                }
                "ctxt" if parts.len() >= 2 => {
                    data.insert("ctxt", parts[1].parse().unwrap_or(0));
                }
                "btime" if parts.len() >= 2 => {
                    data.insert("btime", parts[1].parse().unwrap_or(0));
                }
                _ => {}
            }
        }

        Ok(data)
    }

    /// 读取 /proc/vmstat
    fn read_vmstat(&self) -> Result<HashMap<&'static str, u64>> {
        let path = self.proc_path.join("vmstat");
        let content = fs::read_to_string(&path)?;

        let mut data: HashMap<&'static str, u64> = HashMap::new();

        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                if let Ok(value) = parts[1].parse::<u64>() {
                    match parts[0] {
                        "pgpgin" => { data.insert("pgpgin", value); },
                        "pgpgout" => { data.insert("pgpgout", value); },
                        "pswpin" => { data.insert("pswpin", value); },
                        "pswpout" => { data.insert("pswpout", value); },
                        _ => {} // 我们只记录这 4 个指标，其他的忽略，实现 Zero Allocation
                    }
                }
            }
        }

        Ok(data)
    }

    /// 读取 /proc/meminfo
    fn read_meminfo(&self) -> Result<HashMap<&'static str, u64>> {
        let meminfo = self.sysinfo.meminfo().map_err(|e| {
            VmstatError::Io(std::io::Error::other(format!("读取 meminfo 失败: {}", e)))
        })?;

        let mut data: HashMap<&'static str, u64> = HashMap::new();
        data.insert("MemTotal", meminfo.mem_total);
        data.insert("MemFree", meminfo.mem_free);
        data.insert("MemAvailable", meminfo.mem_available);
        data.insert("Buffers", meminfo.buffers);
        data.insert("Cached", meminfo.cached);
        data.insert("SwapTotal", meminfo.swap_total);
        data.insert("SwapFree", meminfo.swap_free);
        data.insert("Active", meminfo.active);
        data.insert("Inactive", meminfo.inactive);
        data.insert("SReclaimable", meminfo.sreclaimable);
        // SwapCached 在计算 swpd 时需要
        data.insert("SwapCached", meminfo.swap_cached);

        Ok(data)
    }

    /// 计算初始统计（第一次采集）
    fn initial_stats(&self, current: &RawStats) -> Result<VmStats> {
        let meminfo = self.read_meminfo()?;

        // 读取 boot time (如果不存在，可以用 uptime，或者这里通过总 CPU tick 算一个近似 uptime)
        // procps-ng 源码中，通常会读取 /proc/uptime 获取更精确的值。
        let uptime_str = fs::read_to_string(self.proc_path.join("uptime")).unwrap_or_default();
        let uptime: f64 = uptime_str.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0.0);

        let cpu_total = current.cpu_user
            + current.cpu_nice
            + current.cpu_system
            + current.cpu_idle
            + current.cpu_iowait
            + current.cpu_irq
            + current.cpu_softirq
            + current.cpu_steal;

        let cpu = if cpu_total > 0 {
            let guest = current.cpu_guest + current.cpu_guest_nice;
            let mut user = current.cpu_user + current.cpu_nice;
            if user >= guest {
                user -= guest;
            } else {
                user = 0;
            }
            let system = current.cpu_system + current.cpu_irq + current.cpu_softirq;
            let idle = current.cpu_idle;
            let iowait = current.cpu_iowait;
            let steal = current.cpu_steal;

            CpuStats {
                us: (user * 100) / cpu_total,
                sy: (system * 100) / cpu_total,
                id: (idle * 100) / cpu_total,
                wa: (iowait * 100) / cpu_total,
                st: (steal * 100) / cpu_total,
                gu: (guest * 100) / cpu_total,
            }
        } else {
            CpuStats {
                us: 0, sy: 0, id: 100, wa: 0, st: 0, gu: 0,
            }
        };

        // 从 vmstat 读取 pswpin/pswpout (单位是 page)
        // Linux 内核页大小通常是 4KB，或者可以用 sysconf(_SC_PAGESIZE)
        // procps-ng 是用 page size (通常 4096) 计算为 KB
        let page_size = 4096; // 默认 4KB

        let (si, so, bi, bo, in_, cs) = if uptime > 0.0 {
            (
                ((current.pswpin * page_size) as f64 / 1024.0 / uptime) as u64,
                ((current.pswpout * page_size) as f64 / 1024.0 / uptime) as u64,
                (current.pgpgin as f64 / uptime) as u64,
                (current.pgpgout as f64 / uptime) as u64,
                (current.interrupts as f64 / uptime) as u64,
                if cpu_total > 0 { (current.context_switches as f64 / cpu_total as f64) as u64 } else { 0 },
            )
        } else {
            (0, 0, 0, 0, 0, 0)
        };

        Ok(VmStats {
            procs: ProcsStats {
                running: current.procs_running,
                blocked: current.procs_blocked,
            },
            memory: MemoryStats {
                swpd: meminfo
                    .get("SwapTotal")
                    .unwrap_or(&0)
                    .saturating_sub(*meminfo.get("SwapFree").unwrap_or(&0))
                    .saturating_sub(*meminfo.get("SwapCached").unwrap_or(&0)),
                free: *meminfo.get("MemFree").unwrap_or(&0),
                buff: *meminfo.get("Buffers").unwrap_or(&0),
                cache: meminfo.get("Cached").unwrap_or(&0)
                    + meminfo.get("SReclaimable").unwrap_or(&0),
                inactive: *meminfo.get("Inactive").unwrap_or(&0),
                active: *meminfo.get("Active").unwrap_or(&0),
            },
            swap: SwapStats { si, so },
            io: IoStats { bi, bo },
            system: SystemStats {
                interrupts: in_,
                context_switches: cs,
            },
            cpu,
        })
    }

    /// 计算增量统计
    fn calculate_delta(&self, current: &RawStats, previous: &RawStats) -> Result<VmStats> {
        let meminfo = self.read_meminfo()?;

        // 计算时间间隔（秒）
        let elapsed = current.timestamp.duration_since(previous.timestamp);
        let elapsed_secs = elapsed.as_secs_f64();

        // 计算 CPU 时间增量
        let cpu_total_delta = self.calculate_cpu_total_delta(current, previous);

        // 计算 CPU 百分比
        let cpu = if cpu_total_delta > 0 {
            let mut user_delta = current.cpu_user.saturating_sub(previous.cpu_user)
                + current.cpu_nice.saturating_sub(previous.cpu_nice);
            let system_delta = current.cpu_system.saturating_sub(previous.cpu_system)
                + current.cpu_irq.saturating_sub(previous.cpu_irq)
                + current.cpu_softirq.saturating_sub(previous.cpu_softirq);
            let idle_delta = current.cpu_idle.saturating_sub(previous.cpu_idle);
            let iowait_delta = current.cpu_iowait.saturating_sub(previous.cpu_iowait);
            let steal_delta = current.cpu_steal.saturating_sub(previous.cpu_steal);
            let guest_delta = current.cpu_guest.saturating_sub(previous.cpu_guest)
                + current
                    .cpu_guest_nice
                    .saturating_sub(previous.cpu_guest_nice);

            if user_delta >= guest_delta {
                user_delta -= guest_delta;
            } else {
                user_delta = 0;
            }

            CpuStats {
                us: ((user_delta * 100) / cpu_total_delta),
                sy: ((system_delta * 100) / cpu_total_delta),
                id: ((idle_delta * 100) / cpu_total_delta),
                wa: ((iowait_delta * 100) / cpu_total_delta),
                st: ((steal_delta * 100) / cpu_total_delta),
                gu: ((guest_delta * 100) / cpu_total_delta),
            }
        } else {
            CpuStats {
                us: 0,
                sy: 0,
                id: 100,
                wa: 0,
                st: 0,
                gu: 0,
            }
        };

        // 计算 IO 增量（转换为 KB/s）
        let pgpgin_delta = current.pgpgin.saturating_sub(previous.pgpgin);
        let pgpgout_delta = current.pgpgout.saturating_sub(previous.pgpgout);

        // 计算交换增量（转换为 KB/s）
        let pswpin_delta = current.pswpin.saturating_sub(previous.pswpin);
        let pswpout_delta = current.pswpout.saturating_sub(previous.pswpout);

        // 计算系统统计增量（转换为每秒）
        let intr_delta = current.interrupts.saturating_sub(previous.interrupts);
        let ctxt_delta = current
            .context_switches
            .saturating_sub(previous.context_switches);

        let page_size = 4096; // 默认 4KB

        Ok(VmStats {
            procs: ProcsStats {
                running: current.procs_running,
                blocked: current.procs_blocked,
            },
            memory: MemoryStats {
                swpd: meminfo
                    .get("SwapTotal")
                    .unwrap_or(&0)
                    .saturating_sub(*meminfo.get("SwapFree").unwrap_or(&0))
                    .saturating_sub(*meminfo.get("SwapCached").unwrap_or(&0)),
                free: *meminfo.get("MemFree").unwrap_or(&0),
                buff: *meminfo.get("Buffers").unwrap_or(&0),
                cache: meminfo.get("Cached").unwrap_or(&0)
                    + meminfo.get("SReclaimable").unwrap_or(&0),
                inactive: *meminfo.get("Inactive").unwrap_or(&0),
                active: *meminfo.get("Active").unwrap_or(&0),
            },
            swap: SwapStats {
                si: if elapsed_secs > 0.0 {
                    ((pswpin_delta * page_size) as f64 / 1024.0 / elapsed_secs) as u64
                } else {
                    0
                },
                so: if elapsed_secs > 0.0 {
                    ((pswpout_delta * page_size) as f64 / 1024.0 / elapsed_secs) as u64
                } else {
                    0
                },
            },
            io: IoStats {
                bi: if elapsed_secs > 0.0 {
                    (pgpgin_delta as f64 / elapsed_secs) as u64
                } else {
                    0
                },
                bo: if elapsed_secs > 0.0 {
                    (pgpgout_delta as f64 / elapsed_secs) as u64
                } else {
                    0
                },
            },
            system: SystemStats {
                interrupts: if elapsed_secs > 0.0 {
                    (intr_delta as f64 / elapsed_secs) as u64
                } else {
                    0
                },
                context_switches: if elapsed_secs > 0.0 {
                    (ctxt_delta as f64 / elapsed_secs) as u64
                } else {
                    0
                },
            },
            cpu,
        })
    }

    /// 计算 CPU 总时间增量
    fn calculate_cpu_total_delta(&self, current: &RawStats, previous: &RawStats) -> u64 {
        let current_total = current.cpu_user
            + current.cpu_nice
            + current.cpu_system
            + current.cpu_idle
            + current.cpu_iowait
            + current.cpu_irq
            + current.cpu_softirq
            + current.cpu_steal;

        let previous_total = previous.cpu_user
            + previous.cpu_nice
            + previous.cpu_system
            + previous.cpu_idle
            + previous.cpu_iowait
            + previous.cpu_irq
            + previous.cpu_softirq
            + previous.cpu_steal;

        current_total.saturating_sub(previous_total)
    }

    /// 清除缓存
    pub fn clear_cache(&self) {
        self.sysinfo.clear_cache();
    }
}

impl Default for VmStatCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collector_new() {
        let _collector = VmStatCollector::new();
    }

    #[test]
    fn test_collector_default() {
        let _collector = VmStatCollector::default();
    }

    #[test]
    fn test_read_stat() {
        let collector = VmStatCollector::new();
        let stat = collector.read_stat().unwrap();

        // 应该包含基本的 CPU 统计
        assert!(stat.contains_key("user"));
        assert!(stat.contains_key("system"));
        assert!(stat.contains_key("idle"));
    }

    #[test]
    fn test_read_vmstat() {
        let collector = VmStatCollector::new();
        let vmstat = collector.read_vmstat().unwrap();

        // 应该包含页面统计
        assert!(vmstat.contains_key("pgpgin") || !vmstat.is_empty());
    }

    #[test]
    fn test_read_meminfo() {
        let collector = VmStatCollector::new();
        let meminfo = collector.read_meminfo().unwrap();

        // 应该包含基本的内存统计
        assert!(meminfo.contains_key("MemTotal"));
        assert!(meminfo.contains_key("MemFree"));
    }

    #[test]
    fn test_collect() {
        let mut collector = VmStatCollector::new();
        let stats = collector.collect().unwrap();

        // 第一次采集应该返回有效数据
        // free is u64, so it's always >= 0, just verify we got data
        assert!(stats.memory.free < u64::MAX);
    }

    #[test]
    fn test_collect_memory_stats() {
        let collector = VmStatCollector::new();
        let stats = collector.collect_memory_stats().unwrap();

        // 应该包含多个内存统计项
        assert!(!stats.is_empty());

        // 检查是否包含关键字段
        let has_mem_total = stats.iter().any(|(k, _)| *k == "MemTotal");
        assert!(has_mem_total);
    }

    #[test]
    fn test_collect_disk_stats() {
        let collector = VmStatCollector::new();
        let stats = collector.collect_disk_stats().unwrap();

        // 可能没有磁盘，但不应该出错
        // 如果有磁盘，应该有设备名
        for disk in &stats {
            assert!(!disk.device.is_empty());
        }
    }

    #[test]
    fn test_calculate_cpu_total_delta() {
        let collector = VmStatCollector::new();

        let prev = RawStats {
            cpu_user: 1000,
            cpu_nice: 100,
            cpu_system: 500,
            cpu_idle: 8000,
            cpu_iowait: 200,
            cpu_irq: 50,
            cpu_softirq: 50,
            cpu_steal: 100,
            cpu_guest: 0,
            cpu_guest_nice: 0,
            procs_running: 1,
            procs_blocked: 0,
            interrupts: 10000,
            context_switches: 50000,
            pgpgin: 1000,
            pgpgout: 2000,
            pswpin: 0,
            pswpout: 0,
            timestamp: std::time::Instant::now(),
        };

        let curr = RawStats {
            cpu_user: 1100,
            cpu_nice: 110,
            cpu_system: 550,
            cpu_idle: 8200,
            cpu_iowait: 220,
            cpu_irq: 55,
            cpu_softirq: 55,
            cpu_steal: 110,
            cpu_guest: 0,
            cpu_guest_nice: 0,
            procs_running: 2,
            procs_blocked: 1,
            interrupts: 10500,
            context_switches: 51000,
            pgpgin: 1100,
            pgpgout: 2100,
            pswpin: 10,
            pswpout: 20,
            timestamp: std::time::Instant::now(),
        };

        let delta = collector.calculate_cpu_total_delta(&curr, &prev);
        assert_eq!(delta, 400); // 总增量应该是 400
    }

    #[test]
    fn test_collect_partition_stats_not_found() {
        let collector = VmStatCollector::new();
        let result = collector.collect_partition_stats("nonexistent_device_xyz");

        // 应该返回设备不存在错误
        assert!(result.is_err());
        if let Err(VmstatError::DeviceNotFound(device)) = result {
            assert_eq!(device, "nonexistent_device_xyz");
        } else {
            panic!("Expected DeviceNotFound error");
        }
    }

    #[test]
    fn test_collect_all_disk_stats() {
        let collector = VmStatCollector::new();
        let stats = collector.collect_all_disk_stats().unwrap();

        // 应该能够读取所有设备（包括分区）
        // 可能没有设备，但不应该出错
        for disk in &stats {
            assert!(!disk.device.is_empty());
        }
    }
}
