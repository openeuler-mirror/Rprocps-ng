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