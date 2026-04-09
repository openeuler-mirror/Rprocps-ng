//! ProcessData - 进程数据的内部存储结构

use std::sync::OnceLock;
use std::path::PathBuf;
#[cfg(feature = "container")]
use crate::container::{ContainerMetadata, ContainerExtractor};

/// 进程数据的内部存储
///
/// 使用 OnceLock 实现懒加载和缓存。
/// 每个字段只在第一次访问时读取和解析，之后会被缓存。
#[derive(Debug)]
pub struct ProcessData {
    /// 进程ID（总是可用）
    pub pid: i32,

    /// /proc/[pid]/stat 的数据
    stat: OnceLock<StatData>,

    /// /proc/[pid]/status 的数据
    status: OnceLock<StatusData>,

    /// /proc/[pid]/cmdline 的数据
    cmdline: OnceLock<Vec<String>>,

    /// /proc/[pid]/environ 的数据
    environ: OnceLock<Vec<String>>,

    /// /proc/[pid]/comm 的数据
    comm: OnceLock<String>,

    /// /proc/[pid]/cwd 的数据
    cwd: OnceLock<PathBuf>,

    /// /proc/[pid]/exe 的数据
    exe: OnceLock<PathBuf>,

    /// /proc/[pid]/io 的数据
    io: OnceLock<IoData>,

    /// /proc/[pid]/statm 的数据
    statm: OnceLock<StatmData>,

    /// 网络连接统计数据
    net: OnceLock<NetData>,

    /// 线程信息数据
    threads: OnceLock<ThreadsData>,

    /// 容器元数据 (惰性加载)
    #[cfg(feature = "container")]
    container_metadata: OnceLock<Option<ContainerMetadata>>,
}

impl ProcessData {
    /// 创建一个新的 ProcessData
    pub fn new(pid: i32) -> Self {
        Self {
            pid,
            stat: OnceLock::new(),
            status: OnceLock::new(),
            cmdline: OnceLock::new(),
            environ: OnceLock::new(),
            comm: OnceLock::new(),
            cwd: OnceLock::new(),
            exe: OnceLock::new(),
            io: OnceLock::new(),
            statm: OnceLock::new(),
            net: OnceLock::new(),
            threads: OnceLock::new(),
            #[cfg(feature = "container")]
            container_metadata: OnceLock::new(),
        }
    }

    /// 获取或加载 stat 数据
    pub fn stat(&self) -> super::Result<&StatData> {
        if let Some(data) = self.stat.get() {
            Ok(data)
        } else {
            let data = StatData::load(self.pid)?;
            let _ = self.stat.set(data);
            Ok(self.stat.get().unwrap())
        }
    }

    /// 获取或加载 status 数据
    pub fn status(&self) -> super::Result<&StatusData> {
        if let Some(data) = self.status.get() {
            Ok(data)
        } else {
            let data = StatusData::load(self.pid)?;
            let _ = self.status.set(data);
            Ok(self.status.get().unwrap())
        }
    }

    /// 获取或加载 cmdline 数据
    pub fn cmdline(&self) -> super::Result<&Vec<String>> {
        if let Some(data) = self.cmdline.get() {
            Ok(data)
        } else {
            let data = load_cmdline(self.pid)?;
            let _ = self.cmdline.set(data);
            Ok(self.cmdline.get().unwrap())
        }
    }

    /// 获取或加载 environ 数据
    pub fn environ(&self) -> super::Result<&Vec<String>> {
        if let Some(data) = self.environ.get() {
            Ok(data)
        } else {
            let data = load_environ(self.pid)?;
            let _ = self.environ.set(data);
            Ok(self.environ.get().unwrap())
        }
    }

    /// 获取或加载 comm 数据
    pub fn comm(&self) -> super::Result<&String> {
        if let Some(data) = self.comm.get() {
            Ok(data)
        } else {
            let data = load_comm(self.pid)?;
            let _ = self.comm.set(data);
            Ok(self.comm.get().unwrap())
        }
    }

    /// 获取或加载 cwd 数据
    pub fn cwd(&self) -> super::Result<&PathBuf> {
        if let Some(data) = self.cwd.get() {
            Ok(data)
        } else {
            let data = load_cwd(self.pid)?;
            let _ = self.cwd.set(data);
            Ok(self.cwd.get().unwrap())
        }
    }

    /// 获取或加载 exe 数据
    pub fn exe(&self) -> super::Result<&PathBuf> {
        if let Some(data) = self.exe.get() {
            Ok(data)
        } else {
            let data = load_exe(self.pid)?;
            let _ = self.exe.set(data);
            Ok(self.exe.get().unwrap())
        }
    }

    /// 获取或加载 io 数据
    pub fn io(&self) -> super::Result<&IoData> {
        if let Some(data) = self.io.get() {
            Ok(data)
        } else {
            let data = IoData::load(self.pid)?;
            let _ = self.io.set(data);
            Ok(self.io.get().unwrap())
        }
    }

    /// 获取或加载 statm 数据
    pub fn statm(&self) -> super::Result<&StatmData> {
        if let Some(data) = self.statm.get() {
            Ok(data)
        } else {
            let data = StatmData::load(self.pid)?;
            let _ = self.statm.set(data);
            Ok(self.statm.get().unwrap())
        }
    }

    /// 获取或加载网络数据
    pub fn net(&self) -> super::Result<&NetData> {
        if let Some(data) = self.net.get() {
            Ok(data)
        } else {
            let data = NetData::load(self.pid)?;
            let _ = self.net.set(data);
            Ok(self.net.get().unwrap())
        }
    }

    /// 获取或加载线程数据
    pub fn threads(&self) -> super::Result<&ThreadsData> {
        if let Some(data) = self.threads.get() {
            Ok(data)
        } else {
            let data = ThreadsData::load(self.pid)?;
            let _ = self.threads.set(data);
            Ok(self.threads.get().unwrap())
        }
    }

    /// 获取或加载容器元数据
    ///
    /// 使用全局容器提取器惰性加载容器元数据。
    /// 如果提取失败,返回 None 而不是错误,确保容器感知功能的失败不影响其他功能。
    #[cfg(feature = "container")]
    pub fn container_metadata(&self) -> &Option<ContainerMetadata> {
        self.container_metadata.get_or_init(|| {
            crate::container::get_container_extractor()
                .extract(self.pid)
                .ok()
        })
    }
}

/// /proc/[pid]/stat 文件的解析数据
#[derive(Debug, Clone)]
pub struct StatData {
    pub pid: i32,
    pub comm: String,
    pub state: char,
    pub ppid: i32,
    pub pgrp: i32,
    pub session: i32,
    pub tty_nr: i32,
    pub tpgid: i32,
    pub flags: u32,
    pub minflt: u64,
    pub cminflt: u64,
    pub majflt: u64,
    pub cmajflt: u64,
    pub utime: u64,
    pub stime: u64,
    pub cutime: i64,
    pub cstime: i64,
    pub priority: i64,
    pub nice: i64,
    pub num_threads: i64,
    pub itrealvalue: i64,
    pub starttime: u64,
    pub vsize: u64,
    pub rss: i64,
    pub processor: i32,
    pub policy: u32,
}

impl StatData {
    /// 从 /proc/[pid]/stat 加载数据
    fn load(pid: i32) -> super::Result<Self> {
        use super::Error;
        use std::fs;

        let path = format!("/proc/{pid}/stat");
        let content = fs::read_to_string(&path).map_err(Error::Io)?;

        Self::parse(&content).ok_or_else(|| Error::ParseError {
            field: "stat".to_string(),
            message: format!("Failed to parse {path}"),
        })
    }

    /// 解析 stat 文件内容
    fn parse(content: &str) -> Option<Self> {
        // stat 文件格式：pid (comm) state ppid ...
        // comm 可能包含空格和括号，需要特殊处理

        let content = content.trim();

        // 找到 comm 的起始和结束位置
        let comm_start = content.find('(')?;
        let comm_end = content.rfind(')')?;

        if comm_start >= comm_end {
            return None;
        }

        // 提取 pid
        let pid_str = content[..comm_start].trim();
        let pid: i32 = pid_str.parse().ok()?;

        // 提取 comm（去掉括号）
        let comm = content[comm_start + 1..comm_end].to_string();

        // 提取剩余字段
        let rest = &content[comm_end + 1..].trim();
        let fields: Vec<&str> = rest.split_whitespace().collect();

        if fields.len() < 42 {
            return None;
        }

        Some(Self {
            pid,
            comm,
            state: fields[0].chars().next()?,
            ppid: fields[1].parse().ok()?,
            pgrp: fields[2].parse().ok()?,
            session: fields[3].parse().ok()?,
            tty_nr: fields[4].parse().ok()?,
            tpgid: fields[5].parse().ok()?,
            flags: fields[6].parse().ok()?,
            minflt: fields[7].parse().ok()?,
            cminflt: fields[8].parse().ok()?,
            majflt: fields[9].parse().ok()?,
            cmajflt: fields[10].parse().ok()?,
            utime: fields[11].parse().ok()?,
            stime: fields[12].parse().ok()?,
            cutime: fields[13].parse().ok()?,
            cstime: fields[14].parse().ok()?,
            priority: fields[15].parse().ok()?,
            nice: fields[16].parse().ok()?,
            num_threads: fields[17].parse().ok()?,
            itrealvalue: fields[18].parse().ok()?,
            starttime: fields[19].parse().ok()?,
            vsize: fields[20].parse().ok()?,
            rss: fields[21].parse().ok()?,
            processor: fields[36].parse().unwrap_or(0),
            policy: fields[38].parse().unwrap_or(0),
        })
    }
}

/// /proc/[pid]/status 文件的解析数据
#[derive(Debug, Clone, Default)]
pub struct StatusData {
    pub uid: Option<[u32; 4]>, // Real, Effective, Saved, Filesystem
    pub gid: Option<[u32; 4]>, // Real, Effective, Saved, Filesystem
    pub vm_peak: Option<u64>,
    pub vm_size: Option<u64>,
    pub vm_lck: Option<u64>,
    pub vm_rss: Option<u64>,
    // 信号掩码
    pub sig_pnd: Option<u64>,
    pub sig_blk: Option<u64>,
    pub sig_ign: Option<u64>,
    pub sig_cgt: Option<u64>,
}

impl StatusData {
    /// 从 /proc/[pid]/status 加载数据
    fn load(pid: i32) -> super::Result<Self> {
        use super::Error;
        use std::fs;

        let path = format!("/proc/{pid}/status");
        let content = fs::read_to_string(&path).map_err(Error::Io)?;

        Ok(Self::parse(&content))
    }

    /// 解析 status 文件内容
    fn parse(content: &str) -> Self {
        let mut data = Self::default();

        for line in content.lines() {
            let parts: Vec<&str> = line.splitn(2, ':').collect();
            if parts.len() != 2 {
                continue;
            }

            let key = parts[0].trim();
            let value = parts[1].trim();

            match key {
                "Uid" => {
                    let ids: Vec<u32> = value
                        .split_whitespace()
                        .filter_map(|s| s.parse().ok())
                        .collect();
                    if ids.len() == 4 {
                        data.uid = Some([ids[0], ids[1], ids[2], ids[3]]);
                    }
                }
                "Gid" => {
                    let ids: Vec<u32> = value
                        .split_whitespace()
                        .filter_map(|s| s.parse().ok())
                        .collect();
                    if ids.len() == 4 {
                        data.gid = Some([ids[0], ids[1], ids[2], ids[3]]);
                    }
                }
                "VmPeak" => {
                    data.vm_peak = parse_kb_value(value);
                }
                "VmSize" => {
                    data.vm_size = parse_kb_value(value);
                }
                "VmLck" => {
                    data.vm_lck = parse_kb_value(value);
                }
                "VmRSS" => {
                    data.vm_rss = parse_kb_value(value);
                }
                "SigPnd" => {
                    data.sig_pnd = u64::from_str_radix(value, 16).ok();
                }
                "SigBlk" => {
                    data.sig_blk = u64::from_str_radix(value, 16).ok();
                }
                "SigIgn" => {
                    data.sig_ign = u64::from_str_radix(value, 16).ok();
                }
                "SigCgt" => {
                    data.sig_cgt = u64::from_str_radix(value, 16).ok();
                }
                _ => {}
            }
        }

        data
    }
}

/// /proc/[pid]/io 文件的解析数据
#[derive(Debug, Clone, Default)]
pub struct IoData {
    pub rchar: u64,
    pub wchar: u64,
    pub syscr: u64,
    pub syscw: u64,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub cancelled_write_bytes: u64,
}

impl IoData {
    /// 从 /proc/[pid]/io 加载数据
    fn load(pid: i32) -> super::Result<Self> {
        use super::Error;
        use std::fs;

        let path = format!("/proc/{pid}/io");
        let content = fs::read_to_string(&path).map_err(Error::Io)?;

        Ok(Self::parse(&content))
    }

    /// 解析 io 文件内容
    fn parse(content: &str) -> Self {
        let mut data = Self::default();

        for line in content.lines() {
            let parts: Vec<&str> = line.splitn(2, ':').collect();
            if parts.len() != 2 {
                continue;
            }

            let key = parts[0].trim();
            let value = parts[1].trim();

            if let Ok(val) = value.parse::<u64>() {
                match key {
                    "rchar" => data.rchar = val,
                    "wchar" => data.wchar = val,
                    "syscr" => data.syscr = val,
                    "syscw" => data.syscw = val,
                    "read_bytes" => data.read_bytes = val,
                    "write_bytes" => data.write_bytes = val,
                    "cancelled_write_bytes" => data.cancelled_write_bytes = val,
                    _ => {}
                }
            }
        }

        data
    }
}

/// /proc/[pid]/statm 文件的解析数据
///
/// statm 文件包含进程内存使用的统计信息（以页为单位）
#[derive(Debug, Clone, Default)]
pub struct StatmData {
    /// 总程序大小（页）
    pub size: u64,
    /// 常驻内存大小（页）
    pub resident: u64,
    /// 共享页数
    pub shared: u64,
    /// 文本（代码）段大小（页）
    pub text: u64,
    /// 库大小（未使用，总是 0）
    pub lib: u64,
    /// 数据 + 栈大小（页）
    pub data: u64,
    /// 脏页数（未使用，总是 0）
    pub dt: u64,
}

impl StatmData {
    /// 从 /proc/[pid]/statm 加载数据
    fn load(pid: i32) -> super::Result<Self> {
        use super::Error;
        use std::fs;

        let path = format!("/proc/{pid}/statm");
        let content = fs::read_to_string(&path).map_err(Error::Io)?;

        Ok(Self::parse(&content))
    }

    /// 解析 statm 文件内容
    ///
    /// statm 格式：size resident shared text lib data dt
    /// 所有值都以页为单位
    fn parse(content: &str) -> Self {
        let parts: Vec<&str> = content.split_whitespace().collect();
        let mut data = Self::default();

        if parts.len() >= 7 {
            data.size = parts[0].parse().unwrap_or(0);
            data.resident = parts[1].parse().unwrap_or(0);
            data.shared = parts[2].parse().unwrap_or(0);
            data.text = parts[3].parse().unwrap_or(0);
            data.lib = parts[4].parse().unwrap_or(0);
            data.data = parts[5].parse().unwrap_or(0);
            data.dt = parts[6].parse().unwrap_or(0);
        }

        data
    }
}

/// 网络连接统计数据
#[derive(Debug, Clone, Default)]
pub struct NetData {
    pub tcp_connections: usize,
    pub tcp6_connections: usize,
    pub udp_sockets: usize,
    pub udp6_sockets: usize,
    pub unix_sockets: usize,
}

impl NetData {
    /// 从 /proc/[pid]/fd 加载网络数据
    ///
    /// 通过检查文件描述符来统计网络连接
    fn load(pid: i32) -> super::Result<Self> {
        use std::fs;

        let fd_dir = format!("/proc/{pid}/fd");
        let mut data = Self::default();

        // 尝试读取 fd 目录，如果失败则返回默认值（权限不足等）
        let entries = match fs::read_dir(&fd_dir) {
            Ok(entries) => entries,
            Err(_) => return Ok(data), // 权限不足时返回空数据
        };

        for entry in entries.flatten() {
            if let Ok(link) = fs::read_link(entry.path()) {
                if let Some(link_str) = link.to_str() {
                    // 检查链接目标类型
                    if link_str.starts_with("socket:[") {
                        // 这是一个套接字，尝试确定类型
                        // 注意：这是一个简化的实现
                        // 更准确的方法需要解析 /proc/net/ 下的文件
                        data.unix_sockets += 1;
                    }
                }
            }
        }

        // 尝试从 /proc/net/ 文件中获取更准确的统计
        if let Ok(tcp_count) = count_net_connections(pid, "tcp") {
            data.tcp_connections = tcp_count;
        }
        if let Ok(tcp6_count) = count_net_connections(pid, "tcp6") {
            data.tcp6_connections = tcp6_count;
        }
        if let Ok(udp_count) = count_net_connections(pid, "udp") {
            data.udp_sockets = udp_count;
        }
        if let Ok(udp6_count) = count_net_connections(pid, "udp6") {
            data.udp6_sockets = udp6_count;
        }

        Ok(data)
    }
}

/// 统计特定协议的网络连接数
fn count_net_connections(pid: i32, protocol: &str) -> super::Result<usize> {
    use super::Error;
    use std::fs;

    let path = format!("/proc/net/{protocol}");
    let content = fs::read_to_string(&path).map_err(Error::Io)?;

    // 获取进程的 inode 列表
    let inodes = get_process_socket_inodes(pid)?;

    // 统计匹配的连接
    let mut count = 0;
    for line in content.lines().skip(1) {
        // 跳过标题行
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() > 9 {
            if let Ok(inode) = fields[9].parse::<u64>() {
                if inodes.contains(&inode) {
                    count += 1;
                }
            }
        }
    }

    Ok(count)
}

/// 获取进程的所有套接字 inode
fn get_process_socket_inodes(pid: i32) -> super::Result<Vec<u64>> {
    use super::Error;
    use std::fs;

    let fd_dir = format!("/proc/{pid}/fd");
    let mut inodes = Vec::new();

    let entries = fs::read_dir(&fd_dir).map_err(Error::Io)?;

    for entry in entries.flatten() {
        if let Ok(link) = fs::read_link(entry.path()) {
            if let Some(link_str) = link.to_str() {
                if link_str.starts_with("socket:[") {
                    // 提取 inode: socket:[12345]
                    if let Some(inode_str) = link_str.strip_prefix("socket:[") {
                        if let Some(inode_str) = inode_str.strip_suffix("]") {
                            if let Ok(inode) = inode_str.parse::<u64>() {
                                inodes.push(inode);
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(inodes)
}

/// 线程信息数据
#[derive(Debug, Clone)]
pub struct ThreadsData {
    pub thread_count: usize,
    pub thread_ids: Vec<i32>,
}

impl ThreadsData {
    /// 从 /proc/[pid]/task 加载线程数据
    fn load(pid: i32) -> super::Result<Self> {
        use super::Error;
        use std::fs;

        let task_dir = format!("/proc/{pid}/task");
        let mut thread_ids = Vec::new();

        let entries = fs::read_dir(&task_dir).map_err(Error::Io)?;

        for entry in entries.flatten() {
            if let Ok(file_name) = entry.file_name().into_string() {
                if let Ok(tid) = file_name.parse::<i32>() {
                    thread_ids.push(tid);
                }
            }
        }

        thread_ids.sort_unstable();
        let thread_count = thread_ids.len();

        Ok(Self {
            thread_count,
            thread_ids,
        })
    }
}

/// 解析带 kB 单位的值
fn parse_kb_value(s: &str) -> Option<u64> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.is_empty() {
        return None;
    }

    let value: u64 = parts[0].parse().ok()?;
    Some(value * 1024) // 转换为字节
}

/// 加载 /proc/[pid]/cmdline
fn load_cmdline(pid: i32) -> super::Result<Vec<String>> {
    use super::Error;
    use std::fs;

    let path = format!("/proc/{pid}/cmdline");
    let content = fs::read(&path).map_err(Error::Io)?;

    // cmdline 使用 null 字节分隔参数
    let args: Vec<String> = content
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect();

    Ok(args)
}

/// 加载 /proc/[pid]/environ
fn load_environ(pid: i32) -> super::Result<Vec<String>> {
    use std::fs;

    let path = format!("/proc/{pid}/environ");
    // environ 文件可能不可读（权限问题），这种情况下返回空列表而不是错误
    let content = match fs::read(&path) {
        Ok(c) => c,
        Err(_) => return Ok(Vec::new()),
    };

    // environ 使用 null 字节分隔环境变量
    let envs: Vec<String> = content
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect();

    Ok(envs)
}

/// 加载 /proc/[pid]/comm
fn load_comm(pid: i32) -> super::Result<String> {
    use super::Error;
    use std::fs;

    let path = format!("/proc/{pid}/comm");
    let content = fs::read_to_string(&path).map_err(Error::Io)?;

    Ok(content.trim().to_string())
}

/// 加载 /proc/[pid]/cwd
fn load_cwd(pid: i32) -> super::Result<PathBuf> {
    use super::Error;
    use std::fs;

    let path = format!("/proc/{pid}/cwd");
    fs::read_link(&path).map_err(Error::Io)
}

/// 加载 /proc/[pid]/exe
fn load_exe(pid: i32) -> super::Result<PathBuf> {
    use super::Error;
    use std::fs;

    let path = format!("/proc/{pid}/exe");
    fs::read_link(&path).map_err(Error::Io)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_stat_simple() {
        // 完整的 stat 格式需要至少 44 个字段
        let content = "1 (systemd) S 0 1 1 0 -1 4194560 12345 67890 111 222 100 50 10 5 20 0 1 0 12345 123456 789 18446744073709551615 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0";
        let stat = StatData::parse(content).unwrap();

        assert_eq!(stat.pid, 1);
        assert_eq!(stat.comm, "systemd");
        assert_eq!(stat.state, 'S');
        assert_eq!(stat.ppid, 0);
        assert_eq!(stat.utime, 100);
        assert_eq!(stat.stime, 50);
    }

    #[test]
    fn test_parse_stat_with_spaces_in_comm() {
        // 完整的 stat 格式需要至少 44 个字段
        let content = "1234 (my process name) R 1 1234 1234 0 -1 0 0 0 0 0 10 5 0 0 20 0 2 0 12345 123456 789 18446744073709551615 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0";
        let stat = StatData::parse(content).unwrap();

        assert_eq!(stat.pid, 1234);
        assert_eq!(stat.comm, "my process name");
        assert_eq!(stat.state, 'R');
        assert_eq!(stat.ppid, 1);
    }

    #[test]
    fn test_parse_status() {
        let content = r#"
Uid:	1000	1000	1000	1000
Gid:	1000	1000	1000	1000
VmPeak:	  123456 kB
VmSize:	  100000 kB
VmRSS:	   50000 kB
"#;
        let status = StatusData::parse(content);

        assert_eq!(status.uid, Some([1000, 1000, 1000, 1000]));
        assert_eq!(status.gid, Some([1000, 1000, 1000, 1000]));
        assert_eq!(status.vm_peak, Some(123456 * 1024));
        assert_eq!(status.vm_size, Some(100000 * 1024));
        assert_eq!(status.vm_rss, Some(50000 * 1024));
    }

    #[test]
    fn test_parse_io() {
        let content = r#"
rchar: 1234567890
wchar: 9876543210
syscr: 12345
syscw: 54321
read_bytes: 1048576
write_bytes: 2097152
cancelled_write_bytes: 4096
"#;
        let io = IoData::parse(content);

        assert_eq!(io.rchar, 1234567890);
        assert_eq!(io.wchar, 9876543210);
        assert_eq!(io.syscr, 12345);
        assert_eq!(io.syscw, 54321);
        assert_eq!(io.read_bytes, 1048576);
        assert_eq!(io.write_bytes, 2097152);
        assert_eq!(io.cancelled_write_bytes, 4096);
    }

    #[test]
    fn test_net_data_default() {
        let net = NetData::default();
        assert_eq!(net.tcp_connections, 0);
        assert_eq!(net.tcp6_connections, 0);
        assert_eq!(net.udp_sockets, 0);
        assert_eq!(net.udp6_sockets, 0);
        assert_eq!(net.unix_sockets, 0);
    }

    #[test]
    fn test_threads_data_load() {
        // 测试加载init进程的线程信息
        let threads = ThreadsData::load(1);
        assert!(threads.is_ok());

        if let Ok(threads) = threads {
            // init进程至少有一个线程
            assert!(threads.thread_count >= 1);
            assert!(!threads.thread_ids.is_empty());
            // 主线程ID应该等于进程ID
            assert!(threads.thread_ids.contains(&1));
        }
    }

    #[test]
    fn test_process_data_lazy_loading() {
        let data = ProcessData::new(1);

        // 初始状态下，所有 OnceCell 都是空的
        assert!(data.stat.get().is_none());
        assert!(data.status.get().is_none());
        assert!(data.io.get().is_none());
        assert!(data.net.get().is_none());
        assert!(data.threads.get().is_none());

        // 第一次访问会触发加载（如果进程存在）
        // 这里我们只测试结构，不测试实际加载
    }

    #[test]
    fn test_parse_stat_abnormal() {
        // 空字符串
        assert!(StatData::parse("").is_none());

        // 缺少字段
        assert!(StatData::parse("1 (comm) S 0 1 1").is_none());

        // 非法 PID
        assert!(StatData::parse("abc (comm) S 0 1 1 0 -1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0").is_none());

        // 括号不匹配
        assert!(StatData::parse("1 comm) S 0 1 1 0 -1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0").is_none());
    }

    #[test]
    fn test_parse_status_abnormal() {
        // 非法 Uid 格式
        let content = "Uid: abc def ghi jkl";
        let status = StatusData::parse(content);
        assert!(status.uid.is_none());

        // 缺少字段
        let content = "Uid: 1000 1000";
        let status = StatusData::parse(content);
        assert!(status.uid.is_none());

        // 非法数字
        let content = "VmSize: abc kB";
        let status = StatusData::parse(content);
        assert!(status.vm_size.is_none());
    }

    #[test]
    fn test_parse_io_abnormal() {
        // 非法数字
        let content = "rchar: abc";
        let io = IoData::parse(content);
        assert_eq!(io.rchar, 0);

        // 畸形行
        let content = "rchar abc";
        let io = IoData::parse(content);
        assert_eq!(io.rchar, 0);
    }
}
