//! 系统级信息访问
//!
//! 提供系统级信息（如内存、CPU等）的访问接口，类似于 ProcInfo 但用于系统级数据。

use crate::procfs::meminfo::MemInfo;
use crate::v2::{Error, Result};
use std::sync::{Arc, Mutex};

/// 系统信息源
///
/// 提供系统级信息的访问接口，支持缓存以提高性能。
///
/// # 示例
///
/// ```rust
/// use libproc::v2::SysInfo;
///
/// let sysinfo = SysInfo::new();
/// let meminfo = sysinfo.meminfo()?;
/// println!("Total Memory: {} KiB", meminfo.mem_total);
/// # Ok::<(), libproc::v2::Error>(())
/// ```
#[derive(Clone)]
pub struct SysInfo {
    meminfo_cache: Arc<Mutex<Option<MemInfoData>>>,
}

impl SysInfo {
    /// 创建新的系统信息源
    pub fn new() -> Self {
        Self {
            meminfo_cache: Arc::new(Mutex::new(None)),
        }
    }

    /// 获取内存信息
    ///
    /// 首次调用时会读取 `/proc/meminfo` 并缓存结果。
    /// 后续调用将直接返回缓存的数据。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use libproc::v2::SysInfo;
    ///
    /// let sysinfo = SysInfo::new();
    /// let meminfo = sysinfo.meminfo()?;
    /// println!("Available: {} KiB", meminfo.mem_available);
    /// # Ok::<(), libproc::v2::Error>(())
    /// ```
    pub fn meminfo(&self) -> Result<MemInfoData> {
        let mut cache = self.meminfo_cache.lock().unwrap();
        
        if let Some(ref data) = *cache {
            return Ok(data.clone());
        }
        
        // 读取并解析 /proc/meminfo
        let meminfo = crate::procfs::meminfo::read_meminfo()
            .map_err(|e| Error::Other(format!("Failed to read meminfo: {}", e)))?;
        
        let data = MemInfoData::from_meminfo(&meminfo);
        *cache = Some(data.clone());
        
        Ok(data)
    }

    /// 清除缓存
    ///
    /// 清除所有缓存的数据，下次访问时将重新读取。
    /// 在循环模式下使用此方法可以获取最新的系统信息。
    pub fn clear_cache(&self) {
        let mut cache = self.meminfo_cache.lock().unwrap();
        *cache = None;
    }

    /// 检查是否有缓存数据
    pub fn has_cache(&self) -> bool {
        let cache = self.meminfo_cache.lock().unwrap();
        cache.is_some()
    }
}

impl Default for SysInfo {
    fn default() -> Self {
        Self::new()
    }
}

/// 内存信息数据
///
/// 包含从 `/proc/meminfo` 解析的所有内存相关字段。
/// 所有值的单位都是 KiB（1024 字节）。
#[derive(Clone, Debug)]
pub struct MemInfoData {
    // 基本内存信息
    pub mem_total: u64,
    pub mem_free: u64,
    pub mem_available: u64,
    pub buffers: u64,
    pub cached: u64,
    pub sreclaimable: u64,
    pub shmem: u64,
    
    // 交换空间
    pub swap_total: u64,
    pub swap_free: u64,
    pub swap_cached: u64,
    
    // 提交内存
    pub commit_limit: u64,
    pub committed_as: u64,
    
    // 活跃/非活跃内存
    pub active: u64,
    pub active_file: u64,
    pub active_anon: u64,
    pub inactive: u64,
    pub inactive_file: u64,
    pub inactive_anon: u64,
    
    // 其他统计
    pub dirty: u64,
    pub writeback: u64,
    pub anon_pages: u64,
    pub mapped: u64,
    pub slab: u64,
    pub page_tables: u64,
    
    // 大页
    pub hugepages_total: u64,
    pub hugepages_free: u64,
    pub hugepages_rsvd: u64,
    pub hugepages_surp: u64,
    pub hugepagesize: u64,
    
    // High/Low 内存（32位系统）
    pub high_total: u64,
    pub high_free: u64,
    pub low_total: u64,
    pub low_free: u64,
    
    // 其他
    pub sunreclaim: u64,
    pub kernel_stack: u64,
    pub unevictable: u64,
    pub mlocked: u64,
    pub kreclaimable: u64,
    pub hugetlb: u64,
    pub anon_huge_pages: u64,
    pub file_huge_pages: u64,
    pub file_pmd_mapped: u64,
}

impl MemInfoData {
    /// 从 MemInfo 结构创建 MemInfoData
    pub(crate) fn from_meminfo(mi: &MemInfo) -> Self {
        Self {
            mem_total: mi.mem_total,
            mem_free: mi.mem_free,
            mem_available: mi.mem_available,
            buffers: mi.buffers,
            cached: mi.cached,
            sreclaimable: mi.sreclaimable,
            shmem: mi.shmem,
            swap_total: mi.swap_total,
            swap_free: mi.swap_free,
            swap_cached: mi.swap_cached,
            commit_limit: mi.commit_limit,
            committed_as: mi.committed_as,
            active: mi.active,
            active_file: mi.active_file,
            active_anon: mi.active_anon,
            inactive: mi.inactive,
            inactive_file: mi.inactive_file,
            inactive_anon: mi.inactive_anon,
            dirty: mi.dirty,
            writeback: mi.writeback,
            anon_pages: mi.anon_pages,
            mapped: mi.mapped,
            slab: mi.slab,
            page_tables: mi.page_tables,
            hugepages_total: mi.hugepages_total,
            hugepages_free: mi.hugepages_free,
            hugepages_rsvd: mi.hugepages_rsvd,
            hugepages_surp: mi.hugepages_surp,
            hugepagesize: mi.hugepagesize,
            high_total: mi.high_total,
            high_free: mi.high_free,
            low_total: mi.low_total,
            low_free: mi.low_free,
            sunreclaim: mi.sunreclaim,
            kernel_stack: mi.kernel_stack,
            unevictable: mi.unevictable,
            mlocked: mi.mlocked,
            kreclaimable: mi.kreclaimable,
            hugetlb: mi.hugetlb,
            anon_huge_pages: mi.anon_huge_pages,
            file_huge_pages: mi.file_huge_pages,
            file_pmd_mapped: mi.file_pmd_mapped,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sysinfo_new() {
        let sysinfo = SysInfo::new();
        assert!(!sysinfo.has_cache());
    }

    #[test]
    fn test_meminfo_read() {
        let sysinfo = SysInfo::new();
        let meminfo = sysinfo.meminfo().unwrap();
        
        // 基本检查：总内存应该大于 0
        assert!(meminfo.mem_total > 0);
        assert!(meminfo.mem_free <= meminfo.mem_total);
    }

    #[test]
    fn test_meminfo_cache() {
        let sysinfo = SysInfo::new();
        
        // 第一次调用
        assert!(!sysinfo.has_cache());
        let meminfo1 = sysinfo.meminfo().unwrap();
        assert!(sysinfo.has_cache());
        
        // 第二次调用应该使用缓存
        let meminfo2 = sysinfo.meminfo().unwrap();
        assert_eq!(meminfo1.mem_total, meminfo2.mem_total);
    }

    #[test]
    fn test_clear_cache() {
        let sysinfo = SysInfo::new();
        
        // 读取数据
        let _ = sysinfo.meminfo().unwrap();
        assert!(sysinfo.has_cache());
        
        // 清除缓存
        sysinfo.clear_cache();
        assert!(!sysinfo.has_cache());
    }

    #[test]
    fn test_meminfo_fields() {
        let sysinfo = SysInfo::new();
        let meminfo = sysinfo.meminfo().unwrap();
        
        // 检查关键字段
        assert!(meminfo.mem_total > 0);
        assert!(meminfo.mem_free <= meminfo.mem_total);
        
        // MemAvailable 可能为 0（旧内核）
        if meminfo.mem_available > 0 {
            assert!(meminfo.mem_available <= meminfo.mem_total);
        }
        
        // Swap 可能为 0（无交换空间）
        if meminfo.swap_total > 0 {
            assert!(meminfo.swap_free <= meminfo.swap_total);
        }
    }

    #[test]
    fn test_sysinfo_clone() {
        let sysinfo1 = SysInfo::new();
        let _ = sysinfo1.meminfo().unwrap();
        
        // 克隆应该共享缓存
        let sysinfo2 = sysinfo1.clone();
        assert!(sysinfo2.has_cache());
    }
}