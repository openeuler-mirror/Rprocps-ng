use crate::errors::Result;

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
}

pub fn read_meminfo() -> Result<MemInfo> {
    Err(crate::errors::Error::NotImplemented)
}

pub fn parse_meminfo_str(s: &str) -> Result<MemInfo> {
    let mut mi = MemInfo::default();
    for line in s.lines() {
        let mut parts = line.split_whitespace();
        if let Some(key) = parts.next() {
            if let Some(val_str) = parts.next() {
                let val = val_str.parse::<u64>().map_err(|_| crate::errors::Error::Parse)?;
                match key.trim_end_matches(':') {
                    "MemTotal" => mi.mem_total = val,
                    "MemFree" => mi.mem_free = val,
                    "MemAvailable" => mi.mem_available = val,
                    "Buffers" => mi.buffers = val,
                    "Cached" => mi.cached = val,
                    "SwapTotal" => mi.swap_total = val,
                    "SwapFree" => mi.swap_free = val,
                    "Shmem" => mi.shmem = val,
                    _ => {}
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
        let sample = "MemTotal:       16392656 kB\nMemFree:         5498468 kB\nMemAvailable:    9866476 kB\nBuffers:          306728 kB\nCached:          5853472 kB\nSwapTotal:       2097148 kB\nSwapFree:        2066188 kB\nShmem:            512204 kB\n";
        let mi = parse_meminfo_str(sample).unwrap();
        assert_eq!(mi.mem_total, 16392656);
        assert_eq!(mi.mem_free, 5498468);
        assert_eq!(mi.mem_available, 9866476);
        assert_eq!(mi.buffers, 306728);
        assert_eq!(mi.cached, 5853472);
        assert_eq!(mi.swap_total, 2097148);
        assert_eq!(mi.swap_free, 2066188);
        assert_eq!(mi.shmem, 512204);
    }
}