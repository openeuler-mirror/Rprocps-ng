//! 进程工作目录查询模块
//!
//! 提供查询进程当前工作目录（CWD）的核心功能

use crate::types::{CwdMetadata, CwdResult};
use libproc::items::{Comm, Cwd, State};
use libproc::Process;
use std::path::Path;

/// CWD 查询器
pub struct CwdQuery;

impl CwdQuery {
    /// 查询单个进程的 CWD
    ///
    /// # 参数
    ///
    /// * `process` - 进程句柄
    ///
    /// # 返回
    ///
    /// 返回查询结果，包含成功、失败等各种情况
    pub fn query_single(process: &Process) -> CwdResult {
        let pid = process.pid();
        
        // 尝试获取 CWD
        match process.try_get::<Cwd>() {
            Some(cwd) => {
                // 获取元数据
                let metadata = Self::get_metadata(process);
                
                CwdResult::Success {
                    pid,
                    cwd,
                    metadata,
                }
            }
            None => {
                // 判断失败原因
                Self::classify_error(process)
            }
        }
    }
    
    /// 带重试的查询
    ///
    /// 在某些情况下，进程可能正在切换目录，导致临时读取失败。
    /// 此方法会进行重试以提高成功率。
    ///
    /// # 参数
    ///
    /// * `process` - 进程句柄
    /// * `max_retries` - 最大重试次数
    ///
    /// # 返回
    ///
    /// 返回查询结果
    #[allow(dead_code)]
    pub fn query_with_retry(process: &Process, max_retries: usize) -> CwdResult {
        for attempt in 0..=max_retries {
            let result = Self::query_single(process);
            
            // 如果成功或已达到最大重试次数，返回结果
            if result.is_success() || attempt == max_retries {
                return result;
            }
            
            // 短暂延迟后重试
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        
        // 不应该到这里，但以防万一
        Self::query_single(process)
    }
    
    /// 获取进程元数据
    ///
    /// 收集进程的额外信息，如命令名、状态等
    fn get_metadata(process: &Process) -> CwdMetadata {
        let comm = process.try_get::<Comm>();
        let state = process.try_get::<State>();
        let is_zombie = state.map(|s| s == 'Z').unwrap_or(false);
        
        CwdMetadata {
            comm,
            state,
            is_zombie,
        }
    }
    
    /// 分类错误
    ///
    /// 根据不同的错误情况，返回相应的错误类型
    fn classify_error(process: &Process) -> CwdResult {
        let pid = process.pid();
        
        // 检查进程是否存在
        let proc_path = format!("/proc/{}", pid);
        if !Path::new(&proc_path).exists() {
            return CwdResult::NotFound { pid };
        }
        
        // 检查是否是权限问题
        let cwd_path = format!("/proc/{}/cwd", pid);
        match std::fs::read_link(&cwd_path) {
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                CwdResult::PermissionDenied { pid }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                CwdResult::NotFound { pid }
            }
            Err(e) => {
                CwdResult::InvalidSymlink {
                    pid,
                    error: e.to_string(),
                }
            }
            Ok(_) => {
                // 不应该到这里，因为 try_get 已经失败了
                // 但以防万一，返回一个通用错误
                CwdResult::InvalidSymlink {
                    pid,
                    error: "Unknown error reading cwd".to_string(),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libproc::ProcInfo;

    #[test]
    fn test_query_init_process() {
        let info = ProcInfo::new();
        
        // 查询 PID 1 (init/systemd)
        if let Ok(process) = info.process(1) {
            let result = CwdQuery::query_single(&process);
            
            // PID 1 应该能成功查询（如果有权限）
            match result {
                CwdResult::Success { pid, cwd, .. } => {
                    assert_eq!(pid, 1);
                    assert!(!cwd.is_empty());
                    // 通常是 /
                    println!("PID 1 cwd: {}", cwd);
                }
                CwdResult::PermissionDenied { pid } => {
                    assert_eq!(pid, 1);
                    println!("Permission denied for PID 1 (expected in some environments)");
                }
                _ => {
                    // 其他情况也可能发生
                    println!("Unexpected result for PID 1: {:?}", result);
                }
            }
        }
    }

    #[test]
    fn test_query_self_process() {
        let info = ProcInfo::new();
        let self_pid = std::process::id() as i32;
        
        // 查询自己的进程
        if let Ok(process) = info.process(self_pid) {
            let result = CwdQuery::query_single(&process);
            
            // 应该能成功查询自己的 CWD
            match result {
                CwdResult::Success { pid, cwd, metadata } => {
                    assert_eq!(pid, self_pid);
                    assert!(!cwd.is_empty());
                    
                    // 应该有元数据
                    assert!(metadata.comm.is_some());
                    assert!(metadata.state.is_some());
                    assert!(!metadata.is_zombie);
                    
                    println!("Self process cwd: {}", cwd);
                    println!("Self process comm: {:?}", metadata.comm);
                }
                _ => {
                    panic!("Should be able to query self process");
                }
            }
        }
    }

    #[test]
    fn test_query_nonexistent_process() {
        let info = ProcInfo::new();
        
        // 使用一个不太可能存在的 PID
        let fake_pid = 999999;
        
        if let Ok(process) = info.process(fake_pid) {
            let result = CwdQuery::query_single(&process);
            
            // 应该返回 NotFound
            match result {
                CwdResult::NotFound { pid } => {
                    assert_eq!(pid, fake_pid);
                }
                _ => {
                    // 如果进程恰好存在，也没关系
                    println!("Process {} exists: {:?}", fake_pid, result);
                }
            }
        }
    }

    #[test]
    fn test_query_with_retry() {
        let info = ProcInfo::new();
        let self_pid = std::process::id() as i32;
        
        if let Ok(process) = info.process(self_pid) {
            let result = CwdQuery::query_with_retry(&process, 3);
            
            // 应该能成功
            assert!(result.is_success());
        }
    }

    #[test]
    fn test_metadata_extraction() {
        let info = ProcInfo::new();
        let self_pid = std::process::id() as i32;
        
        if let Ok(process) = info.process(self_pid) {
            let metadata = CwdQuery::get_metadata(&process);
            
            // 应该有命令名
            assert!(metadata.comm.is_some());
            
            // 应该有状态
            assert!(metadata.state.is_some());
            
            // 不应该是僵尸进程
            assert!(!metadata.is_zombie);
        }
    }
}