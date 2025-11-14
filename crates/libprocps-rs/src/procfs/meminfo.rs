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
    let file = std::fs::File::open(path).map_err(|_| Error::Io)?;
    let reader = std::io::BufReader::new(file);
    parse_meminfo_reader(reader)
}

pub fn parse_meminfo_str(s: &str) -> Result<MemInfo> {
    let mut mi = MemInfo::default();
    for line in s.lines() {
        if let Some((key, rest)) = line.split_once(':') {
            if let Some(slot) = field_slot(&mut mi, key.trim()) {
                if let Some(val_str) = rest.split_whitespace().next() {
                    let val = val_str.parse::<u64>().map_err(|_| Error::Parse)?;
                    *slot = val;
                } else {
                    return Err(Error::Parse);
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
            if let Some(slot) = field_slot(&mut mi, key.trim()) {
                if let Some(val_str) = rest.split_whitespace().next() {
                    let val = val_str.parse::<u64>().map_err(|_| Error::Parse)?;
                    *slot = val;
                } else {
                    return Err(Error::Parse);
                }
            }
        }
    }
    Ok(mi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_meminfo() {
        let sample = "MemTotal:       16392656 kB\nMemFree:         5498468 kB\nMemAvailable:    9866476 kB\nBuffers:          306728 kB\nCached:          5853472 kB\nSwapTotal:       2097148 kB\nSwapFree:        2066188 kB\nShmem:            512204 kB\nSReclaimable:      321000 kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.mem_total, 16392656);
        assert_eq!(mi.mem_free, 5498468);
        assert_eq!(mi.mem_available, 9866476);
        assert_eq!(mi.buffers, 306728);
        assert_eq!(mi.cached, 5853472);
        assert_eq!(mi.swap_total, 2097148);
        assert_eq!(mi.swap_free, 2066188);
        assert_eq!(mi.shmem, 512204);
        assert_eq!(mi.sreclaimable, 321000);
    }

    #[test]
    fn parse_invalid_number_should_error() {
        let sample = "MemTotal:       not_a_number kB\n";
        let err = parse_meminfo_str(sample).unwrap_err();
        match err {
            Error::Parse => {}
            _ => panic!("unexpected error"),
        }
    }

    #[test]
    fn read_invalid_path_should_io_error() {
        let err = read_meminfo_from("/__nonexistent__/meminfo").unwrap_err();
        match err {
            Error::Io => {}
            _ => panic!("unexpected error"),
        }
    }

    #[test]
    fn unknown_key_with_nonnumeric_value_should_be_ignored() {
        let sample = "Foo: abc\nMemTotal: 1000 kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.mem_total, 1000);
    }

    #[test]
    fn missing_keys_should_default_zero() {
        let sample = "MemTotal: 1234 kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.mem_total, 1234);
        assert_eq!(mi.mem_free, 0);
        assert_eq!(mi.mem_available, 0);
        assert_eq!(mi.buffers, 0);
        assert_eq!(mi.cached, 0);
        assert_eq!(mi.swap_total, 0);
        assert_eq!(mi.swap_free, 0);
        assert_eq!(mi.shmem, 0);
        assert_eq!(mi.sreclaimable, 0);
    }

    #[test]
    fn parse_with_tabs_and_spaces() {
        let sample = "MemFree:\t  123 kB\nMemAvailable:\t456   kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.mem_free, 123);
        assert_eq!(mi.mem_available, 456);
    }

    #[test]
    fn parse_reader_minimal_meminfo() {
        let sample = "MemTotal:       1000 kB\nMemFree: 100 kB\nSReclaimable: 7 kB\n";
        let cur = std::io::Cursor::new(sample);
        let mi = parse_meminfo_reader(cur).unwrap();
        assert_eq!(mi.mem_total, 1000);
        assert_eq!(mi.mem_free, 100);
        assert_eq!(mi.sreclaimable, 7);
    }

    #[test]
    fn parse_common_keys() {
        let sample = "SwapCached: 12 kB\nCommitLimit: 300000 kB\nCommitted_AS: 123456 kB\nActive: 2222 kB\nInactive: 1111 kB\nDirty: 5 kB\nWriteback: 6 kB\nAnonPages: 777 kB\nMapped: 888 kB\nSlab: 999 kB\nPageTables: 444 kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.swap_cached, 12);
        assert_eq!(mi.commit_limit, 300000);
        assert_eq!(mi.committed_as, 123456);
        assert_eq!(mi.active, 2222);
        assert_eq!(mi.inactive, 1111);
        assert_eq!(mi.dirty, 5);
        assert_eq!(mi.writeback, 6);
        assert_eq!(mi.anon_pages, 777);
        assert_eq!(mi.mapped, 888);
        assert_eq!(mi.slab, 999);
        assert_eq!(mi.page_tables, 444);
    }

    #[test]
    fn parse_bracket_keys() {
        let sample = "Active(file): 101 kB\nActive(anon): 202 kB\nInactive(file): 303 kB\nInactive(anon): 404 kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.active_file, 101);
        assert_eq!(mi.active_anon, 202);
        assert_eq!(mi.inactive_file, 303);
        assert_eq!(mi.inactive_anon, 404);
    }

    #[test]
    fn parse_hugepages_and_low_high() {
        let sample = "HugePages_Total: 16\nHugePages_Free: 4\nHugePages_Rsvd: 2\nHugePages_Surp: 1\nHighTotal: 512000 kB\nHighFree: 128000 kB\nLowTotal: 4096000 kB\nLowFree: 1024000 kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.hugepages_total, 16);
        assert_eq!(mi.hugepages_free, 4);
        assert_eq!(mi.hugepages_rsvd, 2);
        assert_eq!(mi.hugepages_surp, 1);
        assert_eq!(mi.high_total, 512000);
        assert_eq!(mi.high_free, 128000);
        assert_eq!(mi.low_total, 4096000);
        assert_eq!(mi.low_free, 1024000);
    }

    #[test]
    fn parse_kernel_related_keys() {
        let sample = "SUnreclaim: 53744 kB\nKernelStack: 5988 kB\nUnevictable: 16 kB\nMlocked: 16 kB\nKReclaimable: 35008 kB\nHugetlb: 0 kB\nHugepagesize: 2048 kB\nAnonHugePages: 0 kB\nFileHugePages: 0 kB\nFilePmdMapped: 0 kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.sunreclaim, 53744);
        assert_eq!(mi.kernel_stack, 5988);
        assert_eq!(mi.unevictable, 16);
        assert_eq!(mi.mlocked, 16);
        assert_eq!(mi.kreclaimable, 35008);
        assert_eq!(mi.hugetlb, 0);
        assert_eq!(mi.hugepagesize, 2048);
        assert_eq!(mi.anon_huge_pages, 0);
        assert_eq!(mi.file_huge_pages, 0);
        assert_eq!(mi.file_pmd_mapped, 0);
    }
}
