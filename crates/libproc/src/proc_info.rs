//! ProcInfo - 进程信息源和缓存管理

use super::process::Process;
use super::process_data::ProcessData;
use super::Result;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// 进程信息源
///
/// 负责管理进程数据的生命周期和缓存。
/// 使用内部可变性和引用计数，允许多个 Process 句柄共享同一个数据源。
///
/// # 示例
///
/// ```rust,ignore
/// use libproc::v2::ProcInfo;
///
/// // 创建信息源
/// let info = ProcInfo::new();
///
/// // 获取进程句柄
/// let process = info.process(1234)?;
///
/// // 使用进程句柄访问数据
/// let pid = process.get::<Pid>()?;
/// ```
#[derive(Clone)]
pub struct ProcInfo {
    /// 进程数据缓存
    /// 使用 Arc<RwLock<>> 实现线程安全的共享可变性
    cache: Arc<RwLock<HashMap<i32, Arc<ProcessData>>>>,
}

impl ProcInfo {
    /// 创建一个新的 ProcInfo
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// 获取指定 PID 的进程句柄
    ///
    /// 如果进程不存在或无法访问，返回错误。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let info = ProcInfo::new();
    /// let process = info.process(1)?;
    /// ```
    pub fn process(&self, pid: i32) -> Result<Process> {
        // 先尝试从缓存中获取
        {
            let cache = self.cache.read().unwrap();
            if let Some(data) = cache.get(&pid) {
                return Ok(Process::new(Arc::clone(data)));
            }
        }
        
        // 缓存中没有，创建新的 ProcessData
        let data = Arc::new(ProcessData::new(pid));
        
        // 验证进程是否存在（尝试读取 stat）
        let _ = data.stat()?;
        
        // 添加到缓存
        {
            let mut cache = self.cache.write().unwrap();
            cache.insert(pid, Arc::clone(&data));
        }
        
        Ok(Process::new(data))
    }
    
    /// 获取所有进程的迭代器
    ///
    /// 扫描 /proc 目录，返回所有可访问的进程。
    ///
    /// # 示例
    ///
    /// ```rust,ignore
    /// let info = ProcInfo::new();
    /// for process in info.processes()? {
    ///     let pid = process.get::<Pid>()?;
    ///     println!("PID: {}", pid);
    /// }
    /// ```
    pub fn processes(&self) -> Result<ProcessIterator> {
        ProcessIterator::new(self.clone())
    }
    
    /// 清除缓存
    ///
    /// 清除所有缓存的进程数据。
    /// 下次访问时会重新读取。
    pub fn clear_cache(&self) {
        let mut cache = self.cache.write().unwrap();
        cache.clear();
    }
    
    /// 移除指定进程的缓存
    pub fn remove_from_cache(&self, pid: i32) {
        let mut cache = self.cache.write().unwrap();
        cache.remove(&pid);
    }
    
    /// 获取缓存中的进程数量
    pub fn cached_count(&self) -> usize {
        let cache = self.cache.read().unwrap();
        cache.len()
    }
}

impl Default for ProcInfo {
    fn default() -> Self {
        Self::new()
    }
}

/// 进程迭代器
///
/// 遍历系统中的所有进程。
pub struct ProcessIterator {
    info: ProcInfo,
    pids: Vec<i32>,
    index: usize,
}

impl ProcessIterator {
    /// 创建新的进程迭代器
    fn new(info: ProcInfo) -> Result<Self> {
        let pids = scan_pids()?;
        Ok(Self {
            info,
            pids,
            index: 0,
        })
    }
}

impl Iterator for ProcessIterator {
    type Item = Process;
    
    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.pids.len() {
            let pid = self.pids[self.index];
            self.index += 1;
            
            // 尝试获取进程，如果失败（进程已退出等）则跳过
            if let Ok(process) = self.info.process(pid) {
                return Some(process);
            }
        }
        
        None
    }
}

/// 扫描 /proc 目录获取所有 PID
fn scan_pids() -> Result<Vec<i32>> {
    use super::Error;
    use std::fs;
    
    let proc_dir = "/proc";
    let entries = fs::read_dir(proc_dir)
        .map_err(|e| Error::Io(e))?;
    
    let mut pids = Vec::new();
    
    for entry in entries {
        if let Ok(entry) = entry {
            if let Ok(file_name) = entry.file_name().into_string() {
                if let Ok(pid) = file_name.parse::<i32>() {
                    pids.push(pid);
                }
            }
        }
    }
    
    pids.sort_unstable();
    Ok(pids)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_proc_info_creation() {
        let info = ProcInfo::new();
        assert_eq!(info.cached_count(), 0);
    }
    
    #[test]
    fn test_proc_info_default() {
        let info = ProcInfo::default();
        assert_eq!(info.cached_count(), 0);
    }
    
    #[test]
    fn test_get_init_process() {
        let info = ProcInfo::new();
        
        // PID 1 (init/systemd) 应该总是存在
        let result = info.process(1);
        assert!(result.is_ok());
        
        // 应该被缓存
        assert_eq!(info.cached_count(), 1);
    }
    
    #[test]
    fn test_cache_management() {
        let info = ProcInfo::new();
        
        // 获取进程
        let _ = info.process(1);
        assert_eq!(info.cached_count(), 1);
        
        // 清除缓存
        info.clear_cache();
        assert_eq!(info.cached_count(), 0);
        
        // 再次获取
        let _ = info.process(1);
        assert_eq!(info.cached_count(), 1);
        
        // 移除特定进程
        info.remove_from_cache(1);
        assert_eq!(info.cached_count(), 0);
    }
    
    #[test]
    fn test_nonexistent_process() {
        let info = ProcInfo::new();
        
        // 使用一个不太可能存在的 PID
        let result = info.process(999999);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_scan_pids() {
        let pids = scan_pids().unwrap();
        
        // 应该至少有一些进程
        assert!(!pids.is_empty());
        
        // PID 1 应该存在
        assert!(pids.contains(&1));
        
        // 应该是排序的
        let mut sorted_pids = pids.clone();
        sorted_pids.sort_unstable();
        assert_eq!(pids, sorted_pids);
    }
    
    #[test]
    fn test_process_iterator() {
        let info = ProcInfo::new();
        let processes: Vec<Process> = info.processes().unwrap().collect();
        
        // 应该至少有一些进程
        assert!(!processes.is_empty());
    }
    
    #[test]
    fn test_clone_proc_info() {
        let info1 = ProcInfo::new();
        let _ = info1.process(1);
        
        // 克隆应该共享缓存
        let info2 = info1.clone();
        assert_eq!(info2.cached_count(), 1);
        
        // 通过 info2 清除缓存应该影响 info1
        info2.clear_cache();
        assert_eq!(info1.cached_count(), 0);
    }
}