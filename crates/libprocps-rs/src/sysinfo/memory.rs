use crate::procfs::meminfo::MemInfo;

#[derive(Clone, Debug, Default)]
pub struct MemoryStats {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub shared: u64,
    pub buff_cache: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub swap_free: u64,
}

pub fn compute_memory_stats(m: &MemInfo) -> MemoryStats {
    let total = m.mem_total;
    let free = m.mem_free;
    let shared = m.shmem;
    let buff_cache = m.buffers + m.cached + m.sreclaimable;
    let available = if m.mem_available > 0 {
        m.mem_available
    } else {
        // Fallback approximation for older kernels
        let mut avail = free + buff_cache;
        if avail > total { avail = total; }
        avail
    };
    let used = if m.mem_available > 0 {
        total.saturating_sub(m.mem_available)
    } else {
        total.saturating_sub(free).saturating_sub(buff_cache)
    };
    let swap_total = m.swap_total;
    let swap_free = m.swap_free;
    let swap_used = swap_total.saturating_sub(swap_free);

    MemoryStats {
        total,
        used,
        free,
        shared,
        buff_cache,
        available,
        swap_total,
        swap_used,
        swap_free,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procfs::meminfo::MemInfo;

    #[test]
    fn compute_with_mem_available() {
        let m = MemInfo {
            mem_total: 1000,
            mem_free: 100,
            mem_available: 400,
            buffers: 20,
            cached: 30,
            sreclaimable: 5,
            swap_total: 200,
            swap_free: 50,
            shmem: 10,
            ..Default::default()
        };
        let s = compute_memory_stats(&m);
        assert_eq!(s.total, 1000);
        assert_eq!(s.used, 600);
        assert_eq!(s.free, 100);
        assert_eq!(s.shared, 10);
        assert_eq!(s.buff_cache, 55);
        assert_eq!(s.available, 400);
        assert_eq!(s.swap_total, 200);
        assert_eq!(s.swap_free, 50);
        assert_eq!(s.swap_used, 150);
    }

    #[test]
    fn compute_without_mem_available() {
        let m = MemInfo {
            mem_total: 1000,
            mem_free: 200,
            mem_available: 0,
            buffers: 100,
            cached: 50,
            sreclaimable: 0,
            swap_total: 0,
            swap_free: 0,
            shmem: 0,
            ..Default::default()
        };
        let s = compute_memory_stats(&m);
        assert_eq!(s.used, 1000 - 200 - (100 + 50));
        assert_eq!(s.buff_cache, 150);
        assert_eq!(s.available, 200 + 150);
    }
}
