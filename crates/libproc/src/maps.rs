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

use std::fs;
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
///     pss_dirty: 0,
///     shared_clean: 0,
///     shared_dirty: 0,
///     private_clean: 296,
///     private_dirty: 0,
///     referenced: 296,
///     anonymous: 0,
///     ksm: 0,
///     lazy_free: 0,
///     shmem_pmd_mapped: 0,
///     file_pmd_mapped: 0,
///     shared_hugetlb: 0,
///     private_hugetlb: 0,
///     swap: 0,
///     swap_pss: 0,
///     kernel_page_size: 4,
///     mmu_page_size: 4,
///     locked: 0,
///     thp_eligible: 0,
///     vm_flags: "rd ex mr mw me".to_string(),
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

    /// PSS 中的脏页面（KB）
    pub pss_dirty: u64,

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

    /// KSM 合并的内存（KB）
    pub ksm: u64,

    /// 延迟释放的内存（KB）
    pub lazy_free: u64,

    /// 共享内存大页映射（KB）
    pub shmem_pmd_mapped: u64,

    /// 文件大页映射（KB）
    pub file_pmd_mapped: u64,

    /// 共享大页（KB）
    pub shared_hugetlb: u64,

    /// 私有大页（KB）
    pub private_hugetlb: u64,

    /// 交换到磁盘的内存（KB）
    pub swap: u64,

    /// 交换的 PSS（KB）
    pub swap_pss: u64,

    /// 内核页面大小（KB）
    pub kernel_page_size: u64,

    /// MMU 页面大小（KB）
    pub mmu_page_size: u64,

    /// 被锁定的内存（KB）
    pub locked: u64,

    /// 是否符合透明大页条件
    pub thp_eligible: u64,

    /// 虚拟内存标志
    pub vm_flags: String,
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
    let path = format!("/proc/{}/maps", pid);
    let content = fs::read_to_string(&path)?;

    let mut entries = Vec::new();
    for line in content.lines() {
        if let Some(entry) = parse_map_line(line) {
            entries.push(entry);
        }
    }

    Ok(entries)
}

/// 解析单行 maps 条目
///
/// 解析 `/proc/[pid]/maps` 文件中的一行，返回 `MapEntry`。
///
/// # 格式
///
/// ```text
/// address           perms offset  dev   inode   pathname
/// 00400000-00452000 r-xp 00000000 08:02 173521 /usr/bin/bash
/// ```
///
/// # 参数
///
/// - `line`: maps 文件中的一行
///
/// # 返回值
///
/// 成功时返回 `Some(MapEntry)`，解析失败时返回 `None`。
fn parse_map_line(line: &str) -> Option<MapEntry> {
    // 分割行为多个部分
    let parts: Vec<&str> = line.split_whitespace().collect();

    // 至少需要 5 个部分：address, perms, offset, dev, inode
    if parts.len() < 5 {
        return None;
    }

    // 解析地址范围 (格式: start-end)
    let addr_parts: Vec<&str> = parts[0].split('-').collect();
    if addr_parts.len() != 2 {
        return None;
    }

    let address_start = u64::from_str_radix(addr_parts[0], 16).ok()?;
    let address_end = u64::from_str_radix(addr_parts[1], 16).ok()?;

    // 解析权限字符串
    let perms = parts[1].to_string();

    // 解析偏移量（十六进制）
    let offset = u64::from_str_radix(parts[2], 16).ok()?;

    // 解析设备号
    let dev = parts[3].to_string();

    // 解析 inode
    let inode = parts[4].parse().ok()?;

    // 解析路径名（可能包含空格，也可能不存在）
    let pathname = if parts.len() > 5 {
        // 将剩余部分用空格连接（处理路径名中包含空格的情况）
        parts[5..].join(" ")
    } else {
        // 没有路径名
        String::new()
    };

    Some(MapEntry {
        address_start,
        address_end,
        perms,
        offset,
        dev,
        inode,
        pathname,
    })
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
    let path = format!("/proc/{}/smaps", pid);
    let content = fs::read_to_string(&path)?;

    let mut entries = Vec::new();
    let mut lines = content.lines().peekable();

    while let Some(line) = lines.next() {
        // 尝试解析为 map 行
        if let Some(map) = parse_map_line(line) {
            // 创建一个新的 SmapsEntry，初始化所有字段为 0
            let mut entry = SmapsEntry {
                map,
                size: 0,
                rss: 0,
                pss: 0,
                pss_dirty: 0,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 0,
                referenced: 0,
                anonymous: 0,
                ksm: 0,
                lazy_free: 0,
                shmem_pmd_mapped: 0,
                file_pmd_mapped: 0,
                shared_hugetlb: 0,
                private_hugetlb: 0,
                swap: 0,
                swap_pss: 0,
                kernel_page_size: 0,
                mmu_page_size: 0,
                locked: 0,
                thp_eligible: 0,
                vm_flags: String::new(),
            };

            // 解析后续的统计信息行
            while let Some(&next_line) = lines.peek() {
                // 如果下一行是新的 map 行（包含地址范围），则停止
                if next_line.contains('-')
                    && next_line
                        .split_whitespace()
                        .next()
                        .map(|s| s.contains('-'))
                        .unwrap_or(false)
                {
                    break;
                }

                // 解析统计信息行
                // VmFlags 是特殊的，它的值是字符串而不是数字
                if next_line.trim().starts_with("VmFlags:") {
                    if let Some(colon_pos) = next_line.find(':') {
                        entry.vm_flags = next_line[colon_pos + 1..].trim().to_string();
                    }
                } else if let Some((key, value)) = parse_smaps_field(next_line) {
                    match key {
                        "Size" => entry.size = value,
                        "Rss" => entry.rss = value,
                        "Pss" => entry.pss = value,
                        "Pss_Dirty" => entry.pss_dirty = value,
                        "Shared_Clean" => entry.shared_clean = value,
                        "Shared_Dirty" => entry.shared_dirty = value,
                        "Private_Clean" => entry.private_clean = value,
                        "Private_Dirty" => entry.private_dirty = value,
                        "Referenced" => entry.referenced = value,
                        "Anonymous" => entry.anonymous = value,
                        "KSM" => entry.ksm = value,
                        "LazyFree" => entry.lazy_free = value,
                        "ShmemPmdMapped" => entry.shmem_pmd_mapped = value,
                        "FilePmdMapped" => entry.file_pmd_mapped = value,
                        "Shared_Hugetlb" => entry.shared_hugetlb = value,
                        "Private_Hugetlb" => entry.private_hugetlb = value,
                        "Swap" => entry.swap = value,
                        "SwapPss" => entry.swap_pss = value,
                        "KernelPageSize" => entry.kernel_page_size = value,
                        "MMUPageSize" => entry.mmu_page_size = value,
                        "Locked" => entry.locked = value,
                        "THPeligible" => entry.thp_eligible = value,
                        _ => {} // 忽略未知字段
                    }
                }

                lines.next(); // 消费这一行
            }

            entries.push(entry);
        }
    }

    Ok(entries)
}

/// 解析 smaps 统计信息行
///
/// 解析格式如 "Size:                328 kB" 的行
///
/// # 参数
///
/// - `line`: smaps 文件中的统计信息行
///
/// # 返回值
///
/// 成功时返回 `Some((key, value))`，其中 value 是以 KB 为单位的数值。
/// 解析失败时返回 `None`。
fn parse_smaps_field(line: &str) -> Option<(&str, u64)> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }

    // 分割为键和值部分
    let parts: Vec<&str> = line.split(':').collect();
    if parts.len() != 2 {
        return None;
    }

    let key = parts[0].trim();
    let value_str = parts[1].trim();

    // 解析数值（可能包含单位，如 "328 kB"）
    let value_parts: Vec<&str> = value_str.split_whitespace().collect();
    if value_parts.is_empty() {
        return None;
    }

    // 解析数值部分
    let value = value_parts[0].parse::<u64>().ok()?;

    Some((key, value))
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
            pss_dirty: 0,
            shared_clean: 0,
            shared_dirty: 0,
            private_clean: 296,
            private_dirty: 0,
            referenced: 296,
            anonymous: 0,
            ksm: 0,
            lazy_free: 0,
            shmem_pmd_mapped: 0,
            file_pmd_mapped: 0,
            shared_hugetlb: 0,
            private_hugetlb: 0,
            swap: 0,
            swap_pss: 0,
            kernel_page_size: 4,
            mmu_page_size: 4,
            locked: 0,
            thp_eligible: 0,
            vm_flags: String::new(),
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

    // Task 0.2 新增测试

    #[test]
    fn test_parse_map_line_standard() {
        let line = "00400000-00452000 r-xp 00000000 08:02 173521 /usr/bin/bash";
        let entry = parse_map_line(line).expect("Failed to parse standard map line");

        assert_eq!(entry.address_start, 0x00400000);
        assert_eq!(entry.address_end, 0x00452000);
        assert_eq!(entry.perms, "r-xp");
        assert_eq!(entry.offset, 0x00000000);
        assert_eq!(entry.dev, "08:02");
        assert_eq!(entry.inode, 173521);
        assert_eq!(entry.pathname, "/usr/bin/bash");
    }

    #[test]
    fn test_parse_map_line_no_pathname() {
        let line = "7ffff7dd7000-7ffff7dfc000 r--p 00000000 00:00 0";
        let entry = parse_map_line(line).expect("Failed to parse map line without pathname");

        assert_eq!(entry.address_start, 0x7ffff7dd7000);
        assert_eq!(entry.address_end, 0x7ffff7dfc000);
        assert_eq!(entry.perms, "r--p");
        assert_eq!(entry.offset, 0x00000000);
        assert_eq!(entry.dev, "00:00");
        assert_eq!(entry.inode, 0);
        assert_eq!(entry.pathname, "");
    }

    #[test]
    fn test_parse_map_line_with_spaces() {
        let line = "7ffff7dd7000-7ffff7dfc000 r--p 00000000 08:02 12345 /path/with spaces/file.so";
        let entry = parse_map_line(line).expect("Failed to parse map line with spaces in pathname");

        assert_eq!(entry.pathname, "/path/with spaces/file.so");
    }

    #[test]
    fn test_parse_map_line_special_markers() {
        // 测试 [heap]
        let line = "00602000-00623000 rw-p 00000000 00:00 0 [heap]";
        let entry = parse_map_line(line).expect("Failed to parse heap marker");
        assert_eq!(entry.pathname, "[heap]");

        // 测试 [stack]
        let line2 = "7ffffffde000-7ffffffff000 rw-p 00000000 00:00 0 [stack]";
        let entry2 = parse_map_line(line2).expect("Failed to parse stack marker");
        assert_eq!(entry2.pathname, "[stack]");

        // 测试 [vdso]
        let line3 = "7ffff7ffa000-7ffff7ffc000 r-xp 00000000 00:00 0 [vdso]";
        let entry3 = parse_map_line(line3).expect("Failed to parse vdso marker");
        assert_eq!(entry3.pathname, "[vdso]");
    }

    #[test]
    fn test_parse_map_line_invalid() {
        // 测试无效格式
        assert!(parse_map_line("").is_none());
        assert!(parse_map_line("invalid line").is_none());
        assert!(parse_map_line("00400000 r-xp 00000000 08:02 173521").is_none());
        // 缺少 '-'
    }

    #[test]
    fn test_parse_map_line_different_perms() {
        // 测试不同的权限组合
        let test_cases = vec![
            ("00400000-00401000 r--p 00000000 00:00 0", "r--p"),
            ("00400000-00401000 rw-p 00000000 00:00 0", "rw-p"),
            ("00400000-00401000 r-xp 00000000 00:00 0", "r-xp"),
            ("00400000-00401000 rwxp 00000000 00:00 0", "rwxp"),
            ("00400000-00401000 ---p 00000000 00:00 0", "---p"),
            ("00400000-00401000 rw-s 00000000 00:00 0", "rw-s"), // 共享映射
        ];

        for (line, expected_perms) in test_cases {
            let entry = parse_map_line(line).expect(&format!("Failed to parse: {}", line));
            assert_eq!(entry.perms, expected_perms);
        }
    }

    #[test]
    fn test_read_maps_self() {
        // 测试读取当前进程的内存映射
        let pid = std::process::id() as i32;
        let maps = read_maps(pid).expect("Failed to read self maps");

        // 当前进程应该至少有一些内存映射
        assert!(
            !maps.is_empty(),
            "Process should have at least one memory mapping"
        );

        // 验证地址范围的合理性
        for entry in &maps {
            assert!(
                entry.address_start < entry.address_end,
                "Start address should be less than end address"
            );
            assert!(!entry.perms.is_empty(), "Permissions should not be empty");
        }
    }

    #[test]
    fn test_read_maps_nonexistent_process() {
        // 测试读取不存在的进程
        let result = read_maps(999999);
        assert!(result.is_err(), "Should fail for nonexistent process");
    }

    // Task 0.3 新增测试

    #[test]
    fn test_parse_smaps_field_standard() {
        let line = "Size:                328 kB";
        let result = parse_smaps_field(line);
        assert_eq!(result, Some(("Size", 328)));

        let line2 = "Rss:                 296 kB";
        let result2 = parse_smaps_field(line2);
        assert_eq!(result2, Some(("Rss", 296)));
    }

    #[test]
    fn test_parse_smaps_field_no_unit() {
        let line = "Size:                328";
        let result = parse_smaps_field(line);
        assert_eq!(result, Some(("Size", 328)));
    }

    #[test]
    fn test_parse_smaps_field_underscore_key() {
        let line = "Shared_Clean:          0 kB";
        let result = parse_smaps_field(line);
        assert_eq!(result, Some(("Shared_Clean", 0)));

        let line2 = "Private_Dirty:       100 kB";
        let result2 = parse_smaps_field(line2);
        assert_eq!(result2, Some(("Private_Dirty", 100)));
    }

    #[test]
    fn test_parse_smaps_field_invalid() {
        assert!(parse_smaps_field("").is_none());
        assert!(parse_smaps_field("invalid line").is_none());
        assert!(parse_smaps_field("NoColon 123").is_none());
        assert!(parse_smaps_field("Key: not_a_number kB").is_none());
    }

    #[test]
    fn test_read_smaps_self() {
        // 测试读取当前进程的 smaps
        let pid = std::process::id() as i32;
        let smaps = read_smaps(pid).expect("Failed to read self smaps");

        // 当前进程应该至少有一些内存映射
        assert!(
            !smaps.is_empty(),
            "Process should have at least one smaps entry"
        );

        // 验证数据的合理性
        for entry in &smaps {
            // 地址范围应该有效
            assert!(entry.map.address_start < entry.map.address_end);

            // Size 应该大于 0（映射区域大小）
            assert!(entry.size > 0, "Size should be greater than 0");

            // RSS 不应该超过 Size
            assert!(entry.rss <= entry.size, "RSS should not exceed Size");

            // PSS 不应该超过 RSS
            if entry.pss > 0 {
                assert!(entry.pss <= entry.rss, "PSS should not exceed RSS");
            }
        }
    }

    #[test]
    fn test_read_smaps_nonexistent_process() {
        // 测试读取不存在的进程
        let result = read_smaps(999999);
        assert!(result.is_err(), "Should fail for nonexistent process");
    }

    #[test]
    fn test_smaps_entry_fields() {
        // 测试 SmapsEntry 的所有字段都能正确设置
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
            map,
            size: 328,
            rss: 296,
            pss: 296,
            pss_dirty: 0,
            shared_clean: 0,
            shared_dirty: 0,
            private_clean: 296,
            private_dirty: 0,
            referenced: 296,
            anonymous: 0,
            ksm: 0,
            lazy_free: 0,
            shmem_pmd_mapped: 0,
            file_pmd_mapped: 0,
            shared_hugetlb: 0,
            private_hugetlb: 0,
            swap: 0,
            swap_pss: 0,
            kernel_page_size: 4,
            mmu_page_size: 4,
            locked: 0,
            thp_eligible: 0,
            vm_flags: String::new(),
        };

        // 验证所有字段
        assert_eq!(entry.size, 328);
        assert_eq!(entry.rss, 296);
        assert_eq!(entry.pss, 296);
        assert_eq!(entry.shared_clean, 0);
        assert_eq!(entry.shared_dirty, 0);
        assert_eq!(entry.private_clean, 296);
        assert_eq!(entry.private_dirty, 0);
        assert_eq!(entry.referenced, 296);
        assert_eq!(entry.anonymous, 0);
        assert_eq!(entry.swap, 0);
        assert_eq!(entry.kernel_page_size, 4);
        assert_eq!(entry.mmu_page_size, 4);
        assert_eq!(entry.locked, 0);
    }

    #[test]
    fn test_parse_smaps_entry() {
        // 模拟一个完整的 smaps 条目（map 行 + 统计信息行）
        let smaps_content = r#"00400000-00452000 r-xp 00000000 08:02 173521 /usr/bin/bash
Size:                328 kB
Rss:                 296 kB
Pss:                 296 kB
Shared_Clean:          0 kB
Shared_Dirty:          0 kB
Private_Clean:       296 kB
Private_Dirty:         0 kB
Referenced:          296 kB
Anonymous:             0 kB
Swap:                  0 kB
KernelPageSize:        4 kB
MMUPageSize:           4 kB
Locked:                0 kB
00452000-00473000 rw-p 00051000 08:02 173521 /usr/bin/bash
Size:                132 kB
Rss:                  28 kB
"#;

        // 写入临时文件
        use std::io::Write;
        let temp_path = "/tmp/test_smaps_entry.txt";
        let mut file = std::fs::File::create(temp_path).unwrap();
        file.write_all(smaps_content.as_bytes()).unwrap();
        drop(file);

        // 手动解析（模拟 read_smaps 的逻辑）
        let content = std::fs::read_to_string(temp_path).unwrap();
        let mut entries = Vec::new();
        let mut lines = content.lines().peekable();

        while let Some(line) = lines.next() {
            if let Some(map) = parse_map_line(line) {
                let mut entry = SmapsEntry {
                    map,
                    size: 0,
                    rss: 0,
                    pss: 0,
                    pss_dirty: 0,
                    shared_clean: 0,
                    shared_dirty: 0,
                    private_clean: 0,
                    private_dirty: 0,
                    referenced: 0,
                    anonymous: 0,
                    ksm: 0,
                    lazy_free: 0,
                    shmem_pmd_mapped: 0,
                    file_pmd_mapped: 0,
                    shared_hugetlb: 0,
                    private_hugetlb: 0,
                    swap: 0,
                    swap_pss: 0,
                    kernel_page_size: 0,
                    mmu_page_size: 0,
                    locked: 0,
                    thp_eligible: 0,
                    vm_flags: String::new(),
                };

                while let Some(&next_line) = lines.peek() {
                    if next_line.contains('-')
                        && next_line
                            .split_whitespace()
                            .next()
                            .map(|s| s.contains('-'))
                            .unwrap_or(false)
                    {
                        break;
                    }

                    if let Some((key, value)) = parse_smaps_field(next_line) {
                        match key {
                            "Size" => entry.size = value,
                            "Rss" => entry.rss = value,
                            "Pss" => entry.pss = value,
                            "Shared_Clean" => entry.shared_clean = value,
                            "Shared_Dirty" => entry.shared_dirty = value,
                            "Private_Clean" => entry.private_clean = value,
                            "Private_Dirty" => entry.private_dirty = value,
                            "Referenced" => entry.referenced = value,
                            "Anonymous" => entry.anonymous = value,
                            "Swap" => entry.swap = value,
                            "KernelPageSize" => entry.kernel_page_size = value,
                            "MMUPageSize" => entry.mmu_page_size = value,
                            "Locked" => entry.locked = value,
                            _ => {}
                        }
                    }

                    lines.next();
                }

                entries.push(entry);
            }
        }

        // 验证解析结果
        assert_eq!(entries.len(), 2);

        // 验证第一个条目
        let entry1 = &entries[0];
        assert_eq!(entry1.map.address_start, 0x00400000);
        assert_eq!(entry1.map.address_end, 0x00452000);
        assert_eq!(entry1.map.perms, "r-xp");
        assert_eq!(entry1.map.pathname, "/usr/bin/bash");
        assert_eq!(entry1.size, 328);
        assert_eq!(entry1.rss, 296);
        assert_eq!(entry1.pss, 296);
        assert_eq!(entry1.private_clean, 296);
        assert_eq!(entry1.kernel_page_size, 4);

        // 验证第二个条目
        let entry2 = &entries[1];
        assert_eq!(entry2.map.address_start, 0x00452000);
        assert_eq!(entry2.size, 132);
        assert_eq!(entry2.rss, 28);

        // 清理临时文件
        std::fs::remove_file(temp_path).ok();
    }

    #[test]
    fn test_smaps_missing_fields() {
        // 测试缺失某些字段的 smaps 条目
        let smaps_content = r#"00400000-00452000 r-xp 00000000 08:02 173521 /usr/bin/bash
Size:                328 kB
Rss:                 296 kB
Private_Clean:       296 kB
"#;

        // 写入临时文件
        use std::io::Write;
        let temp_path = "/tmp/test_smaps_missing.txt";
        let mut file = std::fs::File::create(temp_path).unwrap();
        file.write_all(smaps_content.as_bytes()).unwrap();
        drop(file);

        // 手动解析
        let content = std::fs::read_to_string(temp_path).unwrap();
        let mut lines = content.lines().peekable();

        let mut entry: Option<SmapsEntry> = None;

        while let Some(line) = lines.next() {
            if let Some(map) = parse_map_line(line) {
                let mut smaps_entry = SmapsEntry {
                    map,
                    size: 0,
                    rss: 0,
                    pss: 0,
                    pss_dirty: 0,
                    shared_clean: 0,
                    shared_dirty: 0,
                    private_clean: 0,
                    private_dirty: 0,
                    referenced: 0,
                    anonymous: 0,
                    ksm: 0,
                    lazy_free: 0,
                    shmem_pmd_mapped: 0,
                    file_pmd_mapped: 0,
                    shared_hugetlb: 0,
                    private_hugetlb: 0,
                    swap: 0,
                    swap_pss: 0,
                    kernel_page_size: 0,
                    mmu_page_size: 0,
                    locked: 0,
                    thp_eligible: 0,
                    vm_flags: String::new(),
                };

                while let Some(&next_line) = lines.peek() {
                    if next_line.contains('-')
                        && next_line
                            .split_whitespace()
                            .next()
                            .map(|s| s.contains('-'))
                            .unwrap_or(false)
                    {
                        break;
                    }

                    if let Some((key, value)) = parse_smaps_field(next_line) {
                        match key {
                            "Size" => smaps_entry.size = value,
                            "Rss" => smaps_entry.rss = value,
                            "Pss" => smaps_entry.pss = value,
                            "Shared_Clean" => smaps_entry.shared_clean = value,
                            "Shared_Dirty" => smaps_entry.shared_dirty = value,
                            "Private_Clean" => smaps_entry.private_clean = value,
                            "Private_Dirty" => smaps_entry.private_dirty = value,
                            "Referenced" => smaps_entry.referenced = value,
                            "Anonymous" => smaps_entry.anonymous = value,
                            "Swap" => smaps_entry.swap = value,
                            "KernelPageSize" => smaps_entry.kernel_page_size = value,
                            "MMUPageSize" => smaps_entry.mmu_page_size = value,
                            "Locked" => smaps_entry.locked = value,
                            _ => {}
                        }
                    }

                    lines.next();
                }

                entry = Some(smaps_entry);
                break;
            }
        }

        // 验证解析结果
        let entry = entry.expect("Should parse entry");

        // 验证已提供的字段
        assert_eq!(entry.size, 328);
        assert_eq!(entry.rss, 296);
        assert_eq!(entry.private_clean, 296);

        // 验证缺失的字段默认为 0
        assert_eq!(entry.pss, 0);
        assert_eq!(entry.shared_clean, 0);
        assert_eq!(entry.shared_dirty, 0);
        assert_eq!(entry.private_dirty, 0);
        assert_eq!(entry.referenced, 0);
        assert_eq!(entry.anonymous, 0);
        assert_eq!(entry.swap, 0);
        assert_eq!(entry.kernel_page_size, 0);
        assert_eq!(entry.mmu_page_size, 0);
        assert_eq!(entry.locked, 0);

        // 清理临时文件
        std::fs::remove_file(temp_path).ok();
    }
}
