//! 系统和进程数据采集
//!
//! 本模块负责从 /proc 文件系统采集系统和进程信息，包括：
//! - 系统运行时间和负载平均值
//! - CPU 使用率统计
//! - 内存和交换空间统计
//! - 进程列表和详细信息
//!
//! ## 示例
//!
//! ```rust,no_run
//! use top::collector::SystemCollector;
//! use top::config::Config;
//!
//! let mut collector = SystemCollector::new();
//! let summary = collector.collect_summary().unwrap();
//! println!("Uptime: {:?}", summary.uptime);
//! println!("Load: {:?}", summary.load_average);
//! ```

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use libproc::{
    Cmdline, Comm, Cstime, Cutime, Euid, Nice, Priority, ProcInfo, RssBytes, State, Stime, SysInfo,
    Utime, VsizeBytes,
};

use crate::config::Config;
use crate::error::TopError;
use crate::types::{CpuStats, MemoryStats, ProcessInfo, SwapStats, SystemSummary, TaskStats};

/// 原始 CPU 统计数据（来自 /proc/stat）
#[derive(Clone, Debug, Default)]
struct RawCpuStats {
    user: u64,
    nice: u64,
    system: u64,
    idle: u64,
    iowait: u64,
    irq: u64,
    softirq: u64,
    steal: u64,
    guest: u64,
    guest_nice: u64,
}

impl RawCpuStats {
    /// 计算总 CPU 时间
    fn total(&self) -> u64 {
        self.user
            + self.nice
            + self.system
            + self.idle
            + self.iowait
            + self.irq
            + self.softirq
            + self.steal
    }
}

/// 原始进程统计数据（用于 CPU 使用率计算）
#[derive(Clone, Debug)]
struct RawProcessStats {
    utime: u64,
    stime: u64,
}

/// 系统数据采集器
///
/// 负责从 /proc 文件系统采集系统和进程信息。
/// 支持缓存以计算 CPU 使用率等增量数据。
pub struct SystemCollector {
    /// /proc 路径
    proc_path: PathBuf,
    /// libproc 进程信息源
    proc_info: ProcInfo,
    /// libproc 系统信息源
    sys_info: SysInfo,
    /// 上一次 CPU 统计
    previous_cpu: Option<RawCpuStats>,
    /// 上一次进程统计（用于计算进程 CPU 使用率）
    previous_processes: HashMap<i32, RawProcessStats>,
    /// 系统时钟频率（每秒滴答数）
    hz: u64,
    /// 上一次采集的系统运行时间
    previous_uptime: Option<f64>,
}

impl SystemCollector {
    /// 创建新的采集器
    pub fn new() -> Self {
        Self {
            proc_path: PathBuf::from("/proc"),
            proc_info: ProcInfo::new(),
            sys_info: SysInfo::new(),
            previous_cpu: None,
            previous_processes: HashMap::new(),
            hz: Self::get_clock_ticks(),
            previous_uptime: None,
        }
    }

    /// 使用自定义路径创建采集器（用于测试）
    #[allow(dead_code)]
    pub fn with_path(path: PathBuf) -> Self {
        Self {
            proc_path: path,
            proc_info: ProcInfo::new(),
            sys_info: SysInfo::new(),
            previous_cpu: None,
            previous_processes: HashMap::new(),
            hz: Self::get_clock_ticks(),
            previous_uptime: None,
        }
    }

    /// 获取系统时钟频率
    fn get_clock_ticks() -> u64 {
        // SAFETY: sysconf 是线程安全的
        let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        if ticks > 0 {
            ticks as u64
        } else {
            100 // 默认值
        }
    }

    /// 读取系统运行时间
    ///
    /// 从 /proc/uptime 读取，格式为：
    /// uptime_seconds idle_seconds
    pub fn read_uptime(&self) -> Result<Duration, TopError> {
        let path = self.proc_path.join("uptime");
        let content = fs::read_to_string(&path)?;

        let uptime_secs = content
            .split_whitespace()
            .next()
            .ok_or_else(|| TopError::Parse("uptime: empty file".to_string()))?
            .parse::<f64>()
            .map_err(|e| TopError::Parse(format!("uptime: {}", e)))?;

        Ok(Duration::from_secs_f64(uptime_secs))
    }

    /// 读取负载平均值
    ///
    /// 从 /proc/loadavg 读取，格式为：
    /// load1 load5 load15 running/total last_pid
    pub fn read_loadavg(&self) -> Result<(f64, f64, f64), TopError> {
        let path = self.proc_path.join("loadavg");
        let content = fs::read_to_string(&path)?;

        let parts: Vec<&str> = content.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(TopError::Parse("loadavg: insufficient fields".to_string()));
        }

        let load1 = parts[0]
            .parse::<f64>()
            .map_err(|e| TopError::Parse(format!("loadavg[0]: {}", e)))?;
        let load5 = parts[1]
            .parse::<f64>()
            .map_err(|e| TopError::Parse(format!("loadavg[1]: {}", e)))?;
        let load15 = parts[2]
            .parse::<f64>()
            .map_err(|e| TopError::Parse(format!("loadavg[2]: {}", e)))?;

        Ok((load1, load5, load15))
    }

    /// 读取 CPU 统计
    ///
    /// 从 /proc/stat 读取，格式为：
    /// cpu user nice system idle iowait irq softirq steal guest guest_nice
    fn read_cpu_stats(&self) -> Result<RawCpuStats, TopError> {
        let path = self.proc_path.join("stat");
        let content = fs::read_to_string(&path)?;

        for line in content.lines() {
            if line.starts_with("cpu ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() < 8 {
                    return Err(TopError::Parse(
                        "cpu stats: insufficient fields".to_string(),
                    ));
                }

                return Ok(RawCpuStats {
                    user: parts[1].parse().unwrap_or(0),
                    nice: parts[2].parse().unwrap_or(0),
                    system: parts[3].parse().unwrap_or(0),
                    idle: parts[4].parse().unwrap_or(0),
                    iowait: parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(0),
                    irq: parts.get(6).and_then(|s| s.parse().ok()).unwrap_or(0),
                    softirq: parts.get(7).and_then(|s| s.parse().ok()).unwrap_or(0),
                    steal: parts.get(8).and_then(|s| s.parse().ok()).unwrap_or(0),
                    guest: parts.get(9).and_then(|s| s.parse().ok()).unwrap_or(0),
                    guest_nice: parts.get(10).and_then(|s| s.parse().ok()).unwrap_or(0),
                });
            }
        }

        Err(TopError::Parse("cpu stats: cpu line not found".to_string()))
    }

    /// 计算 CPU 使用率百分比
    ///
    /// 基于两次采样之间的差值计算各项 CPU 使用率
    fn calculate_cpu_percent(&self, prev: &RawCpuStats, curr: &RawCpuStats) -> CpuStats {
        let total_diff = curr.total().saturating_sub(prev.total());

        if total_diff == 0 {
            return CpuStats::default();
        }

        let calc_percent = |curr_val: u64, prev_val: u64| -> f64 {
            let diff = curr_val.saturating_sub(prev_val);
            (diff as f64 / total_diff as f64) * 100.0
        };

        // 注意：guest 时间已经包含在 user 中，guest_nice 已经包含在 nice 中
        // 所以需要减去以避免重复计算
        let user_diff = curr.user.saturating_sub(prev.user);
        let guest_diff = curr.guest.saturating_sub(prev.guest);
        let nice_diff = curr.nice.saturating_sub(prev.nice);
        let guest_nice_diff = curr.guest_nice.saturating_sub(prev.guest_nice);

        CpuStats {
            us: ((user_diff.saturating_sub(guest_diff)) as f64 / total_diff as f64) * 100.0,
            ni: ((nice_diff.saturating_sub(guest_nice_diff)) as f64 / total_diff as f64) * 100.0,
            sy: calc_percent(curr.system, prev.system),
            id: calc_percent(curr.idle, prev.idle),
            wa: calc_percent(curr.iowait, prev.iowait),
            hi: calc_percent(curr.irq, prev.irq),
            si: calc_percent(curr.softirq, prev.softirq),
            st: calc_percent(curr.steal, prev.steal),
        }
    }

    /// 获取登录用户数
    fn get_users(&self) -> u32 {
        // 从 /var/run/utmp 或 /run/utmp 读取用户信息
        let utmp_paths = ["/var/run/utmp", "/run/utmp"];

        for path in &utmp_paths {
            if let Ok(metadata) = fs::metadata(path) {
                // utmp 记录大小通常是 384 字节
                const UTMP_RECORD_SIZE: u64 = 384;
                return (metadata.len() / UTMP_RECORD_SIZE) as u32;
            }
        }

        0
    }

    /// 获取当前时间字符串
    fn get_current_time_string(&self) -> String {
        let now = SystemTime::now();
        let duration = now.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
        let secs = duration.as_secs();

        // 计算时分秒
        let hours = (secs % 86400) / 3600;
        let minutes = (secs % 3600) / 60;
        let seconds = secs % 60;

        format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
    }

    /// 采集系统摘要
    ///
    /// 采集系统运行时间、负载、CPU、内存等信息
    pub fn collect_summary(&mut self) -> Result<SystemSummary, TopError> {
        // 读取运行时间
        let uptime = self.read_uptime()?;

        // 读取负载平均值
        let load_average = self.read_loadavg()?;

        // 读取 CPU 统计
        let current_cpu = self.read_cpu_stats()?;
        let cpu = if let Some(ref prev) = self.previous_cpu {
            self.calculate_cpu_percent(prev, &current_cpu)
        } else {
            // 第一次采集，显示自启动以来的平均值
            let zero = RawCpuStats::default();
            self.calculate_cpu_percent(&zero, &current_cpu)
        };
        self.previous_cpu = Some(current_cpu);

        // 读取内存信息
        self.sys_info.clear_cache();
        let meminfo = self
            .sys_info
            .meminfo()
            .map_err(|e| TopError::LibProc(e.to_string()))?;

        let memory = MemoryStats {
            total: meminfo.mem_total,
            free: meminfo.mem_free,
            used: meminfo
                .mem_total
                .saturating_sub(meminfo.mem_free)
                .saturating_sub(meminfo.buffers)
                .saturating_sub(meminfo.cached)
                .saturating_sub(meminfo.sreclaimable),
            buff_cache: meminfo.buffers + meminfo.cached + meminfo.sreclaimable,
        };

        let swap = SwapStats {
            total: meminfo.swap_total,
            free: meminfo.swap_free,
            used: meminfo.swap_total.saturating_sub(meminfo.swap_free),
            avail_mem: meminfo.mem_available,
        };

        // 采集任务统计
        let tasks = self.collect_task_stats()?;

        Ok(SystemSummary {
            current_time: self.get_current_time_string(),
            uptime,
            users: self.get_users(),
            load_average,
            tasks,
            cpu,
            memory,
            swap,
        })
    }

    /// 采集任务统计
    fn collect_task_stats(&self) -> Result<TaskStats, TopError> {
        let mut stats = TaskStats::default();

        let processes = self
            .proc_info
            .processes()
            .map_err(|e| TopError::LibProc(e.to_string()))?;

        for process in processes {
            stats.total += 1;

            if let Some(state) = process.try_get::<State>() {
                match state {
                    'R' => stats.running += 1,
                    'S' | 'D' | 'I' => stats.sleeping += 1,
                    'T' | 't' => stats.stopped += 1,
                    'Z' => stats.zombie += 1,
                    _ => stats.sleeping += 1, // 默认归类为 sleeping
                }
            }
        }

        Ok(stats)
    }

    /// 采集进程列表
    ///
    /// 采集所有进程的详细信息，包括 CPU 和内存使用率
    pub fn collect_processes(&mut self, config: &Config) -> Result<Vec<ProcessInfo>, TopError> {
        let mut result = Vec::new();

        // 读取当前运行时间用于计算进程 CPU 使用率
        let uptime_secs = self.read_uptime()?.as_secs_f64();

        // 获取总内存用于计算内存百分比
        let meminfo = self
            .sys_info
            .meminfo()
            .map_err(|e| TopError::LibProc(e.to_string()))?;
        let total_mem = meminfo.mem_total as f64;

        let processes = self
            .proc_info
            .processes()
            .map_err(|e| TopError::LibProc(e.to_string()))?;

        // 计算时间差
        let time_diff = if let Some(prev_uptime) = self.previous_uptime {
            uptime_secs - prev_uptime
        } else {
            1.0 // 第一次采集，假设 1 秒
        };

        let mut new_process_stats = HashMap::new();

        for process in processes {
            let pid = process.pid();

            // 如果指定了 PID 过滤，检查是否匹配
            if !config.pids.is_empty() && !config.pids.contains(&pid) {
                continue;
            }

            // 获取进程基本信息
            let state = process.try_get::<State>().unwrap_or('?');

            // 如果不显示空闲进程，跳过非运行状态的进程
            if !config.show_idle && state != 'R' {
                continue;
            }

            let comm = process.try_get::<Comm>().unwrap_or_default();
            let cmdline = process.try_get::<Cmdline>().unwrap_or_default();
            let priority = process.try_get::<Priority>().unwrap_or(0) as i32;
            let nice = process.try_get::<Nice>().unwrap_or(0) as i32;

            // 获取内存信息
            let virt = process.try_get::<VsizeBytes>().unwrap_or(0) / 1024; // 转换为 KiB
            let res = process.try_get::<RssBytes>().unwrap_or(0) / 1024; // 转换为 KiB
            let shr = self.get_shared_memory(pid);

            // 获取用户信息
            let euid = process.try_get::<Euid>().unwrap_or(0);
            let user = self.uid_to_username(euid);

            // 用户过滤
            if let Some(ref filter_user) = config.user_filter {
                if user != *filter_user {
                    continue;
                }
            }

            // 获取 CPU 时间
            let utime = process.try_get::<Utime>().unwrap_or(0);
            let stime = process.try_get::<Stime>().unwrap_or(0);

            // 如果启用累计时间模式，加上子进程时间
            let total_time = if config.cumulative_time {
                let cutime = process.try_get::<Cutime>().unwrap_or(0) as u64;
                let cstime = process.try_get::<Cstime>().unwrap_or(0) as u64;
                utime + stime + cutime + cstime
            } else {
                utime + stime
            };

            // 计算 CPU 使用率
            let cpu_percent = self.calculate_process_cpu_percent(
                pid,
                utime,
                stime,
                time_diff,
                &mut new_process_stats,
            );

            // 计算内存使用率
            let mem_percent = if total_mem > 0.0 {
                (res as f64 * 1024.0 / total_mem / 1024.0) * 100.0
            } else {
                0.0
            };

            // 计算 CPU 时间
            let time = Duration::from_secs(total_time / self.hz);

            result.push(ProcessInfo {
                pid,
                user,
                priority,
                nice,
                virt,
                res,
                shr,
                state,
                cpu_percent,
                mem_percent,
                time,
                command: comm,
                cmdline,
            });
        }

        // 更新缓存
        self.previous_processes = new_process_stats;
        self.previous_uptime = Some(uptime_secs);

        Ok(result)
    }

    /// 计算进程 CPU 使用率
    fn calculate_process_cpu_percent(
        &self,
        pid: i32,
        utime: u64,
        stime: u64,
        time_diff: f64,
        new_stats: &mut HashMap<i32, RawProcessStats>,
    ) -> f64 {
        let current = RawProcessStats { utime, stime };
        let total_time = utime + stime;

        let cpu_percent = if let Some(prev) = self.previous_processes.get(&pid) {
            let prev_total = prev.utime + prev.stime;
            let time_diff_ticks = (time_diff * self.hz as f64) as u64;

            if time_diff_ticks > 0 {
                let cpu_diff = total_time.saturating_sub(prev_total);
                (cpu_diff as f64 / time_diff_ticks as f64) * 100.0
            } else {
                0.0
            }
        } else {
            0.0 // 新进程，第一次采集
        };

        new_stats.insert(pid, current);
        cpu_percent
    }

    /// 获取进程共享内存
    fn get_shared_memory(&self, pid: i32) -> u64 {
        // 从 /proc/[pid]/statm 读取共享内存
        let path = self.proc_path.join(format!("{}/statm", pid));
        if let Ok(content) = fs::read_to_string(&path) {
            let parts: Vec<&str> = content.split_whitespace().collect();
            if parts.len() >= 3 {
                // statm 第三个字段是共享页数
                if let Ok(shared_pages) = parts[2].parse::<u64>() {
                    // 转换为 KiB（假设页大小为 4096 字节）
                    return shared_pages * 4;
                }
            }
        }
        0
    }

    /// 将 UID 转换为用户名
    fn uid_to_username(&self, uid: u32) -> String {
        // 尝试从 /etc/passwd 查找用户名
        if let Ok(content) = fs::read_to_string("/etc/passwd") {
            for line in content.lines() {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 3 {
                    if let Ok(line_uid) = parts[2].parse::<u32>() {
                        if line_uid == uid {
                            return parts[0].to_string();
                        }
                    }
                }
            }
        }

        // 如果找不到，返回 UID 字符串
        uid.to_string()
    }

    /// 清除缓存
    ///
    /// 清除所有缓存的数据，下次采集时将重新计算
    pub fn clear_cache(&mut self) {
        self.previous_cpu = None;
        self.previous_processes.clear();
        self.previous_uptime = None;
        self.sys_info.clear_cache();
    }
}

impl Default for SystemCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== SystemCollector 基本测试 ====================

    #[test]
    fn test_system_collector_new() {
        let collector = SystemCollector::new();
        assert_eq!(collector.proc_path, PathBuf::from("/proc"));
        assert!(collector.previous_cpu.is_none());
        assert!(collector.previous_processes.is_empty());
        assert!(collector.hz > 0);
    }

    #[test]
    fn test_system_collector_with_path() {
        let path = PathBuf::from("/custom/proc");
        let collector = SystemCollector::with_path(path.clone());
        assert_eq!(collector.proc_path, path);
    }

    #[test]
    fn test_system_collector_default() {
        let collector = SystemCollector::default();
        assert_eq!(collector.proc_path, PathBuf::from("/proc"));
    }

    // ==================== read_uptime() 测试 ====================

    #[test]
    fn test_read_uptime() {
        let collector = SystemCollector::new();
        let uptime = collector.read_uptime();
        assert!(uptime.is_ok());
        let uptime_val = uptime.unwrap();
        // 运行时间应该大于 0
        assert!(uptime_val.as_secs() > 0 || uptime_val.as_nanos() > 0);
    }

    #[test]
    fn test_read_uptime_reasonable_value() {
        let collector = SystemCollector::new();
        let uptime = collector.read_uptime().unwrap();
        // 运行时间应该小于 10 年（合理范围）
        let ten_years_secs = 10 * 365 * 24 * 60 * 60;
        assert!(uptime.as_secs() < ten_years_secs);
    }

    // ==================== read_loadavg() 测试 ====================

    #[test]
    fn test_read_loadavg() {
        let collector = SystemCollector::new();
        let loadavg = collector.read_loadavg();
        assert!(loadavg.is_ok());
        let (load1, load5, load15) = loadavg.unwrap();
        // 负载值应该是非负的有限数
        assert!(load1 >= 0.0 && load1.is_finite());
        assert!(load5 >= 0.0 && load5.is_finite());
        assert!(load15 >= 0.0 && load15.is_finite());
    }

    #[test]
    fn test_read_loadavg_reasonable_values() {
        let collector = SystemCollector::new();
        let (load1, load5, load15) = collector.read_loadavg().unwrap();
        // 负载值通常不会超过 1000（即使在高负载系统上）
        assert!(load1 < 1000.0);
        assert!(load5 < 1000.0);
        assert!(load15 < 1000.0);
    }

    // ==================== read_cpu_stats() 测试 ====================

    #[test]
    fn test_read_cpu_stats() {
        let collector = SystemCollector::new();
        let stats = collector.read_cpu_stats();
        assert!(stats.is_ok());
        let stats = stats.unwrap();
        // CPU 统计值应该是非负的
        assert!(stats.user > 0 || stats.idle > 0); // 至少有一些 CPU 时间
    }

    #[test]
    fn test_read_cpu_stats_total() {
        let collector = SystemCollector::new();
        let stats = collector.read_cpu_stats().unwrap();
        // 总 CPU 时间应该大于 0
        assert!(stats.total() > 0);
    }

    // ==================== calculate_cpu_percent() 测试 ====================

    #[test]
    fn test_calculate_cpu_percent_zero_diff() {
        let collector = SystemCollector::new();
        let stats = RawCpuStats::default();
        let result = collector.calculate_cpu_percent(&stats, &stats);
        // 当差值为 0 时，所有百分比应该为 0
        assert_eq!(result.us, 0.0);
        assert_eq!(result.sy, 0.0);
        assert_eq!(result.id, 0.0);
    }

    #[test]
    fn test_calculate_cpu_percent_basic() {
        let collector = SystemCollector::new();
        let prev = RawCpuStats {
            user: 100,
            nice: 0,
            system: 50,
            idle: 850,
            iowait: 0,
            irq: 0,
            softirq: 0,
            steal: 0,
            guest: 0,
            guest_nice: 0,
        };
        let curr = RawCpuStats {
            user: 200,
            nice: 0,
            system: 100,
            idle: 1700,
            iowait: 0,
            irq: 0,
            softirq: 0,
            steal: 0,
            guest: 0,
            guest_nice: 0,
        };
        let result = collector.calculate_cpu_percent(&prev, &curr);
        // 总差值 = 1000，user 差值 = 100，所以 us = 10%
        assert!((result.us - 10.0).abs() < 0.1);
        // system 差值 = 50，所以 sy = 5%
        assert!((result.sy - 5.0).abs() < 0.1);
        // idle 差值 = 850，所以 id = 85%
        assert!((result.id - 85.0).abs() < 0.1);
    }

    #[test]
    fn test_calculate_cpu_percent_sum_to_100() {
        let collector = SystemCollector::new();
        let prev = RawCpuStats {
            user: 100,
            nice: 10,
            system: 50,
            idle: 800,
            iowait: 20,
            irq: 5,
            softirq: 10,
            steal: 5,
            guest: 0,
            guest_nice: 0,
        };
        let curr = RawCpuStats {
            user: 200,
            nice: 20,
            system: 100,
            idle: 1600,
            iowait: 40,
            irq: 10,
            softirq: 20,
            steal: 10,
            guest: 0,
            guest_nice: 0,
        };
        let result = collector.calculate_cpu_percent(&prev, &curr);
        let sum = result.us
            + result.ni
            + result.sy
            + result.id
            + result.wa
            + result.hi
            + result.si
            + result.st;
        // 总和应该接近 100%
        assert!((sum - 100.0).abs() < 1.0);
    }

    // ==================== collect_summary() 测试 ====================

    #[test]
    fn test_collect_summary() {
        let mut collector = SystemCollector::new();
        let summary = collector.collect_summary();
        assert!(summary.is_ok());
        let summary = summary.unwrap();
        // 验证基本字段
        assert!(summary.uptime.as_secs() > 0);
        assert!(summary.load_average.0 >= 0.0);
        assert!(summary.memory.total > 0);
    }

    #[test]
    fn test_collect_summary_current_time() {
        let mut collector = SystemCollector::new();
        let summary = collector.collect_summary().unwrap();
        // 当前时间字符串应该是 HH:MM:SS 格式
        assert_eq!(summary.current_time.len(), 8);
        assert!(summary.current_time.contains(':'));
    }

    #[test]
    fn test_collect_summary_memory_stats() {
        let mut collector = SystemCollector::new();
        let summary = collector.collect_summary().unwrap();
        // 内存统计应该合理
        assert!(summary.memory.total > 0);
        assert!(summary.memory.free <= summary.memory.total);
        assert!(summary.memory.used <= summary.memory.total);
    }

    #[test]
    fn test_collect_summary_task_stats() {
        let mut collector = SystemCollector::new();
        let summary = collector.collect_summary().unwrap();
        // 任务统计应该合理
        assert!(summary.tasks.total > 0);
        // 各状态之和应该等于总数
        let sum = summary.tasks.running
            + summary.tasks.sleeping
            + summary.tasks.stopped
            + summary.tasks.zombie;
        assert_eq!(sum, summary.tasks.total);
    }

    #[test]
    fn test_collect_summary_cpu_stats() {
        let mut collector = SystemCollector::new();
        let summary = collector.collect_summary().unwrap();
        // CPU 统计应该是非负的
        assert!(summary.cpu.us >= 0.0);
        assert!(summary.cpu.sy >= 0.0);
        assert!(summary.cpu.id >= 0.0);
    }

    // ==================== collect_processes() 测试 ====================

    #[test]
    fn test_collect_processes() {
        let mut collector = SystemCollector::new();
        let config = Config::default();
        let processes = collector.collect_processes(&config);
        assert!(processes.is_ok());
        let processes = processes.unwrap();
        // 应该至少有一个进程（当前进程）
        assert!(!processes.is_empty());
    }

    #[test]
    fn test_collect_processes_pid_filter() {
        let mut collector = SystemCollector::new();
        let mut config = Config::default();
        config.pids = vec![1]; // 只获取 PID 1
        let processes = collector.collect_processes(&config).unwrap();
        // 应该只有一个进程或为空（如果 PID 1 不存在）
        assert!(processes.len() <= 1);
        if !processes.is_empty() {
            assert_eq!(processes[0].pid, 1);
        }
    }

    #[test]
    fn test_collect_processes_fields() {
        let mut collector = SystemCollector::new();
        let config = Config::default();
        let processes = collector.collect_processes(&config).unwrap();

        if let Some(process) = processes.first() {
            // 验证进程字段
            assert!(process.pid > 0);
            assert!(!process.user.is_empty());
            assert!(process.cpu_percent >= 0.0);
            assert!(process.mem_percent >= 0.0);
        }
    }

    // ==================== clear_cache() 测试 ====================

    #[test]
    fn test_clear_cache() {
        let mut collector = SystemCollector::new();

        // 先采集一次以填充缓存
        let _ = collector.collect_summary();
        let config = Config::default();
        let _ = collector.collect_processes(&config);

        // 清除缓存
        collector.clear_cache();

        // 验证缓存已清除
        assert!(collector.previous_cpu.is_none());
        assert!(collector.previous_processes.is_empty());
        assert!(collector.previous_uptime.is_none());
    }

    // ==================== 辅助方法测试 ====================

    #[test]
    fn test_get_clock_ticks() {
        let hz = SystemCollector::get_clock_ticks();
        // 时钟频率应该是正数，通常为 100
        assert!(hz > 0);
        // 常见值为 100、250 或 1000
        assert!(hz == 100 || hz == 250 || hz == 1000);
    }

    #[test]
    fn test_uid_to_username_root() {
        let collector = SystemCollector::new();
        let username = collector.uid_to_username(0);
        // UID 0 应该是 root
        assert_eq!(username, "root");
    }

    #[test]
    fn test_uid_to_username_unknown() {
        let collector = SystemCollector::new();
        // 使用一个不太可能存在的 UID
        let username = collector.uid_to_username(99999);
        // 应该返回 UID 字符串
        assert_eq!(username, "99999");
    }

    #[test]
    fn test_get_shared_memory() {
        let collector = SystemCollector::new();
        // 获取 PID 1 的共享内存
        let shr = collector.get_shared_memory(1);
        // 共享内存应该是非负的（可能为 0）
        assert!(shr < u64::MAX);
    }

    // ==================== RawCpuStats 测试 ====================

    #[test]
    fn test_raw_cpu_stats_default() {
        let stats = RawCpuStats::default();
        assert_eq!(stats.user, 0);
        assert_eq!(stats.nice, 0);
        assert_eq!(stats.system, 0);
        assert_eq!(stats.idle, 0);
        assert_eq!(stats.total(), 0);
    }

    #[test]
    fn test_raw_cpu_stats_total() {
        let stats = RawCpuStats {
            user: 100,
            nice: 10,
            system: 50,
            idle: 800,
            iowait: 20,
            irq: 5,
            softirq: 10,
            steal: 5,
            guest: 0,
            guest_nice: 0,
        };
        // total = user + nice + system + idle + iowait + irq + softirq + steal
        assert_eq!(stats.total(), 1000);
    }

    // ==================== 连续采集测试 ====================

    #[test]
    fn test_consecutive_summary_collection() {
        let mut collector = SystemCollector::new();

        // 第一次采集
        let summary1 = collector.collect_summary().unwrap();

        // 第二次采集
        let summary2 = collector.collect_summary().unwrap();

        // 运行时间应该增加或相等
        assert!(summary2.uptime >= summary1.uptime);
    }

    #[test]
    fn test_consecutive_process_collection() {
        let mut collector = SystemCollector::new();
        let config = Config::default();

        // 第一次采集
        let processes1 = collector.collect_processes(&config).unwrap();

        // 第二次采集
        let processes2 = collector.collect_processes(&config).unwrap();

        // 两次采集都应该有进程
        assert!(!processes1.is_empty());
        assert!(!processes2.is_empty());
    }
}
