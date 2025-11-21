//! /proc/meminfo 解析器

use std::fs;
use std::io::{self, BufRead};

/// 内存信息结构
#[derive(Clone, Debug, Default)]
pub struct MemInfo {
    pub mem_total: u64,
    pub mem_free: u64,
    pub mem_available: u64,
    pub buffers: u64,
    pub cached: u64,
    pub sreclaimable: u64,
    pub shmem: u64,
    pub swap_total: u64,
    pub swap_free: u64,
    pub swap_cached: u64,
    pub commit_limit: u64,
    pub committed_as: u64,
    pub active: u64,
    pub active_file: u64,
    pub active_anon: u64,
    pub inactive: u64,
    pub inactive_file: u64,
    pub inactive_anon: u64,
    pub dirty: u64,
    pub writeback: u64,
    pub anon_pages: u64,
    pub mapped: u64,
    pub slab: u64,
    pub page_tables: u64,
    pub hugepages_total: u64,
    pub hugepages_free: u64,
    pub hugepages_rsvd: u64,
    pub hugepages_surp: u64,
    pub hugepagesize: u64,
    pub high_total: u64,
    pub high_free: u64,
    pub low_total: u64,
    pub low_free: u64,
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

/// 读取并解析 /proc/meminfo
pub fn read_meminfo() -> io::Result<MemInfo> {
    let content = fs::read_to_string("/proc/meminfo")?;
    let mut meminfo = MemInfo::default();
    
    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        
        let key = parts[0].trim_end_matches(':');
        let value = parts[1].parse::<u64>().unwrap_or(0);
        
        match key {
            "MemTotal" => meminfo.mem_total = value,
            "MemFree" => meminfo.mem_free = value,
            "MemAvailable" => meminfo.mem_available = value,
            "Buffers" => meminfo.buffers = value,
            "Cached" => meminfo.cached = value,
            "SReclaimable" => meminfo.sreclaimable = value,
            "Shmem" => meminfo.shmem = value,
            "SwapTotal" => meminfo.swap_total = value,
            "SwapFree" => meminfo.swap_free = value,
            "SwapCached" => meminfo.swap_cached = value,
            "CommitLimit" => meminfo.commit_limit = value,
            "Committed_AS" => meminfo.committed_as = value,
            "Active" => meminfo.active = value,
            "Active(file)" => meminfo.active_file = value,
            "Active(anon)" => meminfo.active_anon = value,
            "Inactive" => meminfo.inactive = value,
            "Inactive(file)" => meminfo.inactive_file = value,
            "Inactive(anon)" => meminfo.inactive_anon = value,
            "Dirty" => meminfo.dirty = value,
            "Writeback" => meminfo.writeback = value,
            "AnonPages" => meminfo.anon_pages = value,
            "Mapped" => meminfo.mapped = value,
            "Slab" => meminfo.slab = value,
            "PageTables" => meminfo.page_tables = value,
            "HugePages_Total" => meminfo.hugepages_total = value,
            "HugePages_Free" => meminfo.hugepages_free = value,
            "HugePages_Rsvd" => meminfo.hugepages_rsvd = value,
            "HugePages_Surp" => meminfo.hugepages_surp = value,
            "Hugepagesize" => meminfo.hugepagesize = value,
            "HighTotal" => meminfo.high_total = value,
            "HighFree" => meminfo.high_free = value,
            "LowTotal" => meminfo.low_total = value,
            "LowFree" => meminfo.low_free = value,
            "SUnreclaim" => meminfo.sunreclaim = value,
            "KernelStack" => meminfo.kernel_stack = value,
            "Unevictable" => meminfo.unevictable = value,
            "Mlocked" => meminfo.mlocked = value,
            "KReclaimable" => meminfo.kreclaimable = value,
            "Hugetlb" => meminfo.hugetlb = value,
            "AnonHugePages" => meminfo.anon_huge_pages = value,
            "FileHugePages" => meminfo.file_huge_pages = value,
            "FilePmdMapped" => meminfo.file_pmd_mapped = value,
            _ => {}
        }
    }
    
    Ok(meminfo)
}