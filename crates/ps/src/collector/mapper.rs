//! 数据映射器：将原始数据映射到领域模型
//!
//! 负责将从 libproc 采集的原始数据转换为 Domain 层的 Process 模型。

use super::{CollectionError, ProcessData};
use crate::domain::{Process, ProcessState};

/// 数据映射器
pub struct DataMapper {
    /// 系统启动时间（用于计算进程启动时间）
    _boot_time: u64,
}

impl DataMapper {
    pub fn new() -> Self {
        Self {
            _boot_time: Self::get_boot_time(),
        }
    }
    
    /// 获取系统启动时间
    fn get_boot_time() -> u64 {
        // TODO: 从 /proc/stat 读取 btime
        // 暂时返回 0
        0
    }
    
    /// 将原始进程数据映射到领域模型
    pub fn map_to_process(&self, data: ProcessData) -> Result<Process, CollectionError> {
        Ok(Process {
            // 基本信息
            pid: data.pid,
            ppid: data.ppid,
            pgid: data.pgid,
            sid: data.sid,
            
            // 用户和组
            uid: data.uid,
            euid: data.euid,
            gid: data.gid,
            egid: data.egid,
            user: Self::get_username(data.uid),
            group: Self::get_groupname(data.gid),
            
            // 状态
            state: ProcessState::from_char(data.state),
            nice: data.nice,
            priority: data.priority,
            
            // 时间
            start_time: data.start_time,
            cpu_time: data.cpu_time,
            cpu_percent: Self::calculate_cpu_percent(data.utime, data.stime),
            
            // 内存
            vsize: data.vsize,
            rss: data.rss,
            mem_percent: Self::calculate_mem_percent(data.rss),
            
            // TTY
            tty_nr: data.tty_nr,
            tty_name: Self::get_tty_name(data.tty_nr),
            
            // 命令
            comm: data.comm,
            cmdline: data.cmdline,
            exe: data.exe,
            
            // 线程
            num_threads: data.num_threads,
            is_thread: false, // TODO: 检测是否是线程
            lwp: None,
            
            // 其他
            wchan: None, // TODO: 读取 wchan
            flags: data.flags,
        })
    }
    
    /// 批量映射
    pub fn map_all(&self, data_list: Vec<ProcessData>) -> Result<Vec<Process>, CollectionError> {
        data_list.into_iter()
            .map(|data| self.map_to_process(data))
            .collect()
    }
    
    /// 获取用户名
    fn get_username(uid: u32) -> String {
        // TODO: 从 /etc/passwd 或使用 libc 获取用户名
        // 暂时返回 UID 字符串
        uid.to_string()
    }
    
    /// 获取组名
    fn get_groupname(gid: u32) -> String {
        // TODO: 从 /etc/group 或使用 libc 获取组名
        // 暂时返回 GID 字符串
        gid.to_string()
    }
    
    /// 计算 CPU 使用百分比
    fn calculate_cpu_percent(utime: u64, stime: u64) -> f64 {
        // TODO: 实现实际的 CPU 百分比计算
        // 需要考虑时间间隔和 CPU 核心数
        let total_time = utime + stime;
        (total_time as f64) / 100.0 // 简化计算
    }
    
    /// 计算内存使用百分比
    fn calculate_mem_percent(rss: u64) -> f64 {
        // TODO: 实现实际的内存百分比计算
        // 需要获取系统总内存
        let total_mem = 16 * 1024 * 1024 * 1024u64; // 假设 16GB
        (rss as f64 / total_mem as f64) * 100.0
    }
    
    /// 获取 TTY 名称
    fn get_tty_name(tty_nr: i32) -> Option<String> {
        if tty_nr == 0 {
            return None;
        }
        
        // TTY 设备号解析
        // 主设备号 = (tty_nr >> 8) & 0xff
        // 次设备号 = tty_nr & 0xff
        let major = (tty_nr >> 8) & 0xff;
        let minor = tty_nr & 0xff;
        
        match major {
            4 => {
                // tty 设备
                if minor < 64 {
                    Some(format!("tty{}", minor))
                } else {
                    Some(format!("ttyS{}", minor - 64))
                }
            }
            136 => {
                // pts 设备
                Some(format!("pts/{}", minor))
            }
            _ => Some(format!("tty{}", tty_nr)),
        }
    }
}

impl Default for DataMapper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn create_test_data() -> ProcessData {
        ProcessData {
            pid: 1234,
            ppid: 1,
            pgid: 1234,
            sid: 1234,
            uid: 1000,
            euid: 1000,
            gid: 1000,
            egid: 1000,
            state: 'R',
            nice: 0,
            priority: 20,
            start_time: 1000,
            utime: 100,
            stime: 50,
            cpu_time: 150,
            vsize: 102400 * 1024,
            rss: 10240 * 1024,
            tty_nr: (136 << 8) | 0, // pts/0
            comm: "test_process".to_string(),
            cmdline: vec!["test_process".to_string(), "--arg".to_string()],
            exe: Some("/usr/bin/test_process".to_string()),
            num_threads: 1,
            flags: 0,
        }
    }
    
    #[test]
    fn test_map_to_process() {
        let mapper = DataMapper::new();
        let data = create_test_data();
        
        let process = mapper.map_to_process(data).unwrap();
        
        assert_eq!(process.pid, 1234);
        assert_eq!(process.ppid, 1);
        assert_eq!(process.comm, "test_process");
        assert_eq!(process.state, ProcessState::Running);
        assert_eq!(process.num_threads, 1);
    }
    
    #[test]
    fn test_map_all() {
        let mapper = DataMapper::new();
        let data_list = vec![
            create_test_data(),
            ProcessData {
                pid: 5678,
                comm: "another_process".to_string(),
                ..create_test_data()
            },
        ];
        
        let processes = mapper.map_all(data_list).unwrap();
        
        assert_eq!(processes.len(), 2);
        assert_eq!(processes[0].pid, 1234);
        assert_eq!(processes[1].pid, 5678);
    }
    
    #[test]
    fn test_get_tty_name() {
        assert_eq!(DataMapper::get_tty_name(0), None);
        assert_eq!(DataMapper::get_tty_name((136 << 8) | 0), Some("pts/0".to_string()));
        assert_eq!(DataMapper::get_tty_name((136 << 8) | 5), Some("pts/5".to_string()));
        assert_eq!(DataMapper::get_tty_name((4 << 8) | 1), Some("tty1".to_string()));
    }
    
    #[test]
    fn test_process_state_mapping() {
        let mapper = DataMapper::new();
        
        let mut data = create_test_data();
        data.state = 'S';
        let process = mapper.map_to_process(data).unwrap();
        assert_eq!(process.state, ProcessState::Sleeping);
        
        let mut data = create_test_data();
        data.state = 'Z';
        let process = mapper.map_to_process(data).unwrap();
        assert_eq!(process.state, ProcessState::Zombie);
    }
}