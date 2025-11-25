//! I/O 统计相关的 Item 实现
//!
//! 这些 Item 从 /proc/[pid]/io 文件中读取进程的 I/O 统计信息。

use crate::v2::{Item, ItemId, Result};
use crate::v2::process_data::ProcessData;

/// 从磁盘读取的字节数
///
/// 从 /proc/[pid]/io 的 `read_bytes` 字段读取。
/// 这包括实际从存储设备读取的字节数。
pub struct ReadBytes;

impl Item for ReadBytes {
    const ID: ItemId = ItemId::ReadBytes;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.io()?.read_bytes)
    }
}

/// 写入磁盘的字节数
///
/// 从 /proc/[pid]/io 的 `write_bytes` 字段读取。
/// 这包括实际写入存储设备的字节数。
pub struct WriteBytes;

impl Item for WriteBytes {
    const ID: ItemId = ItemId::WriteBytes;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.io()?.write_bytes)
    }
}

/// 读取系统调用的字节数
///
/// 从 /proc/[pid]/io 的 `rchar` 字段读取。
/// 这包括所有读取操作传输的字节数（包括缓存）。
pub struct RChar;

impl Item for RChar {
    const ID: ItemId = ItemId::RChar;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.io()?.rchar)
    }
}

/// 写入系统调用的字节数
///
/// 从 /proc/[pid]/io 的 `wchar` 字段读取。
/// 这包括所有写入操作传输的字节数（包括缓存）。
pub struct WChar;

impl Item for WChar {
    const ID: ItemId = ItemId::WChar;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.io()?.wchar)
    }
}

/// 读取系统调用次数
///
/// 从 /proc/[pid]/io 的 `syscr` 字段读取。
pub struct SyscR;

impl Item for SyscR {
    const ID: ItemId = ItemId::SyscR;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.io()?.syscr)
    }
}

/// 写入系统调用次数
///
/// 从 /proc/[pid]/io 的 `syscw` 字段读取。
pub struct SyscW;

impl Item for SyscW {
    const ID: ItemId = ItemId::SyscW;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.io()?.syscw)
    }
}

/// 取消写入的字节数
///
/// 从 /proc/[pid]/io 的 `cancelled_write_bytes` 字段读取。
/// 这是由于截断页缓存而未实际写入磁盘的字节数。
pub struct CancelledWriteBytes;

impl Item for CancelledWriteBytes {
    const ID: ItemId = ItemId::CancelledWriteBytes;
    type Value = u64;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.io()?.cancelled_write_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_io_item_ids() {
        assert_eq!(ReadBytes::ID, ItemId::ReadBytes);
        assert_eq!(WriteBytes::ID, ItemId::WriteBytes);
        assert_eq!(RChar::ID, ItemId::RChar);
        assert_eq!(WChar::ID, ItemId::WChar);
        assert_eq!(SyscR::ID, ItemId::SyscR);
        assert_eq!(SyscW::ID, ItemId::SyscW);
        assert_eq!(CancelledWriteBytes::ID, ItemId::CancelledWriteBytes);
    }
    
    #[test]
    fn test_io_items_are_zst() {
        use std::mem::size_of;
        
        assert_eq!(size_of::<ReadBytes>(), 0);
        assert_eq!(size_of::<WriteBytes>(), 0);
        assert_eq!(size_of::<RChar>(), 0);
        assert_eq!(size_of::<WChar>(), 0);
        assert_eq!(size_of::<SyscR>(), 0);
        assert_eq!(size_of::<SyscW>(), 0);
        assert_eq!(size_of::<CancelledWriteBytes>(), 0);
    }
}