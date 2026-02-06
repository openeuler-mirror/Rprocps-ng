//! 内存相关的 Items

use crate::item::{Item, ItemId};
use crate::process_data::ProcessData;
use crate::Result;

/// 虚拟内存大小（字节）
pub struct VsizeBytes;

impl Item for VsizeBytes {
    const ID: ItemId = ItemId::VsizeBytes;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let stat = data.stat()?;
        Ok(stat.vsize)
    }
}

/// 常驻内存大小（字节）
pub struct RssBytes;

impl Item for RssBytes {
    const ID: ItemId = ItemId::RssBytes;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let stat = data.stat()?;
        // RSS 在 stat 中以页为单位，需要转换为字节
        // 通常页大小是 4096 字节
        let page_size = page_size();
        Ok((stat.rss as u64) * page_size)
    }
}

/// 锁定内存大小（KB）
///
/// 从 /proc/[pid]/status 的 VmLck 字段读取
pub struct VmLck;

impl Item for VmLck {
    const ID: ItemId = ItemId::VmLck;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let status = data.status()?;
        Ok(status.vm_lck.unwrap_or(0))
    }
}

/// 文本驻留集大小（页）
///
/// 从 /proc/[pid]/statm 的 text 字段读取
pub struct Trs;

impl Item for Trs {
    const ID: ItemId = ItemId::Trs;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let statm = data.statm()?;
        Ok(statm.text)
    }
}

/// 数据驻留集大小（页）
///
/// 从 /proc/[pid]/statm 的 data 字段读取
pub struct Drs;

impl Item for Drs {
    const ID: ItemId = ItemId::Drs;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let statm = data.statm()?;
        Ok(statm.data)
    }
}

/// 主要页面错误数
///
/// 从 /proc/[pid]/stat 的 majflt 字段读取
pub struct Majflt;

impl Item for Majflt {
    const ID: ItemId = ItemId::Majflt;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let stat = data.stat()?;
        Ok(stat.majflt)
    }
}

/// 共享内存大小（字节）
pub struct ShrBytes;

impl Item for ShrBytes {
    const ID: ItemId = ItemId::ShrBytes;
    type Value = u64;

    fn extract(data: &ProcessData) -> Result<u64> {
        let statm = data.statm()?;
        // shared 在 statm 中以页为单位，需要转换为字节
        let page_size = page_size();
        Ok(statm.shared * page_size)
    }
}

/// 获取系统页大小
fn page_size() -> u64 {
    // 在 Linux 上，页大小通常是 4096 字节
    // 可以通过 sysconf(_SC_PAGESIZE) 获取，但这里简化处理
    4096
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProcInfo;

    #[test]
    fn test_vsize_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let vsize = process.get::<VsizeBytes>().unwrap();
        // init/systemd 应该有一些虚拟内存
        assert!(vsize > 0);
    }

    #[test]
    fn test_rss_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let rss = process.get::<RssBytes>().unwrap();
        // init/systemd 应该有一些常驻内存
        assert!(rss > 0);
    }

    #[test]
    fn test_rss_less_than_vsize() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let vsize = process.get::<VsizeBytes>().unwrap();
        let rss = process.get::<RssBytes>().unwrap();

        // RSS 通常小于或等于 VSIZE
        assert!(rss <= vsize);
    }

    #[test]
    fn test_page_size() {
        let size = page_size();
        // 页大小应该是 4096
        assert_eq!(size, 4096);
    }

    #[test]
    fn test_shr_item() {
        let info = ProcInfo::new();
        let process = info.process(1).unwrap();

        let shr = process.get::<ShrBytes>();
        // init/systemd 应该能够获取共享内存信息
        assert!(shr.is_ok());
    }
}
