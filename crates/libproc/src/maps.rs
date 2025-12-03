//! 进程内存映射解析
//!
//! 本模块提供解析 `/proc/[pid]/maps` 和 `/proc/[pid]/smaps` 文件的功能。
//!
//! # 功能
//!
//! - 读取和解析 `/proc/[pid]/maps` 文件，获取进程的内存映射信息
//! - 读取和解析 `/proc/[pid]/smaps` 文件，获取详细的内存统计信息
//!
//! # 使用示例
//!
//! ```rust,no_run
//! use libproc::maps::{read_maps, read_smaps};
//!
//! // 读取进程的内存映射
//! let maps = read_maps(1234)?;
//! for entry in maps {
//!     println!("{:016x}-{:016x} {} {}", 
//!         entry.address_start, 
//!         entry.address_end,
//!         entry.perms,
//!         entry.pathname);
//! }
//!
//! // 读取详细的内存统计信息
//! let smaps = read_smaps(1234)?;
//! for entry in smaps {
//!     println!("{:016x}-{:016x} Size: {} KB, RSS: {} KB",
//!         entry.map.address_start,
//!         entry.map.address_end,
//!         entry.size,
//!         entry.rss);
//! }
//! # Ok::<(), std::io::Error>(())
//! ```

use std::io;

/// 内存映射条目
///
/// 表示 `/proc/[pid]/maps` 文件中的一行，包含进程的一个内存映射区域的基本信息。
///
/// # 字段说明
///
/// - `address_start`: 映射区域的起始地址（十六进制）
/// - `address_end`: 映射区域的结束地址（十六进制）
/// - `perms`: 权限字符串，格式为 `rwxp`，其中：
///   - `r` = 可读
///   - `w` = 可写
///   - `x` = 可执行
///   - `p` = 私有（或 `s` = 共享）
/// - `offset`: 文件偏移量（十六进制）
/// - `dev`: 设备号，格式为 `major:minor`
/// - `inode`: 文件的 inode 号
/// - `pathname`: 映射的文件路径，如果是匿名映射则为空字符串或特殊标记（如 `[heap]`, `[stack]`）
///
/// # 示例
///
/// ```
/// # use libproc::maps::MapEntry;
/// let entry = MapEntry {
///     address_start: 0x00400000,
///     address_end: 0x00452000,
///     perms: "r-xp".to_string(),
///     offset: 0x00000000,
///     dev: "08:02".to_string(),
///     inode: 173521,
///     pathname: "/usr/bin/bash".to_string(),
/// };
/// ```
#[derive(Debug, Clone)]
pub struct MapEntry {
    /// 映射区域的起始地址
    pub address_start: u64,
    
    /// 映射区域的结束地址
    pub address_end: u64,
    
    /// 权限字符串（rwxp 或 rwxs）
    pub perms: String,
    
    /// 文件偏移量
    pub offset: u64,
    
    /// 设备号（major:minor）
    pub dev: String,
    
    /// 文件 inode 号
    pub inode: u64,
    
    /// 映射的文件路径或特殊标记
    pub pathname: String,
}

/// 详细内存映射信息
///
/// 表示 `/proc/[pid]/smaps` 文件中的一个映射条目，包含基本映射信息和详细的内存统计。
///
/// # 字段说明
///
/// - `map`: 基本映射信息（来自 maps 行）
/// - `size`: 映射区域的大小（KB）
/// - `rss`: 常驻内存大小（Resident Set Size，KB）
/// - `pss`: 按比例共享内存大小（Proportional Set Size，KB）
/// - `shared_clean`: 共享的干净页面（KB）
/// - `shared_dirty`: 共享的脏页面（KB）
/// - `private_clean`: 私有的干净页面（KB）
/// - `private_dirty`: 私有的脏页面（KB）
/// - `referenced`: 被引用的内存（KB）
/// - `anonymous`: 匿名内存（KB）
/// - `swap`: 交换到磁盘的内存（KB）
/// - `kernel_page_size`: 内核页面大小（KB）
/// - `mmu_page_size`: MMU 页面大小（KB）
/// - `locked`: 被锁定的内存（KB）
///
/// # 示例
///
/// ```
/// # use libproc::maps::{MapEntry, SmapsEntry};
/// let entry = SmapsEntry {
///     map: MapEntry {
///         address_start: 0x00400000,
///         address_end: 0x00452000,
///         perms: "r-xp".to_string(),
///         offset: 0x00000000,
///         dev: "08:02".to_string(),
///         inode: 173521,
///         pathname: "/usr/bin/bash".to_string(),
///     },
///     size: 328,
///     rss: 296,
///     pss: 296,
///     shared_clean: 0,
///     shared_dirty: 0,
///     private_clean: 296,
///     private_dirty: 0,
///     referenced: 296,
///     anonymous: 0,
///     swap: 0,
///     kernel_page_size: 4,
///     mmu_page_size: 4,
///     locked: 0,
/// };
/// ```
#[derive(Debug, Clone)]
pub struct SmapsEntry {
    /// 基本映射信息
    pub map: MapEntry,
    
    /// 映射区域大小（KB）
    pub size: u64,
    
    /// 常驻内存大小（KB）
    pub rss: u64,
    
    /// 按比例共享内存大小（KB）
    pub pss: u64,
    
    /// 共享的干净页面（KB）
    pub shared_clean: u64,
    
    /// 共享的脏页面（KB）
    pub shared_dirty: u64,
    
    /// 私有的干净页面（KB）
    pub private_clean: u64,
    
    /// 私有的脏页面（KB）
    pub private_dirty: u64,
    
    /// 被引用的内存（KB）
    pub referenced: u64,
    
    /// 匿名内存（KB）
    pub anonymous: u64,
    
    /// 交换到磁盘的内存（KB）
    pub swap: u64,
    
    /// 内核页面大小（KB）
    pub kernel_page_size: u64,
    
    /// MMU 页面大小（KB）
    pub mmu_page_size: u64,
    
    /// 被锁定的内存（KB）
    pub locked: u64,
}

/// 读取进程的内存映射
///
/// 读取并解析 `/proc/[pid]/maps` 文件，返回进程的所有内存映射条目。
///
/// # 参数
///
/// - `pid`: 进程 ID
///
/// # 返回值
///
/// 成功时返回 `Vec<MapEntry>`，包含所有内存映射条目。
/// 失败时返回 `io::Error`。
///
/// # 错误
///
/// - 进程不存在
/// - 权限不足
/// - 文件格式错误
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::maps::read_maps;
///
/// let maps = read_maps(1234)?;
/// println!("Found {} memory mappings", maps.len());
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn read_maps(pid: i32) -> io::Result<Vec<MapEntry>> {
    // TODO: 在 Task 0.2 中实现
    unimplemented!("read_maps will be implemented in Task 0.2")
}

/// 读取进程的详细内存映射
///
/// 读取并解析 `/proc/[pid]/smaps` 文件，返回进程的所有详细内存映射信息。
///
/// # 参数
///
/// - `pid`: 进程 ID
///
/// # 返回值
///
/// 成功时返回 `Vec<SmapsEntry>`，包含所有详细内存映射条目。
/// 失败时返回 `io::Error`。
///
/// # 错误
///
/// - 进程不存在
/// - 权限不足
/// - 文件格式错误
/// - 内核不支持 smaps（较旧的内核）
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::maps::read_smaps;
///
/// let smaps = read_smaps(1234)?;
/// for entry in smaps {
///     println!("Mapping at {:016x}: {} KB RSS",
///         entry.map.address_start, entry.rss);
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn read_smaps(pid: i32) -> io::Result<Vec<SmapsEntry>> {
    // TODO: 在 Task 0.3 中实现
    unimplemented!("read_smaps will be implemented in Task 0.3")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_entry_creation() {
        let entry = MapEntry {
            address_start: 0x00400000,
            address_end: 0x00452000,
            perms: "r-xp".to_string(),
            offset: 0x00000000,
            dev: "08:02".to_string(),
            inode: 173521,
            pathname: "/usr/bin/bash".to_string(),
        };

        assert_eq!(entry.address_start, 0x00400000);
        assert_eq!(entry.address_end, 0x00452000);
        assert_eq!(entry.perms, "r-xp");
        assert_eq!(entry.pathname, "/usr/bin/bash");
    }

    #[test]
    fn test_smaps_entry_creation() {
        let map = MapEntry {
            address_start: 0x00400000,
            address_end: 0x00452000,
            perms: "r-xp".to_string(),
            offset: 0x00000000,
            dev: "08:02".to_string(),
            inode: 173521,
            pathname: "/usr/bin/bash".to_string(),
        };

        let entry = SmapsEntry {
            map: map.clone(),
            size: 328,
            rss: 296,
            pss: 296,
            shared_clean: 0,
            shared_dirty: 0,
            private_clean: 296,
            private_dirty: 0,
            referenced: 296,
            anonymous: 0,
            swap: 0,
            kernel_page_size: 4,
            mmu_page_size: 4,
            locked: 0,
        };

        assert_eq!(entry.map.address_start, 0x00400000);
        assert_eq!(entry.size, 328);
        assert_eq!(entry.rss, 296);
    }

    #[test]
    fn test_map_entry_clone() {
        let entry = MapEntry {
            address_start: 0x00400000,
            address_end: 0x00452000,
            perms: "r-xp".to_string(),
            offset: 0x00000000,
            dev: "08:02".to_string(),
            inode: 173521,
            pathname: "/usr/bin/bash".to_string(),
        };

        let cloned = entry.clone();
        assert_eq!(entry.address_start, cloned.address_start);
        assert_eq!(entry.pathname, cloned.pathname);
    }
}
