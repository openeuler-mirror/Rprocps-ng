//! ProcessData - 进程数据的内部存储结构

use once_cell::sync::OnceCell;
use std::path::PathBuf;

/// 进程数据的内部存储
///
/// 使用 OnceCell 实现懒加载和缓存。
/// 每个字段只在第一次访问时读取和解析，之后会被缓存。
#[derive(Debug)]
pub struct ProcessData {
    /// 进程ID（总是可用）
    pub pid: i32,
    
    /// /proc/[pid]/stat 的数据
    stat: OnceCell<StatData>,
    
    /// /proc/[pid]/status 的数据
    status: OnceCell<StatusData>,
    
    /// /proc/[pid]/cmdline 的数据
    cmdline: OnceCell<Vec<String>>,
    
    /// /proc/[pid]/comm 的数据
    comm: OnceCell<String>,
    
    /// /proc/[pid]/cwd 的数据
    cwd: OnceCell<PathBuf>,
    
    /// /proc/[pid]/exe 的数据
    exe: OnceCell<PathBuf>,
}

impl ProcessData {
    /// 创建一个新的 ProcessData
    pub fn new(pid: i32) -> Self {
        Self {
            pid,
            stat: OnceCell::new(),
            status: OnceCell::new(),
            cmdline: OnceCell::new(),
            comm: OnceCell::new(),
            cwd: OnceCell::new(),
            exe: OnceCell::new(),
        }
    }
    
    /// 获取或加载 stat 数据
    pub fn stat(&self) -> super::Result<&StatData> {
        self.stat.get_or_try_init(|| StatData::load(self.pid))
    }
    
    /// 获取或加载 status 数据
    pub fn status(&self) -> super::Result<&StatusData> {
        self.status.get_or_try_init(|| StatusData::load(self.pid))
    }
    
    /// 获取或加载 cmdline 数据
    pub fn cmdline(&self) -> super::Result<&Vec<String>> {
        self.cmdline.get_or_try_init(|| load_cmdline(self.pid))
    }
    
    /// 获取或加载 comm 数据
    pub fn comm(&self) -> super::Result<&String> {
        self.comm.get_or_try_init(|| load_comm(self.pid))
    }
    
    /// 获取或加载 cwd 数据
    pub fn cwd(&self) -> super::Result<&PathBuf> {
        self.cwd.get_or_try_init(|| load_cwd(self.pid))
    }
    
    /// 获取或加载 exe 数据
    pub fn exe(&self) -> super::Result<&PathBuf> {
        self.exe.get_or_try_init(|| load_exe(self.pid))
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
}

impl StatData {
    /// 从 /proc/[pid]/stat 加载数据
    fn load(pid: i32) -> super::Result<Self> {
        use super::Error;
        use std::fs;
        
        let path = format!("/proc/{}/stat", pid);
        let content = fs::read_to_string(&path)
            .map_err(|e| Error::Io(e))?;
        
        Self::parse(&content)
            .ok_or_else(|| Error::ParseError {
                field: "stat".to_string(),
                message: format!("Failed to parse {}", path),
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
    pub vm_rss: Option<u64>,
}

impl StatusData {
    /// 从 /proc/[pid]/status 加载数据
    fn load(pid: i32) -> super::Result<Self> {
        use super::Error;
        use std::fs;
        
        let path = format!("/proc/{}/status", pid);
        let content = fs::read_to_string(&path)
            .map_err(|e| Error::Io(e))?;
        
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
                "VmRSS" => {
                    data.vm_rss = parse_kb_value(value);
                }
                _ => {}
            }
        }
        
        data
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
    
    let path = format!("/proc/{}/cmdline", pid);
    let content = fs::read(&path)
        .map_err(|e| Error::Io(e))?;
    
    // cmdline 使用 null 字节分隔参数
    let args: Vec<String> = content
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect();
    
    Ok(args)
}

/// 加载 /proc/[pid]/comm
fn load_comm(pid: i32) -> super::Result<String> {
    use super::Error;
    use std::fs;
    
    let path = format!("/proc/{}/comm", pid);
    let content = fs::read_to_string(&path)
        .map_err(|e| Error::Io(e))?;
    
    Ok(content.trim().to_string())
}

/// 加载 /proc/[pid]/cwd
fn load_cwd(pid: i32) -> super::Result<PathBuf> {
    use super::Error;
    use std::fs;
    
    let path = format!("/proc/{}/cwd", pid);
    fs::read_link(&path)
        .map_err(|e| Error::Io(e))
}

/// 加载 /proc/[pid]/exe
fn load_exe(pid: i32) -> super::Result<PathBuf> {
    use super::Error;
    use std::fs;
    
    let path = format!("/proc/{}/exe", pid);
    fs::read_link(&path)
        .map_err(|e| Error::Io(e))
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
    fn test_process_data_lazy_loading() {
        let data = ProcessData::new(1);
        
        // 初始状态下，所有 OnceCell 都是空的
        assert!(data.stat.get().is_none());
        assert!(data.status.get().is_none());
        
        // 第一次访问会触发加载（如果进程存在）
        // 这里我们只测试结构，不测试实际加载
    }
}