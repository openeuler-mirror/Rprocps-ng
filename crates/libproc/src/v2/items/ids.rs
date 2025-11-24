//! 用户和组 ID 相关的 Items

use crate::v2::item::{Item, ItemId};
use crate::v2::process_data::ProcessData;
use crate::v2::{Error, Result};

/// 有效用户 ID
pub struct Euid;

impl Item for Euid {
    const ID: ItemId = ItemId::Euid;
    type Value = u32;
    
    fn extract(data: &ProcessData) -> Result<u32> {
        let status = data.status()?;
        status.uid
            .map(|ids| ids[1]) // Effective UID
            .ok_or_else(|| Error::ParseError {
                field: "Euid".to_string(),
                message: "UID not found in status".to_string(),
            })
    }
}

/// 真实用户 ID
pub struct Ruid;

impl Item for Ruid {
    const ID: ItemId = ItemId::Ruid;
    type Value = u32;
    
    fn extract(data: &ProcessData) -> Result<u32> {
        let status = data.status()?;
        status.uid
            .map(|ids| ids[0]) // Real UID
            .ok_or_else(|| Error::ParseError {
                field: "Ruid".to_string(),
                message: "UID not found in status".to_string(),
            })
    }
}

/// 保存的用户 ID
pub struct Suid;

impl Item for Suid {
    const ID: ItemId = ItemId::Suid;
    type Value = u32;
    
    fn extract(data: &ProcessData) -> Result<u32> {
        let status = data.status()?;
        status.uid
            .map(|ids| ids[2]) // Saved UID
            .ok_or_else(|| Error::ParseError {
                field: "Suid".to_string(),
                message: "UID not found in status".to_string(),
            })
    }
}

/// 文件系统用户 ID
pub struct Fuid;

impl Item for Fuid {
    const ID: ItemId = ItemId::Fuid;
    type Value = u32;
    
    fn extract(data: &ProcessData) -> Result<u32> {
        let status = data.status()?;
        status.uid
            .map(|ids| ids[3]) // Filesystem UID
            .ok_or_else(|| Error::ParseError {
                field: "Fuid".to_string(),
                message: "UID not found in status".to_string(),
            })
    }
}

/// 有效组 ID
pub struct Egid;

impl Item for Egid {
    const ID: ItemId = ItemId::Egid;
    type Value = u32;
    
    fn extract(data: &ProcessData) -> Result<u32> {
        let status = data.status()?;
        status.gid
            .map(|ids| ids[1]) // Effective GID
            .ok_or_else(|| Error::ParseError {
                field: "Egid".to_string(),
                message: "GID not found in status".to_string(),
            })
    }
}

/// 真实组 ID
pub struct Rgid;

impl Item for Rgid {
    const ID: ItemId = ItemId::Rgid;
    type Value = u32;
    
    fn extract(data: &ProcessData) -> Result<u32> {
        let status = data.status()?;
        status.gid
            .map(|ids| ids[0]) // Real GID
            .ok_or_else(|| Error::ParseError {
                field: "Rgid".to_string(),
                message: "GID not found in status".to_string(),
            })
    }
}

/// 保存的组 ID
pub struct Sgid;

impl Item for Sgid {
    const ID: ItemId = ItemId::Sgid;
    type Value = u32;
    
    fn extract(data: &ProcessData) -> Result<u32> {
        let status = data.status()?;
        status.gid
            .map(|ids| ids[2]) // Saved GID
            .ok_or_else(|| Error::ParseError {
                field: "Sgid".to_string(),
                message: "GID not found in status".to_string(),
            })
    }
}

/// 文件系统组 ID
pub struct Fgid;

impl Item for Fgid {
    const ID: ItemId = ItemId::Fgid;
    type Value = u32;
    
    fn extract(data: &ProcessData) -> Result<u32> {
        let status = data.status()?;
        status.gid
            .map(|ids| ids[3]) // Filesystem GID
            .ok_or_else(|| Error::ParseError {
                field: "Fgid".to_string(),
                message: "GID not found in status".to_string(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v2::ProcInfo;
    
    #[test]
    fn test_euid_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let euid = process.get::<Euid>().unwrap();
        // init/systemd 通常以 root (UID 0) 运行
        assert_eq!(euid, 0);
    }
    
    #[test]
    fn test_ruid_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let ruid = process.get::<Ruid>().unwrap();
        assert_eq!(ruid, 0);
    }
    
    #[test]
    fn test_egid_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let egid = process.get::<Egid>().unwrap();
        // init/systemd 通常以 root (GID 0) 运行
        assert_eq!(egid, 0);
    }
    
    #[test]
    fn test_rgid_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let rgid = process.get::<Rgid>().unwrap();
        assert_eq!(rgid, 0);
    }
    
    #[test]
    fn test_all_uids_equal_for_init() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();
        
        let ruid = process.get::<Ruid>().unwrap();
        let euid = process.get::<Euid>().unwrap();
        let suid = process.get::<Suid>().unwrap();
        let fuid = process.get::<Fuid>().unwrap();
        
        // init/systemd 的所有 UID 应该相同
        assert_eq!(ruid, euid);
        assert_eq!(euid, suid);
        assert_eq!(suid, fuid);
    }
}