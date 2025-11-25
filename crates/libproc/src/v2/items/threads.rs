//! 线程信息相关的 Item 实现
//!
//! 这些 Item 从 /proc/[pid]/task/ 目录中读取进程的线程信息。

use crate::v2::{Item, ItemId, Result};
use crate::v2::process_data::ProcessData;

/// 线程数量
///
/// 从 /proc/[pid]/task 目录统计线程数量。
/// 这比从 stat 文件读取更准确。
pub struct ThreadCount;

impl Item for ThreadCount {
    const ID: ItemId = ItemId::ThreadCount;
    type Value = usize;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.threads()?.thread_count)
    }
}

/// 线程ID列表
///
/// 获取进程的所有线程ID。
pub struct ThreadIds;

impl Item for ThreadIds {
    const ID: ItemId = ItemId::ThreadIds;
    type Value = Vec<i32>;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        Ok(data.threads()?.thread_ids.clone())
    }
}

/// 主线程ID
///
/// 获取进程的主线程ID（通常等于进程ID）。
pub struct MainThreadId;

impl Item for MainThreadId {
    const ID: ItemId = ItemId::MainThreadId;
    type Value = i32;
    
    fn extract(data: &ProcessData) -> Result<Self::Value> {
        // 主线程ID通常就是进程ID
        Ok(data.pid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_thread_item_ids() {
        assert_eq!(ThreadCount::ID, ItemId::ThreadCount);
        assert_eq!(ThreadIds::ID, ItemId::ThreadIds);
        assert_eq!(MainThreadId::ID, ItemId::MainThreadId);
    }
    
    #[test]
    fn test_thread_items_are_zst() {
        use std::mem::size_of;
        
        assert_eq!(size_of::<ThreadCount>(), 0);
        assert_eq!(size_of::<ThreadIds>(), 0);
        assert_eq!(size_of::<MainThreadId>(), 0);
    }
}