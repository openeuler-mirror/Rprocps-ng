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

    #[test]
    fn parse_invalid_number_should_error() {
        let sample = "MemTotal:       not_a_number kB\n";
        let err = parse_meminfo_str(sample).unwrap_err();
        match err { Error::Parse => {}, _ => panic!("unexpected error") }
    }

    #[test]
    fn read_invalid_path_should_io_error() {
        let err = read_meminfo_from("/__nonexistent__/meminfo").unwrap_err();
        match err { Error::Io => {}, _ => panic!("unexpected error") }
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
        let sample = "MemTotal:       1000 kB\nMemFree: 100 kB\n";
        let cur = std::io::Cursor::new(sample);
        let mi = parse_meminfo_reader(cur).unwrap();
        assert_eq!(mi.mem_total, 1000);
        assert_eq!(mi.mem_free, 100);
    }
}