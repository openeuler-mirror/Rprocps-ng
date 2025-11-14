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

pub fn compute_memory_stats(_m: &MemInfo) -> MemoryStats {
    MemoryStats::default()
}
