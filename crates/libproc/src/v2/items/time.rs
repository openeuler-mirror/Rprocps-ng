//! 时间相关的 Items

use crate::v2::item::{Item, ItemId};
use crate::v2::process_data::ProcessData;
use crate::v2::Result;

/// 用户态 CPU 时间（时钟滴答数）
pub struct Utime;

impl Item for Utime {
    const ID: ItemId = ItemId::Utime;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<u64> {
        let stat = data.stat()?;
        Ok(stat.utime)
    }
}

/// 内核态 CPU 时间（时钟滴答数）
pub struct Stime;

impl Item for Stime {
    const ID: ItemId = ItemId::Stime;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<u64> {
        let stat = data.stat()?;
        Ok(stat.stime)
    }
}

/// 子进程用户态 CPU 时间（时钟滴答数）
pub struct Cutime;

impl Item for Cutime {
    const ID: ItemId = ItemId::Cutime;
    type Value = i64;
    
    fn extract(data: &ProcessData) -> Result<i64> {
        let stat = data.stat()?;
        Ok(stat.cutime)
    }
}

/// 子进程内核态 CPU 时间（时钟滴答数）
pub struct Cstime;

impl Item for Cstime {
    const ID: ItemId = ItemId::Cstime;
    type Value = i64;
    
    fn extract(data: &ProcessData) -> Result<i64> {
        let stat = data.stat()?;
        Ok(stat.cstime)
    }
}

/// 进程启动时间（自系统启动以来的时钟滴答数）
pub struct Starttime;

impl Item for Starttime {
    const ID: ItemId = ItemId::Starttime;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<u64> {
        let stat = data.stat()?;
        Ok(stat.starttime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v2::ProcInfo;
    
    #[test]
    fn test_utime_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let utime = process.get::<Utime>().unwrap();
        // init/systemd 应该有一些用户态时间
        assert!(utime > 0);
    }
    
    #[test]
    fn test_stime_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let stime = process.get::<Stime>().unwrap();
        // init/systemd 应该有一些内核态时间
        assert!(stime > 0);
    }
    
    #[test]
    fn test_starttime_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let starttime = process.get::<Starttime>().unwrap();
        // init/systemd 的启动时间应该很早（接近 0）
        assert!(starttime >= 0);
    }
}