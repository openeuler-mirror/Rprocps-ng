//! 解析 `/proc/meminfo` 为结构化 `MemInfo`
//!
//! 字段映射遵循原生 procps-ng，单位统一为 KiB（按上游约定）。
//! 读取采用缓冲行迭代，解析容错：未知字段忽略。
use crate::errors::{Error, Result};

#[derive(Clone, Debug, Default)]
pub struct MemInfo {
    pub mem_total: u64,
    pub mem_free: u64,
    pub mem_available: u64,
    pub buffers: u64,
    pub cached: u64,
    pub swap_total: u64,
    pub swap_free: u64,
    pub shmem: u64,
    pub sreclaimable: u64,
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
    pub hugepagesize: u64,
    pub anon_huge_pages: u64,
    pub file_huge_pages: u64,
    pub file_pmd_mapped: u64,
}

pub fn read_meminfo() -> Result<MemInfo> {
    read_meminfo_from("/proc/meminfo")
}

fn read_meminfo_from(path: &str) -> Result<MemInfo> {
    let file = std::fs::File::open(path).map_err(|e| Error::IoPath {
        source: e,
        path: path.to_string(),
    })?;
    let reader = std::io::BufReader::new(file);
    parse_meminfo_reader(reader)
}

pub fn parse_meminfo_str(s: &str) -> Result<MemInfo> {
    let mut mi = MemInfo::default();
    for line in s.lines() {
        if let Some((key, rest)) = line.split_once(':') {
            let field_name = key.trim().to_string();
            if let Some(slot) = field_slot(&mut mi, &field_name) {
                if let Some(val_str) = rest.split_whitespace().next() {
                    let val = val_str.parse::<u64>().map_err(|e| Error::ParseField {
                        field: field_name.clone(),
                        message: Some(e.to_string()),
                    })?;
                    *slot = val;
                } else {
                    return Err(Error::ParseField {
                        field: field_name,
                        message: None,
                    });
                }
            }
        }
    }
    Ok(mi)
}

fn field_slot<'a>(mi: &'a mut MemInfo, key: &str) -> Option<&'a mut u64> {
    match key {
        "MemTotal" => Some(&mut mi.mem_total),
        "MemFree" => Some(&mut mi.mem_free),
        "MemAvailable" => Some(&mut mi.mem_available),
        "Buffers" => Some(&mut mi.buffers),
        "Cached" => Some(&mut mi.cached),
        "SwapTotal" => Some(&mut mi.swap_total),
        "SwapFree" => Some(&mut mi.swap_free),
        "Shmem" => Some(&mut mi.shmem),
        "SReclaimable" => Some(&mut mi.sreclaimable),
        "SwapCached" => Some(&mut mi.swap_cached),
        "CommitLimit" => Some(&mut mi.commit_limit),
        "Committed_AS" => Some(&mut mi.committed_as),
        "Active" => Some(&mut mi.active),
        "Active(file)" => Some(&mut mi.active_file),
        "Active(anon)" => Some(&mut mi.active_anon),
        "Inactive" => Some(&mut mi.inactive),
        "Inactive(file)" => Some(&mut mi.inactive_file),
        "Inactive(anon)" => Some(&mut mi.inactive_anon),
        "Dirty" => Some(&mut mi.dirty),
        "Writeback" => Some(&mut mi.writeback),
        "AnonPages" => Some(&mut mi.anon_pages),
        "Mapped" => Some(&mut mi.mapped),
        "Slab" => Some(&mut mi.slab),
        "PageTables" => Some(&mut mi.page_tables),
        "HugePages_Total" => Some(&mut mi.hugepages_total),
        "HugePages_Free" => Some(&mut mi.hugepages_free),
        "HugePages_Rsvd" => Some(&mut mi.hugepages_rsvd),
        "HugePages_Surp" => Some(&mut mi.hugepages_surp),
        "HighTotal" => Some(&mut mi.high_total),
        "HighFree" => Some(&mut mi.high_free),
        "LowTotal" => Some(&mut mi.low_total),
        "LowFree" => Some(&mut mi.low_free),
        "SUnreclaim" => Some(&mut mi.sunreclaim),
        "KernelStack" => Some(&mut mi.kernel_stack),
        "Unevictable" => Some(&mut mi.unevictable),
        "Mlocked" => Some(&mut mi.mlocked),
        "KReclaimable" => Some(&mut mi.kreclaimable),
        "Hugetlb" => Some(&mut mi.hugetlb),
        "Hugepagesize" => Some(&mut mi.hugepagesize),
        "AnonHugePages" => Some(&mut mi.anon_huge_pages),
        "FileHugePages" => Some(&mut mi.file_huge_pages),
        "FilePmdMapped" => Some(&mut mi.file_pmd_mapped),
        _ => None,
    }
}

pub fn parse_meminfo_reader<R: std::io::BufRead>(reader: R) -> Result<MemInfo> {
    let mut mi = MemInfo::default();
    for line in reader.lines() {
        let line = line.map_err(|_| Error::Io)?;
        if let Some((key, rest)) = line.split_once(':') {
            let field_name = key.trim().to_string();
            if let Some(slot) = field_slot(&mut mi, &field_name) {
                if let Some(val_str) = rest.split_whitespace().next() {
                    let val = val_str.parse::<u64>().map_err(|e| Error::ParseField {
                        field: field_name.clone(),
                        message: Some(e.to_string()),
                    })?;
                    *slot = val;
                } else {
                    return Err(Error::ParseField {
                        field: field_name,
                        message: None,
                    });
                }
            }
        }
    }
    Ok(mi)
}
