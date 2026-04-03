//! /proc/meminfo 解析器

use std::fs;
use std::io;
#[cfg(feature = "serde")]
use serde::Serialize;

/// 内存信息结构
#[cfg_attr(feature = "serde", derive(Serialize))]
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

/// AI-Ready内存信息结构
///
/// 用于结构化输出的内存信息,所有字段使用*_bytes后缀,确保原始精度。
/// 所有内存值以字节为单位,避免单位转换引入的精度损失。
#[cfg_attr(feature = "serde", derive(Serialize))]
#[derive(Clone, Debug)]
pub struct MemoryInfo {
    /// 总内存 (字节)
    pub total_bytes: u64,
    
    /// 已用内存 (字节)
    pub used_bytes: u64,
    
    /// 空闲内存 (字节)
    pub free_bytes: u64,
    
    /// 共享内存 (字节)
    pub shared_bytes: u64,
    
    /// 缓冲区 (字节)
    pub buffers_bytes: u64,
    
    /// 缓存 (字节)
    pub cached_bytes: u64,
    
    /// 可用内存 (字节)
    pub available_bytes: u64,
    
    /// Swap总量 (字节)
    pub swap_total_bytes: u64,
    
    /// Swap已用 (字节)
    pub swap_used_bytes: u64,
    
    /// Swap空闲 (字节)
    pub swap_free_bytes: u64,
}

impl MemInfo {
    /// 转换为AI-Ready格式
    ///
    /// 将KB单位的内存信息转换为字节单位,确保原始精度。
    /// 计算used_bytes = total - free - buffers - cached。
    ///
    /// # 返回值
    ///
    /// 返回MemoryInfo结构,所有字段以字节为单位。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use libproc::meminfo::read_meminfo;
    ///
    /// let meminfo = read_meminfo().unwrap();
    /// let ai_ready = meminfo.to_ai_ready();
    /// println!("Total memory: {} bytes", ai_ready.total_bytes);
    /// ```
    pub fn to_ai_ready(&self) -> MemoryInfo {
        // /proc/meminfo中的值以KB为单位,需要转换为字节
        let total_bytes = self.mem_total * 1024;
        let free_bytes = self.mem_free * 1024;
        let available_bytes = self.mem_available * 1024;
        let buffers_bytes = self.buffers * 1024;
        let cached_bytes = self.cached * 1024;
        let shared_bytes = self.shmem * 1024;
        
        // 计算已用内存: total - available
        // 注意: 这里使用available而不是free,因为available考虑了可回收的缓存
        let used_bytes = if available_bytes <= total_bytes {
            total_bytes - available_bytes
        } else {
            0 // 防止下溢
        };
        
        // Swap信息
        let swap_total_bytes = self.swap_total * 1024;
        let swap_free_bytes = self.swap_free * 1024;
        let swap_used_bytes = if swap_free_bytes <= swap_total_bytes {
            swap_total_bytes - swap_free_bytes
        } else {
            0 // 防止下溢
        };
        
        MemoryInfo {
            total_bytes,
            used_bytes,
            free_bytes,
            shared_bytes,
            buffers_bytes,
            cached_bytes,
            available_bytes,
            swap_total_bytes,
            swap_used_bytes,
            swap_free_bytes,
        }
    }
}

/// 为MemoryInfo实现DataSchema trait
///
/// 提供Schema元数据和完整的JSON Schema定义,用于结构化输出的自描述。
#[cfg(feature = "json")]
impl crate::schema::DataSchema for MemoryInfo {
    fn schema_name() -> &'static str {
        "memory_info"
    }
    
    fn schema_version() -> &'static str {
        "1.0.0"
    }
    
    fn schema_definition() -> serde_json::Value {
        serde_json::json!({
            "name": "memory_info",
            "version": "1.0.0",
            "description": "AI-Ready memory information structure",
            "fields": {
                "total_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Total physical memory in bytes",
                    "required": true
                },
                "used_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Used memory in bytes (total - available)",
                    "required": true
                },
                "free_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Free memory in bytes",
                    "required": true
                },
                "shared_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Shared memory in bytes",
                    "required": true
                },
                "buffers_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Buffer cache in bytes",
                    "required": true
                },
                "cached_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Page cache in bytes",
                    "required": true
                },
                "available_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Available memory in bytes (includes reclaimable cache)",
                    "required": true
                },
                "swap_total_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Total swap space in bytes",
                    "required": true
                },
                "swap_used_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Used swap space in bytes",
                    "required": true
                },
                "swap_free_bytes": {
                    "type": "integer",
                    "unit": "bytes",
                    "description": "Free swap space in bytes",
                    "required": true
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::DataSchema;

    #[test]
    fn test_read_meminfo() {
        let meminfo = read_meminfo().unwrap();
        
        // 验证基本字段非零
        assert!(meminfo.mem_total > 0);
        // mem_free and mem_available are u64, so they're always >= 0
    }
    
    #[test]
    fn test_meminfo_to_ai_ready() {
        let meminfo = read_meminfo().unwrap();
        let ai_ready = meminfo.to_ai_ready();
        
        // 验证字节转换正确 (KB * 1024 = bytes)
        assert_eq!(ai_ready.total_bytes, meminfo.mem_total * 1024);
        assert_eq!(ai_ready.free_bytes, meminfo.mem_free * 1024);
        assert_eq!(ai_ready.available_bytes, meminfo.mem_available * 1024);
        assert_eq!(ai_ready.buffers_bytes, meminfo.buffers * 1024);
        assert_eq!(ai_ready.cached_bytes, meminfo.cached * 1024);
        assert_eq!(ai_ready.shared_bytes, meminfo.shmem * 1024);
        
        // 验证swap计算正确
        assert_eq!(ai_ready.swap_total_bytes, meminfo.swap_total * 1024);
        assert_eq!(ai_ready.swap_free_bytes, meminfo.swap_free * 1024);
        assert_eq!(
            ai_ready.swap_used_bytes,
            (meminfo.swap_total - meminfo.swap_free) * 1024
        );
        
        // 验证used_bytes计算正确
        assert_eq!(
            ai_ready.used_bytes,
            (meminfo.mem_total - meminfo.mem_available) * 1024
        );
    }
    
    #[test]
    fn test_memory_info_serialization() {
        let meminfo = read_meminfo().unwrap();
        let ai_ready = meminfo.to_ai_ready();
        
        // 测试JSON序列化
        let json = serde_json::to_string(&ai_ready).unwrap();
        assert!(json.contains("\"total_bytes\":"));
        assert!(json.contains("\"used_bytes\":"));
        assert!(json.contains("\"free_bytes\":"));
        assert!(json.contains("\"shared_bytes\":"));
        assert!(json.contains("\"buffers_bytes\":"));
        assert!(json.contains("\"cached_bytes\":"));
        assert!(json.contains("\"available_bytes\":"));
        assert!(json.contains("\"swap_total_bytes\":"));
        assert!(json.contains("\"swap_used_bytes\":"));
        assert!(json.contains("\"swap_free_bytes\":"));
        
        // 验证字段命名使用snake_case
        assert!(!json.contains("\"totalBytes\":"));
        assert!(!json.contains("\"usedBytes\":"));
        assert!(!json.contains("\"freeBytes\":"));
    }
    
    #[test]
    fn test_memory_info_schema_name() {
        assert_eq!(MemoryInfo::schema_name(), "memory_info");
    }
    
    #[test]
    fn test_memory_info_schema_version() {
        let version = MemoryInfo::schema_version();
        assert_eq!(version, "1.0.0");
        
        // 验证版本号符合SemVer格式
        let parts: Vec<&str> = version.split('.').collect();
        assert_eq!(parts.len(), 3);
    }
    
    #[test]
    fn test_memory_info_schema_definition() {
        let schema = MemoryInfo::schema_definition();
        
        // 验证Schema包含必需字段
        assert_eq!(schema["name"], "memory_info");
        assert_eq!(schema["version"], "1.0.0");
        assert!(schema["fields"].is_object());
        
        // 验证关键字段定义
        let fields = &schema["fields"];
        assert!(fields["total_bytes"].is_object());
        assert!(fields["used_bytes"].is_object());
        assert!(fields["free_bytes"].is_object());
        assert!(fields["shared_bytes"].is_object());
        assert!(fields["buffers_bytes"].is_object());
        assert!(fields["cached_bytes"].is_object());
        assert!(fields["available_bytes"].is_object());
        assert!(fields["swap_total_bytes"].is_object());
        assert!(fields["swap_used_bytes"].is_object());
        assert!(fields["swap_free_bytes"].is_object());
        
        // 验证字段包含类型和单位信息
        assert_eq!(fields["total_bytes"]["type"], "integer");
        assert_eq!(fields["total_bytes"]["unit"], "bytes");
        assert_eq!(fields["used_bytes"]["type"], "integer");
        assert_eq!(fields["used_bytes"]["unit"], "bytes");
        assert_eq!(fields["free_bytes"]["type"], "integer");
        assert_eq!(fields["free_bytes"]["unit"], "bytes");
        assert_eq!(fields["swap_total_bytes"]["type"], "integer");
        assert_eq!(fields["swap_total_bytes"]["unit"], "bytes");
        assert_eq!(fields["swap_used_bytes"]["type"], "integer");
        assert_eq!(fields["swap_used_bytes"]["unit"], "bytes");
        assert_eq!(fields["swap_free_bytes"]["type"], "integer");
        assert_eq!(fields["swap_free_bytes"]["unit"], "bytes");
    }
    
    #[test]
    fn test_memory_info_bytes_suffix() {
        let meminfo = read_meminfo().unwrap();
        let ai_ready = meminfo.to_ai_ready();
        
        // 验证所有内存字段都使用*_bytes后缀
        let json = serde_json::to_string(&ai_ready).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        
        // 检查所有字段名都以_bytes结尾
        for (key, _) in parsed.as_object().unwrap() {
            assert!(key.ends_with("_bytes"), "Field {} should end with _bytes", key);
        }
    }
    
    #[test]
    fn test_memory_info_no_underflow() {
        // 测试边界情况: available > total (不应该发生,但要防御性编程)
        let mut meminfo = MemInfo::default();
        meminfo.mem_total = 1000;
        meminfo.mem_available = 2000; // 异常情况
        meminfo.swap_total = 1000;
        meminfo.swap_free = 2000; // 异常情况
        
        let ai_ready = meminfo.to_ai_ready();
        
        // 验证不会发生下溢,used应该为0
        assert_eq!(ai_ready.used_bytes, 0);
        assert_eq!(ai_ready.swap_used_bytes, 0);
    }
}
