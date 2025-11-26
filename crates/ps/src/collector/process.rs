//! 进程数据采集器
//!
//! 负责从系统中采集进程信息，使用 libproc 库。

use super::{CollectionError, ProcessData};
use libproc::{items::*, ProcInfo};
use std::collections::HashMap;

/// 进程采集器
pub struct ProcessCollector {
    /// libproc 信息源
    proc_info: ProcInfo,
    /// 缓存的进程信息（用于计算 CPU 使用率等）
    cache: HashMap<i32, CachedProcessInfo>,
    /// 上次采集时间
    last_collect_time: std::time::Instant,
}

/// 缓存的进程信息
#[derive(Debug, Clone)]
struct CachedProcessInfo {
    _utime: u64,
    _stime: u64,
    _timestamp: std::time::Instant,
}

impl ProcessCollector {
    /// 创建新的采集器
    pub fn new() -> Self {
        Self {
            proc_info: ProcInfo::new(),
            cache: HashMap::new(),
            last_collect_time: std::time::Instant::now(),
        }
    }

    /// 采集所有进程信息
    pub fn collect_all(&mut self) -> Result<Vec<ProcessData>, CollectionError> {
        let processes = self
            .proc_info
            .processes()
            .map_err(CollectionError::LibprocError)?;

        let mut results = Vec::new();

        for process in processes {
            match self.collect_from_process(&process) {
                Ok(data) => results.push(data),
                Err(e) => {
                    // 进程可能在采集过程中退出，忽略这些错误
                    if !matches!(e, CollectionError::ProcessNotFound(_)) {
                        eprintln!(
                            "Warning: Failed to collect process {}: {:?}",
                            process.pid(),
                            e
                        );
                    }
                }
            }
        }

        self.last_collect_time = std::time::Instant::now();
        Ok(results)
    }

    /// 采集单个进程信息
    pub fn collect_one(&mut self, pid: i32) -> Result<ProcessData, CollectionError> {
        let process = self
            .proc_info
            .process(pid)
            .map_err(CollectionError::LibprocError)?;

        self.collect_from_process(&process)
    }

    /// 从 libproc Process 对象采集数据
    fn collect_from_process(
        &mut self,
        process: &libproc::Process,
    ) -> Result<ProcessData, CollectionError> {
        let pid = process.pid();

        // 获取基本信息 - 使用 try_get 避免错误
        let ppid = process.try_get::<Ppid>().unwrap_or(0);
        let pgid = process.try_get::<Tpgid>().unwrap_or(0); // 使用 Tpgid 代替 Pgrp
        let sid = process.try_get::<Session>().unwrap_or(0);

        // 获取用户和组信息
        let uid = process.try_get::<Ruid>().unwrap_or(0);
        let euid = process.try_get::<Euid>().unwrap_or(0);
        let gid = process.try_get::<Rgid>().unwrap_or(0);
        let egid = process.try_get::<Egid>().unwrap_or(0);

        // 获取状态信息
        let state = process.try_get::<State>().unwrap_or('?');
        let nice = process.try_get::<Nice>().unwrap_or(0) as i32;
        let priority = process.try_get::<Priority>().unwrap_or(0) as i32;

        // 获取时间信息
        let start_time = process.try_get::<Starttime>().unwrap_or(0);
        let utime = process.try_get::<Utime>().unwrap_or(0);
        let stime = process.try_get::<Stime>().unwrap_or(0);
        let cpu_time = utime + stime;

        // 获取内存信息
        let vsize = process.try_get::<VsizeBytes>().unwrap_or(0);
        let rss = process.try_get::<RssBytes>().unwrap_or(0);

        // 获取 TTY 信息
        let tty_nr = process.try_get::<TtyNr>().unwrap_or(0);

        // 获取命令信息
        let comm = process
            .try_get::<Comm>()
            .unwrap_or_else(|| format!("[{pid}]"));
        let cmdline = process
            .try_get::<Cmdline>()
            .unwrap_or_else(|| vec![comm.clone()]);
        let exe = process.try_get::<Exe>();

        // 获取线程信息
        let num_threads = process.try_get::<ThreadCount>().unwrap_or(1) as i32;

        // 获取标志
        let flags = process.try_get::<Flags>().unwrap_or(0);

        // 更新缓存
        self.cache.insert(
            pid,
            CachedProcessInfo {
                _utime: utime,
                _stime: stime,
                _timestamp: std::time::Instant::now(),
            },
        );

        Ok(ProcessData {
            pid,
            ppid,
            pgid,
            sid,
            uid,
            euid,
            gid,
            egid,
            state,
            nice,
            priority,
            start_time,
            utime,
            stime,
            cpu_time,
            vsize,
            rss,
            tty_nr,
            comm,
            cmdline,
            exe,
            num_threads,
            flags,
        })
    }

    /// 采集指定 PID 列表的进程
    pub fn collect_pids(&mut self, pids: &[i32]) -> Result<Vec<ProcessData>, CollectionError> {
        let mut results = Vec::with_capacity(pids.len());

        for &pid in pids {
            match self.collect_one(pid) {
                Ok(data) => results.push(data),
                Err(e) => {
                    if !matches!(e, CollectionError::ProcessNotFound(_)) {
                        eprintln!("Warning: Failed to collect process {pid}: {e:?}");
                    }
                }
            }
        }

        Ok(results)
    }

    /// 清理缓存（移除已退出的进程）
    pub fn cleanup_cache(&mut self, current_pids: &[i32]) {
        self.cache.retain(|pid, _| current_pids.contains(pid));
    }
}

impl Default for ProcessCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collector_creation() {
        let collector = ProcessCollector::new();
        assert_eq!(collector.cache.len(), 0);
    }

    #[test]
    fn test_collect_current_process() {
        let mut collector = ProcessCollector::new();
        let pid = std::process::id() as i32;

        let result = collector.collect_one(pid);
        assert!(result.is_ok());

        let data = result.unwrap();
        assert_eq!(data.pid, pid);
        assert!(!data.comm.is_empty());
    }

    #[test]
    fn test_collect_init_process() {
        let mut collector = ProcessCollector::new();

        // PID 1 应该总是存在
        let result = collector.collect_one(1);
        assert!(result.is_ok());

        let data = result.unwrap();
        assert_eq!(data.pid, 1);
        assert_eq!(data.ppid, 0);
    }

    #[test]
    fn test_collect_nonexistent_process() {
        let mut collector = ProcessCollector::new();

        // 使用一个不太可能存在的 PID
        let result = collector.collect_one(999999);
        assert!(result.is_err());
    }

    #[test]
    fn test_collect_all() {
        let mut collector = ProcessCollector::new();

        let result = collector.collect_all();
        assert!(result.is_ok());

        let processes = result.unwrap();
        // 系统中至少应该有几个进程
        assert!(processes.len() > 5);

        // 应该包含 init 进程
        assert!(processes.iter().any(|p| p.pid == 1));

        // 应该包含当前进程
        let current_pid = std::process::id() as i32;
        assert!(processes.iter().any(|p| p.pid == current_pid));
    }

    #[test]
    fn test_collect_pids() {
        let mut collector = ProcessCollector::new();
        let current_pid = std::process::id() as i32;

        let pids = vec![1, current_pid];
        let result = collector.collect_pids(&pids);
        assert!(result.is_ok());

        let processes = result.unwrap();
        assert_eq!(processes.len(), 2);
    }

    #[test]
    fn test_cache_update() {
        let mut collector = ProcessCollector::new();
        let pid = std::process::id() as i32;

        // 第一次采集
        collector.collect_one(pid).unwrap();
        assert_eq!(collector.cache.len(), 1);

        // 第二次采集应该更新缓存
        collector.collect_one(pid).unwrap();
        assert_eq!(collector.cache.len(), 1);
    }

    #[test]
    fn test_cleanup_cache() {
        let mut collector = ProcessCollector::new();

        // 添加一些缓存
        collector.cache.insert(
            1,
            CachedProcessInfo {
                _utime: 100,
                _stime: 50,
                _timestamp: std::time::Instant::now(),
            },
        );
        collector.cache.insert(
            999999,
            CachedProcessInfo {
                _utime: 100,
                _stime: 50,
                _timestamp: std::time::Instant::now(),
            },
        );

        // 清理缓存，只保留 PID 1
        collector.cleanup_cache(&[1]);
        assert_eq!(collector.cache.len(), 1);
        assert!(collector.cache.contains_key(&1));
    }

    #[test]
    fn test_process_data_fields() {
        let mut collector = ProcessCollector::new();
        let pid = std::process::id() as i32;

        let data = collector.collect_one(pid).unwrap();

        // 验证基本字段
        assert_eq!(data.pid, pid);
        assert!(data.ppid > 0);
        assert!(!data.comm.is_empty());
        assert!(data.num_threads > 0);

        // 验证状态字段
        assert!(matches!(
            data.state,
            'R' | 'S' | 'D' | 'Z' | 'T' | 'I' | '?'
        ));

        // 验证内存字段
        assert!(data.vsize > 0);
        assert!(data.rss > 0);
    }
}
