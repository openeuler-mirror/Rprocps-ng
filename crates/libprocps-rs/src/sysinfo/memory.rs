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
