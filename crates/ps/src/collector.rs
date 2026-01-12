//! 进程数据采集模块
//!
//! 本模块负责从 /proc 文件系统采集进程信息。

use crate::error::Result;
use crate::types::{ProcessInfo, ProcessState};

/// 进程数据采集器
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
    pub fn collect_all(&self) -> Result<Vec<ProcessInfo>> {
        let mut processes = Vec::new();

        for process in self.proc_info.processes()? {
            if let Ok(info) = self.collect_from_process(&process) {
                processes.push(info);
            }
        }

        Ok(processes)
    }

    /// 采集指定 PID 的进程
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
        info.pgid = process.get::<Tpgid>().unwrap_or(0);
        info.sid = process.get::<Session>().unwrap_or(0);

        // 用户和组
        info.uid = process.get::<Ruid>().unwrap_or(0);
        info.euid = process.get::<Euid>().unwrap_or(0);
        info.gid = process.get::<Rgid>().unwrap_or(0);
        info.egid = process.get::<Egid>().unwrap_or(0);

        // 用户名和组名
        info.user = uid_to_name(info.euid);
        info.group = gid_to_name(info.egid);

        // 状态
        let state_char = process.get::<State>().unwrap_or('?');
        info.state = ProcessState::from_char(state_char);
        info.nice = process.get::<Nice>().unwrap_or(0) as i32;
        info.priority = process.get::<Priority>().unwrap_or(0) as i32;

        // 时间
        info.start_time = process.get::<Starttime>().unwrap_or(0);
        let utime = process.get::<Utime>().unwrap_or(0);
        let stime = process.get::<Stime>().unwrap_or(0);
        info.cpu_time = utime + stime;

        // 内存
        info.vsize = process.get::<VsizeBytes>().unwrap_or(0);
        info.rss = process.get::<RssBytes>().unwrap_or(0);

        // TTY
        info.tty_nr = process.get::<TtyNr>().unwrap_or(0);
        info.tty_name = tty_nr_to_name(info.tty_nr);

        // 命令
        info.comm = process.get::<Comm>().unwrap_or_default();
        info.cmdline = process.get::<Cmdline>().unwrap_or_default();

        // 线程
        info.num_threads = process.get::<ThreadCount>().unwrap_or(1) as i32;

        // 其他
        info.flags = process.get::<Flags>().unwrap_or(0);

        Ok(info)
    }

    /// 采集进程的线程
    pub fn collect_threads(&self, pid: i32) -> Result<Vec<ProcessInfo>> {
        let mut threads = Vec::new();

        // 读取 /proc/[pid]/task 目录
        let task_path = format!("/proc/{}/task", pid);
        if let Ok(entries) = std::fs::read_dir(&task_path) {
            for entry in entries.flatten() {
                if let Ok(tid) = entry.file_name().to_string_lossy().parse::<i32>() {
                    if let Ok(mut info) = self.collect_one(tid) {
                        info.lwp = Some(tid);
                        threads.push(info);
                    }
                }
            }
        }

        Ok(threads)
    }
}

/// 将 UID 转换为用户名
fn uid_to_name(uid: u32) -> String {
    // 尝试从 /etc/passwd 获取用户名
    if let Ok(content) = std::fs::read_to_string("/etc/passwd") {
        for line in content.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 3 {
                if let Ok(file_uid) = parts[2].parse::<u32>() {
                    if file_uid == uid {
                        return parts[0].to_string();
                    }
                }
            }
        }
    }
    uid.to_string()
}

/// 将 GID 转换为组名
fn gid_to_name(gid: u32) -> String {
    // 尝试从 /etc/group 获取组名
    if let Ok(content) = std::fs::read_to_string("/etc/group") {
        for line in content.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 3 {
                if let Ok(file_gid) = parts[2].parse::<u32>() {
                    if file_gid == gid {
                        return parts[0].to_string();
                    }
                }
            }
        }
    }
    gid.to_string()
}

/// 将 TTY 设备号转换为名称
fn tty_nr_to_name(tty_nr: i32) -> Option<String> {
    if tty_nr == 0 {
        return None;
    }

    let major = (tty_nr >> 8) & 0xff;
    let minor = (tty_nr & 0xff) | ((tty_nr >> 12) & 0xfff00);

    // 常见的 TTY 设备
    match major {
        4 => {
            // tty
            if minor < 64 {
                Some(format!("tty{}", minor))
            } else {
                Some(format!("ttyS{}", minor - 64))
            }
        }
        136..=143 => {
            // pts
            let pts_num = ((major - 136) << 8) | minor;
            Some(format!("pts/{}", pts_num))
        }
        _ => Some(format!("?/{}", tty_nr)),
    }
}
