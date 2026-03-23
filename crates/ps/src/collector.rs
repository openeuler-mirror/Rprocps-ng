//! 进程数据采集模块
//!
//! 本模块负责从 /proc 文件系统采集进程信息。
//! 使用 libproc 库提供的类型安全接口访问进程数据。
//!
//! # 功能
//!
//! - 采集所有进程信息
//! - 采集指定 PID 的进程信息
//! - 采集进程的线程信息
//! - 优雅处理进程退出的情况
//!
//! # 示例
//!
//! ```rust,no_run
//! use ps::collector::Collector;
//!
//! let collector = Collector::new();
//!
//! // 采集所有进程
//! let all_processes = collector.collect_all().unwrap();
//!
//! // 采集指定 PID
//! let process = collector.collect_one(1).unwrap();
//! println!("PID 1: {}", process.comm);
//!
//! // 采集进程的线程
//! let threads = collector.collect_threads(1).unwrap();
//! println!("线程数: {}", threads.len());
//! ```

use crate::error::Result;
use crate::types::{ProcessInfo, ProcessState};

/// 进程数据采集器
///
/// 使用 libproc 库从 /proc 文件系统采集进程信息。
/// 支持采集单个进程、指定 PID 列表或所有进程。
pub struct Collector {
    proc_info: libproc::ProcInfo,
}

impl Default for Collector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector {
    /// 创建新的采集器
    pub fn new() -> Self {
        Self {
            proc_info: libproc::ProcInfo::new(),
        }
    }

    /// 采集所有进程
    ///
    /// 遍历 /proc 目录下的所有进程，采集其信息。
    /// 如果某个进程在采集过程中退出，会被静默跳过。
    pub fn collect_all(&self) -> Result<Vec<ProcessInfo>> {
        let mut processes = Vec::new();

        for process in self.proc_info.processes()? {
            // 进程可能在采集过程中退出，静默跳过
            if let Ok(info) = self.collect_from_process(&process) {
                processes.push(info);
            }
        }

        Ok(processes)
    }

    /// 采集指定 PID 的进程
    ///
    /// 对于不存在的 PID，会被静默跳过。
    pub fn collect_pids(&self, pids: &[i32]) -> Result<Vec<ProcessInfo>> {
        let mut processes = Vec::new();

        for &pid in pids {
            if let Ok(info) = self.collect_one(pid) {
                processes.push(info);
            }
        }

        Ok(processes)
    }

    /// 采集单个进程
    pub fn collect_one(&self, pid: i32) -> Result<ProcessInfo> {
        let process = self.proc_info.process(pid)?;
        self.collect_from_process(&process)
    }

    /// 从 Process 对象采集信息
    fn collect_from_process(&self, process: &libproc::Process) -> Result<ProcessInfo> {
        use libproc::items::*;

        let mut info = ProcessInfo::default();

        // 基本信息
        info.pid = process.pid();
        info.ppid = process.get::<Ppid>().unwrap_or(0);
        info.pgid = process.get::<Pgrp>().unwrap_or(0);
        info.sid = process.get::<Session>().unwrap_or(0);
        info.tpgid = process.get::<Tpgid>().unwrap_or(0);

        // 用户和组 ID
        info.uid = process.get::<Ruid>().unwrap_or(0);
        info.euid = process.get::<Euid>().unwrap_or(0);
        info.gid = process.get::<Rgid>().unwrap_or(0);
        info.egid = process.get::<Egid>().unwrap_or(0);

        // 用户名和组名（有效用户/组）
        info.user = uid_to_name(info.euid);
        info.group = gid_to_name(info.egid);

        // 真实用户名和组名
        info.ruser = uid_to_name(info.uid);
        info.rgroup = gid_to_name(info.gid);

        // 状态
        let state_char = process.get::<State>().unwrap_or('?');
        info.state = ProcessState::from_char(state_char);
        info.nice = process.get::<Nice>().unwrap_or(0) as i32;
        info.priority = process.get::<Priority>().unwrap_or(0) as i32;

        // 时间
        info.start_time = process.get::<Starttime>().unwrap_or(0);
        info.utime = process.get::<Utime>().unwrap_or(0);
        info.stime = process.get::<Stime>().unwrap_or(0);
        info.cutime = process.get::<Cutime>().unwrap_or(0) as u64;
        info.cstime = process.get::<Cstime>().unwrap_or(0) as u64;
        info.cpu_time = info.utime + info.stime;

        // 内存
        info.vsize = process.get::<VsizeBytes>().unwrap_or(0);
        info.rss = process.get::<RssBytes>().unwrap_or(0);
        info.vm_lck = process.get::<VmLck>().unwrap_or(0);

        // TTY
        info.tty_nr = process.get::<TtyNr>().unwrap_or(0);
        info.tty_name = tty_nr_to_name(info.tty_nr);

        // 命令
        info.comm = process.get::<Comm>().unwrap_or_default();
        info.cmdline = process.get::<Cmdline>().unwrap_or_default();
        info.environ = process.get::<Environ>().ok();
        info.exe = process.get::<Exe>().ok();

        // 线程
        info.num_threads = process.get::<ThreadCount>().unwrap_or(1) as i32;

        // 其他
        info.flags = process.get::<Flags>().unwrap_or(0);
        info.wchan = process
            .get::<Wchan>()
            .ok()
            .filter(|s| !s.is_empty() && s != "0");
        info.processor = Some(process.get::<Processor>().unwrap_or(0));
        info.policy = Some(process.get::<Policy>().unwrap_or(0) as i32);

        // 计算 CPU 使用率
        let hz = get_hz();
        let uptime = get_uptime_seconds();
        if hz > 0.0 {
            let start_secs = info.start_time as f64 / hz;
            let cpu_secs = info.cpu_time as f64 / hz;
            let elapsed = uptime - start_secs;
            info.cpu_percent = if elapsed > 0.0 {
                100.0 * cpu_secs / elapsed
            } else {
                0.0
            };
        }

        // 计算内存使用率
        let total_mem = get_total_memory();
        if total_mem > 0 {
            info.mem_percent = 100.0 * (info.rss as f64) / (total_mem as f64);
        }

        // 读取信号掩码
        info.sig_pending = process.get::<SigPending>().unwrap_or(0);
        info.sig_blocked = process.get::<SigBlocked>().unwrap_or(0);
        info.sig_ignored = process.get::<SigIgnored>().unwrap_or(0);
        info.sig_caught = process.get::<SigCaught>().unwrap_or(0);

        // 读取虚拟内存数据（从 /proc/[pid]/statm）
        info.trs = process.get::<Trs>().unwrap_or(0);
        info.drs = process.get::<Drs>().unwrap_or(0);
        info.majflt = process.get::<Majflt>().unwrap_or(0);

        // 提取容器元数据
        if let Some(metadata) = process.container_metadata() {
            info.container_id = metadata.container_id_short.clone();
            info.pod_name = metadata.pod_name.clone();
            info.namespace = metadata.namespace.clone();
        }

        Ok(info)
    }

    /// 采集进程的线程
    ///
    /// 读取 `/proc/[pid]/task` 目录，获取进程的所有线程信息。
    pub fn collect_threads(&self, pid: i32) -> Result<Vec<ProcessInfo>> {
        use libproc::items::ThreadIds;

        let process = self.proc_info.process(pid)?;
        let thread_ids = process.get::<ThreadIds>().unwrap_or_default();

        let mut threads = Vec::new();

        for tid in thread_ids {
            if let Ok(mut info) = self.collect_thread(pid, tid) {
                info.lwp = Some(tid);
                info.is_thread = tid != pid;
                threads.push(info);
            }
        }

        Ok(threads)
    }

    /// 采集单个线程的信息
    fn collect_thread(&self, pid: i32, tid: i32) -> Result<ProcessInfo> {
        // 线程信息在 /proc/[pid]/task/[tid] 目录下
        // 但 libproc 的 process() 方法可以直接访问线程
        // 因为线程在 /proc 中也有自己的目录
        let thread = self.proc_info.process(tid)?;
        let mut info = self.collect_from_process(&thread)?;

        // 确保 PID 是父进程的 PID
        if tid != pid {
            info.pid = pid;
            info.lwp = Some(tid);
            info.is_thread = true;
        }

        Ok(info)
    }
}

fn get_uptime_seconds() -> f64 {
    if let Ok(content) = std::fs::read_to_string("/proc/uptime") {
        if let Some(first) = content.split_whitespace().next() {
            return first.parse::<f64>().unwrap_or(0.0);
        }
    }
    0.0
}

fn get_hz() -> f64 {
    let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if ticks > 0 {
        ticks as f64
    } else {
        100.0
    }
}

/// 获取系统总内存（字节）
fn get_total_memory() -> u64 {
    static TOTAL_MEM: std::sync::OnceLock<u64> = std::sync::OnceLock::new();

    *TOTAL_MEM.get_or_init(|| {
        if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("MemTotal:") {
                    // 格式: "MemTotal:       16384000 kB"
                    let parts: Vec<&str> = rest.split_whitespace().collect();
                    if let Some(kb_str) = parts.first() {
                        if let Ok(kb) = kb_str.parse::<u64>() {
                            return kb * 1024; // 转换为字节
                        }
                    }
                }
            }
        }
        0
    })
}

/// 将 UID 转换为用户名
///
/// 尝试从 /etc/passwd 获取用户名，如果失败则返回 UID 的字符串表示。
fn uid_to_name(uid: u32) -> String {
    // 使用缓存避免重复读取文件
    static PASSWD_CACHE: std::sync::OnceLock<Vec<(u32, String)>> = std::sync::OnceLock::new();

    let cache = PASSWD_CACHE.get_or_init(|| {
        let mut entries = Vec::new();
        if let Ok(content) = std::fs::read_to_string("/etc/passwd") {
            for line in content.lines() {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 3 {
                    if let Ok(file_uid) = parts[2].parse::<u32>() {
                        entries.push((file_uid, parts[0].to_string()));
                    }
                }
            }
        }
        entries
    });

    cache
        .iter()
        .find(|(id, _)| *id == uid)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| uid.to_string())
}

/// 将 GID 转换为组名
///
/// 尝试从 /etc/group 获取组名，如果失败则返回 GID 的字符串表示。
fn gid_to_name(gid: u32) -> String {
    // 使用缓存避免重复读取文件
    static GROUP_CACHE: std::sync::OnceLock<Vec<(u32, String)>> = std::sync::OnceLock::new();

    let cache = GROUP_CACHE.get_or_init(|| {
        let mut entries = Vec::new();
        if let Ok(content) = std::fs::read_to_string("/etc/group") {
            for line in content.lines() {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 3 {
                    if let Ok(file_gid) = parts[2].parse::<u32>() {
                        entries.push((file_gid, parts[0].to_string()));
                    }
                }
            }
        }
        entries
    });

    cache
        .iter()
        .find(|(id, _)| *id == gid)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| gid.to_string())
}

/// 将 TTY 设备号转换为名称
///
/// 根据主设备号和次设备号确定 TTY 类型和名称。
fn tty_nr_to_name(tty_nr: i32) -> Option<String> {
    if tty_nr == 0 {
        return None;
    }

    let major = (tty_nr >> 8) & 0xff;
    let minor = (tty_nr & 0xff) | ((tty_nr >> 12) & 0xfff00);

    // 常见的 TTY 设备类型
    match major {
        4 => {
            // tty 和 ttyS 设备
            if minor < 64 {
                Some(format!("tty{}", minor))
            } else {
                Some(format!("ttyS{}", minor - 64))
            }
        }
        136..=143 => {
            // pts (伪终端从设备)
            let pts_num = ((major - 136) << 8) | minor;
            Some(format!("pts/{}", pts_num))
        }
        5 => {
            // 控制台和其他特殊设备
            match minor {
                0 => Some("tty".to_string()),
                1 => Some("console".to_string()),
                _ => Some(format!("tty{}", minor)),
            }
        }
        _ => Some(format!("?/{}", tty_nr)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collector_new() {
        let collector = Collector::new();
        // 确保可以创建采集器
        assert!(std::mem::size_of_val(&collector) > 0);
    }

    #[test]
    fn test_collect_one_init() {
        let collector = Collector::new();
        // 采集 init 进程 (PID 1)
        let result = collector.collect_one(1);
        assert!(result.is_ok());

        let info = result.unwrap();
        assert_eq!(info.pid, 1);
        assert_eq!(info.ppid, 0); // init 的父进程是 0
        assert!(!info.comm.is_empty());
    }

    #[test]
    fn test_collect_one_self() {
        let collector = Collector::new();
        let pid = std::process::id() as i32;

        let result = collector.collect_one(pid);
        assert!(result.is_ok());

        let info = result.unwrap();
        assert_eq!(info.pid, pid);
        assert!(info.ppid > 0);
    }

    #[test]
    fn test_collect_one_nonexistent() {
        let collector = Collector::new();
        // 使用一个不太可能存在的 PID
        let result = collector.collect_one(999999);
        assert!(result.is_err());
    }

    #[test]
    fn test_collect_all() {
        let collector = Collector::new();
        let result = collector.collect_all();
        assert!(result.is_ok());

        let processes = result.unwrap();
        // 至少应该有一些进程
        assert!(!processes.is_empty());

        // 应该包含 init 进程
        assert!(processes.iter().any(|p| p.pid == 1));
    }

    #[test]
    fn test_collect_pids() {
        let collector = Collector::new();
        let pids = vec![1, std::process::id() as i32];

        let result = collector.collect_pids(&pids);
        assert!(result.is_ok());

        let processes = result.unwrap();
        assert_eq!(processes.len(), 2);
    }

    #[test]
    fn test_uid_to_name_root() {
        let name = uid_to_name(0);
        assert_eq!(name, "root");
    }

    #[test]
    fn test_gid_to_name_root() {
        let name = gid_to_name(0);
        assert_eq!(name, "root");
    }

    #[test]
    fn test_tty_nr_to_name_zero() {
        let name = tty_nr_to_name(0);
        assert!(name.is_none());
    }

    #[test]
    fn test_tty_nr_to_name_pts() {
        // pts/0 的设备号: major=136, minor=0
        let tty_nr = 136 << 8;
        let name = tty_nr_to_name(tty_nr);
        assert_eq!(name, Some("pts/0".to_string()));
    }

    #[test]
    fn test_tty_nr_to_name_tty() {
        // tty1 的设备号: major=4, minor=1
        let tty_nr = (4 << 8) | 1;
        let name = tty_nr_to_name(tty_nr);
        assert_eq!(name, Some("tty1".to_string()));
    }
}
