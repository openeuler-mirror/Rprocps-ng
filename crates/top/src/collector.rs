//! 系统和进程数据采集

use std::path::PathBuf;

use crate::config::Config;
use crate::error::TopError;
use crate::types::{ProcessInfo, SystemSummary};

/// 系统数据采集器
pub struct SystemCollector {
    proc_path: PathBuf,
}

impl SystemCollector {
    /// 创建新的采集器
    pub fn new() -> Self {
        Self {
            proc_path: PathBuf::from("/proc"),
        }
    }

    /// 使用自定义路径创建采集器（用于测试）
    #[allow(dead_code)]
    pub fn with_path(path: PathBuf) -> Self {
        Self { proc_path: path }
    }

    /// 采集系统摘要
    pub fn collect_summary(&mut self) -> Result<SystemSummary, TopError> {
        // TODO: 实现系统摘要采集
        let _ = &self.proc_path;
        Ok(SystemSummary::default())
    }

    /// 采集进程列表
    pub fn collect_processes(&mut self, _config: &Config) -> Result<Vec<ProcessInfo>, TopError> {
        // TODO: 实现进程列表采集
        Ok(Vec::new())
    }

    /// 清除缓存
    pub fn clear_cache(&mut self) {
        // TODO: 实现缓存清除
    }
}

impl Default for SystemCollector {
    fn default() -> Self {
        Self::new()
    }
}
