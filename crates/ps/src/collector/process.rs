//! 进程数据收集器

use super::{CollectionError, ProcessData};

/// 进程收集器
pub struct ProcessCollector;

impl ProcessCollector {
    pub fn new() -> Self {
        Self
    }
    
    /// 收集所有进程数据
    pub fn collect_all(&self) -> Result<Vec<ProcessData>, CollectionError> {
        // TODO: 使用 libproc 收集进程数据
        Ok(Vec::new())
    }
    
    /// 收集指定 PID 的进程数据
    pub fn collect_pids(&self, _pids: &[i32]) -> Result<Vec<ProcessData>, CollectionError> {
        // TODO: 使用 libproc 收集指定进程数据
        Ok(Vec::new())
    }
}

impl Default for ProcessCollector {
    fn default() -> Self {
        Self::new()
    }
}