//! 数据映射器：将原始数据映射到领域模型

use super::{CollectionError, ProcessData};
use crate::domain::Process;

/// 数据映射器
pub struct DataMapper;

impl DataMapper {
    pub fn new() -> Self {
        Self
    }
    
    /// 将原始进程数据映射到领域模型
    pub fn map_to_process(&self, data: ProcessData) -> Result<Process, CollectionError> {
        Ok(Process {
            pid: data.pid,
            ppid: data.ppid.unwrap_or(0),
            comm: data.comm.unwrap_or_default(),
            cmdline: data.cmdline.unwrap_or_default(),
            tty_nr: data.tty_nr.unwrap_or(0),
            uid: data.uid.unwrap_or(0),
            euid: data.euid.unwrap_or(0),
            gid: data.gid.unwrap_or(0),
            egid: data.egid.unwrap_or(0),
            ..Default::default()
        })
    }
    
    /// 批量映射
    pub fn map_all(&self, data_list: Vec<ProcessData>) -> Result<Vec<Process>, CollectionError> {
        data_list.into_iter()
            .map(|data| self.map_to_process(data))
            .collect()
    }
}

impl Default for DataMapper {
    fn default() -> Self {
        Self::new()
    }
}