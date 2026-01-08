//! 数据采集模块
//!
//! 本模块负责从 `/proc/[pid]/maps` 和 `/proc/[pid]/smaps` 文件中采集进程的内存映射数据。
//!
//! # 功能
//!
//! - 根据显示格式选择合适的数据源（maps 或 smaps）
//! - 将 libproc 的数据结构转换为 pmap 的 MemoryMapping 类型
//! - 提供地址范围过滤功能
//!
//! # 示例
//!
//! ```no_run
//! use pmap::collector::Collector;
//! use pmap::types::{DisplayFormat, AddressRange};
//!
//! // 采集默认格式的内存映射数据
//! let mappings = Collector::collect(1234, DisplayFormat::Default)?;
//!
//! // 采集扩展格式的内存映射数据（使用 smaps）
//! let mappings = Collector::collect(1234, DisplayFormat::Extended)?;
//!
//! // 过滤地址范围
//! let range = AddressRange::new(0x400000, Some(0x500000));
//! let filtered = Collector::filter(mappings, Some(&range));
//! # Ok::<(), pmap::error::PmapError>(())
//! ```

use crate::error::{PmapError, Result};
use crate::types::{AddressRange, DisplayFormat, MemoryMapping, RcConfig};

/// 内存映射数据采集器
///
/// 提供从 `/proc` 文件系统采集进程内存映射数据的功能。
///
/// # 数据源选择
///
/// - `Default` 和 `Device` 格式：使用 `/proc/[pid]/maps`（基本信息）
/// - `Extended`、`Detailed` 和 `Everything` 格式：使用 `/proc/[pid]/smaps`（详细信息）
pub struct Collector;

impl Collector {
    /// 采集进程的内存映射数据
    ///
    /// 根据显示格式选择合适的数据源，并将数据转换为 `MemoryMapping` 类型。
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    /// - `format`: 显示格式，决定使用哪个数据源
    ///
    /// # 返回值
    ///
    /// - `Ok(Vec<MemoryMapping>)`: 成功采集的内存映射列表
    /// - `Err(PmapError)`: 采集失败
    ///
    /// # 数据源选择
    ///
    /// - `Default` 或 `Device` 格式：使用 `/proc/[pid]/maps`
    /// - `Extended`、`Detailed` 或 `Everything` 格式：使用 `/proc/[pid]/smaps`
    ///
    /// # 错误
    ///
    /// - `PmapError::ProcessNotFound`: 进程不存在
    /// - `PmapError::PermissionDenied`: 权限不足
    /// - `PmapError::Io`: I/O 错误
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use pmap::collector::Collector;
    /// use pmap::types::DisplayFormat;
    ///
    /// // 采集默认格式的数据
    /// let mappings = Collector::collect(1234, DisplayFormat::Default)?;
    /// println!("Found {} mappings", mappings.len());
    ///
    /// // 采集扩展格式的数据（包含 RSS、PSS 等）
    /// let mappings = Collector::collect(1234, DisplayFormat::Extended)?;
    /// for m in &mappings {
    ///     println!("{:x}-{:x} RSS: {} KB", m.address_start, m.address_end, m.rss);
    /// }
    /// # Ok::<(), pmap::error::PmapError>(())
    /// ```
    pub fn collect(pid: i32, format: DisplayFormat) -> Result<Vec<MemoryMapping>> {
        // 根据显示格式选择数据源
        let need_smaps = matches!(
            format,
            DisplayFormat::Extended | DisplayFormat::Detailed | DisplayFormat::Everything
        );

        if need_smaps {
            Self::collect_from_smaps(pid)
        } else {
            Self::collect_from_maps(pid)
        }
    }

    /// 从 `/proc/[pid]/maps` 采集基本内存映射数据
    ///
    /// 用于 `Default` 和 `Device` 格式，只包含基本的映射信息。
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(Vec<MemoryMapping>)`: 成功采集的内存映射列表
    /// - `Err(PmapError)`: 采集失败
    fn collect_from_maps(pid: i32) -> Result<Vec<MemoryMapping>> {
        let map_entries = libproc::maps::read_maps(pid).map_err(|e| {
            let msg = e.to_string();
            if msg.contains("No such file") || msg.contains("No such process") {
                PmapError::ProcessNotFound(pid)
            } else if msg.contains("Permission denied") {
                PmapError::PermissionDenied(format!("cannot access /proc/{}/maps", pid))
            } else {
                PmapError::Io(std::io::Error::other(format!("cannot read maps: {}", msg)))
            }
        })?;

        // 转换为 MemoryMapping（只有基本信息，其他字段为 0）
        Ok(map_entries
            .into_iter()
            .map(|entry| {
                let size = (entry.address_end - entry.address_start) / 1024;
                MemoryMapping {
                    address_start: entry.address_start,
                    address_end: entry.address_end,
                    perms: entry.perms,
                    offset: entry.offset,
                    dev: entry.dev,
                    inode: entry.inode,
                    pathname: entry.pathname,
                    size,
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
                }
            })
            .collect())
    }

    /// 从 `/proc/[pid]/smaps` 采集详细内存映射数据
    ///
    /// 用于 `Extended`、`Detailed` 和 `Everything` 格式，包含详细的内存统计信息。
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(Vec<MemoryMapping>)`: 成功采集的内存映射列表
    /// - `Err(PmapError)`: 采集失败
    fn collect_from_smaps(pid: i32) -> Result<Vec<MemoryMapping>> {
        let smaps_entries = libproc::maps::read_smaps(pid).map_err(|e| {
            let msg = e.to_string();
            if msg.contains("No such file") || msg.contains("No such process") {
                PmapError::ProcessNotFound(pid)
            } else if msg.contains("Permission denied") {
                PmapError::PermissionDenied(format!("cannot access /proc/{}/smaps", pid))
            } else {
                PmapError::Io(std::io::Error::other(format!("cannot read smaps: {}", msg)))
            }
        })?;

        // 转换为 MemoryMapping
        Ok(smaps_entries
            .into_iter()
            .map(|entry| MemoryMapping {
                address_start: entry.map.address_start,
                address_end: entry.map.address_end,
                perms: entry.map.perms,
                offset: entry.map.offset,
                dev: entry.map.dev,
                inode: entry.map.inode,
                pathname: entry.map.pathname,
                size: entry.size,
                rss: entry.rss,
                pss: entry.pss,
                pss_dirty: entry.pss_dirty,
                shared_clean: entry.shared_clean,
                shared_dirty: entry.shared_dirty,
                private_clean: entry.private_clean,
                private_dirty: entry.private_dirty,
                referenced: entry.referenced,
                anonymous: entry.anonymous,
                ksm: entry.ksm,
                lazy_free: entry.lazy_free,
                shmem_pmd_mapped: entry.shmem_pmd_mapped,
                file_pmd_mapped: entry.file_pmd_mapped,
                shared_hugetlb: entry.shared_hugetlb,
                private_hugetlb: entry.private_hugetlb,
                swap: entry.swap,
                swap_pss: entry.swap_pss,
                kernel_page_size: entry.kernel_page_size,
                mmu_page_size: entry.mmu_page_size,
                locked: entry.locked,
                thp_eligible: entry.thp_eligible,
                vm_flags: entry.vm_flags,
            })
            .collect())
    }

    /// 过滤内存映射
    ///
    /// 根据地址范围过滤内存映射列表，只保留起始地址在范围内的映射。
    ///
    /// # 参数
    ///
    /// - `mappings`: 要过滤的内存映射列表
    /// - `range`: 地址范围过滤器（可选）
    ///
    /// # 返回值
    ///
    /// 过滤后的内存映射列表
    ///
    /// # 过滤规则
    ///
    /// - 如果 `range` 为 `None`，返回所有映射
    /// - 如果 `range` 为 `Some`，只返回起始地址在范围内的映射
    /// - 使用 `AddressRange::contains()` 方法判断地址是否在范围内
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use pmap::collector::Collector;
    /// use pmap::types::{DisplayFormat, AddressRange};
    ///
    /// let mappings = Collector::collect(1234, DisplayFormat::Default)?;
    ///
    /// // 不过滤
    /// let all = Collector::filter(mappings.clone(), None);
    /// assert_eq!(all.len(), mappings.len());
    ///
    /// // 过滤地址范围
    /// let range = AddressRange::new(0x400000, Some(0x500000));
    /// let filtered = Collector::filter(mappings, Some(&range));
    /// # Ok::<(), pmap::error::PmapError>(())
    /// ```
    pub fn filter(
        mappings: Vec<MemoryMapping>,
        range: Option<&AddressRange>,
    ) -> Vec<MemoryMapping> {
        match range {
            Some(range) => {
                // 应用地址范围过滤
                mappings
                    .into_iter()
                    .filter(|mapping| range.contains(mapping.address_start))
                    .collect()
            }
            None => {
                // 没有配置范围，返回所有映射
                mappings
            }
        }
    }

    /// 检查是否需要使用 smaps 数据源
    ///
    /// # 参数
    ///
    /// - `format`: 显示格式
    ///
    /// # 返回值
    ///
    /// 如果需要使用 smaps 返回 `true`，否则返回 `false`
    pub fn needs_smaps(format: DisplayFormat) -> bool {
        matches!(
            format,
            DisplayFormat::Extended | DisplayFormat::Detailed | DisplayFormat::Everything
        )
    }

    /// 根据 RcConfig 采集进程的内存映射数据
    ///
    /// 根据 RcConfig 中启用的字段选择合适的数据源，并将数据转换为 `MemoryMapping` 类型。
    /// 如果启用的字段中有任何一个需要 smaps 数据，则使用 `/proc/[pid]/smaps`；
    /// 否则使用 `/proc/[pid]/maps`。
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    /// - `rc_config`: RC 配置，包含启用的字段列表
    ///
    /// # 返回值
    ///
    /// - `Ok(Vec<MemoryMapping>)`: 成功采集的内存映射列表
    /// - `Err(PmapError)`: 采集失败
    ///
    /// # 数据源选择
    ///
    /// - 如果 `rc_config.needs_smaps()` 返回 `true`：使用 `/proc/[pid]/smaps`
    /// - 否则：使用 `/proc/[pid]/maps`
    ///
    /// # 错误
    ///
    /// - `PmapError::ProcessNotFound`: 进程不存在
    /// - `PmapError::PermissionDenied`: 权限不足
    /// - `PmapError::Io`: I/O 错误
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use pmap::collector::Collector;
    /// use pmap::types::{RcConfig, RcField};
    ///
    /// // 只有 maps 字段，使用 maps 数据源
    /// let rc_config = RcConfig {
    ///     enabled_fields: vec![RcField::Perm, RcField::Size, RcField::Mapping],
    ///     show_path: false,
    /// };
    /// let mappings = Collector::collect_with_rc_config(1234, &rc_config)?;
    ///
    /// // 包含 smaps 字段，使用 smaps 数据源
    /// let rc_config = RcConfig {
    ///     enabled_fields: vec![RcField::Perm, RcField::Rss, RcField::Mapping],
    ///     show_path: false,
    /// };
    /// let mappings = Collector::collect_with_rc_config(1234, &rc_config)?;
    /// # Ok::<(), pmap::error::PmapError>(())
    /// ```
    pub fn collect_with_rc_config(pid: i32, rc_config: &RcConfig) -> Result<Vec<MemoryMapping>> {
        if rc_config.needs_smaps() {
            Self::collect_from_smaps(pid)
        } else {
            Self::collect_from_maps(pid)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== needs_smaps() 测试 ====================

    #[test]
    fn test_needs_smaps_default() {
        assert!(!Collector::needs_smaps(DisplayFormat::Default));
    }

    #[test]
    fn test_needs_smaps_device() {
        assert!(!Collector::needs_smaps(DisplayFormat::Device));
    }

    #[test]
    fn test_needs_smaps_extended() {
        assert!(Collector::needs_smaps(DisplayFormat::Extended));
    }

    #[test]
    fn test_needs_smaps_detailed() {
        assert!(Collector::needs_smaps(DisplayFormat::Detailed));
    }

    #[test]
    fn test_needs_smaps_everything() {
        assert!(Collector::needs_smaps(DisplayFormat::Everything));
    }

    // ==================== collect() 测试 ====================

    #[test]
    fn test_collect_self_default() {
        let pid = std::process::id() as i32;
        let result = Collector::collect(pid, DisplayFormat::Default);

        assert!(result.is_ok());
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());

        // 验证基本属性
        for mapping in &mappings {
            assert!(mapping.address_end > mapping.address_start);
            assert!(!mapping.perms.is_empty());
        }
    }

    #[test]
    fn test_collect_self_extended() {
        let pid = std::process::id() as i32;
        let result = Collector::collect(pid, DisplayFormat::Extended);

        assert!(result.is_ok());
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());

        // 扩展格式应该包含 smaps 数据
        for mapping in &mappings {
            assert!(mapping.address_end > mapping.address_start);
            // size 应该大于 0
            assert!(mapping.size > 0);
        }
    }

    #[test]
    fn test_collect_self_detailed() {
        let pid = std::process::id() as i32;
        let result = Collector::collect(pid, DisplayFormat::Detailed);

        assert!(result.is_ok());
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());
    }

    #[test]
    fn test_collect_self_everything() {
        let pid = std::process::id() as i32;
        let result = Collector::collect(pid, DisplayFormat::Everything);

        assert!(result.is_ok());
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());
    }

    #[test]
    fn test_collect_self_device() {
        let pid = std::process::id() as i32;
        let result = Collector::collect(pid, DisplayFormat::Device);

        assert!(result.is_ok());
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());

        // Device 格式使用 maps，所以详细字段应该为 0
        for mapping in &mappings {
            assert_eq!(mapping.rss, 0);
            assert_eq!(mapping.pss, 0);
        }
    }

    #[test]
    fn test_collect_nonexistent_process() {
        // 使用一个不太可能存在的 PID
        let result = Collector::collect(999999, DisplayFormat::Default);

        assert!(result.is_err());
        let err = result.unwrap_err();
        // 应该是进程不存在错误
        assert!(err.is_process_not_found() || err.is_io_error());
    }

    // ==================== filter() 测试 ====================

    fn create_test_mappings() -> Vec<MemoryMapping> {
        vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x450000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12345,
                pathname: "/bin/test".to_string(),
                size: 320,
                rss: 320,
                pss: 320,
                pss_dirty: 0,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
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
            },
            MemoryMapping {
                address_start: 0x500000,
                address_end: 0x550000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12346,
                pathname: "/bin/test".to_string(),
                size: 320,
                rss: 320,
                pss: 320,
                pss_dirty: 0,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 320,
                referenced: 320,
                anonymous: 320,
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
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x700000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "00:00".to_string(),
                inode: 0,
                pathname: "[heap]".to_string(),
                size: 1024,
                rss: 512,
                pss: 512,
                pss_dirty: 0,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 512,
                referenced: 512,
                anonymous: 512,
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
            },
        ]
    }

    #[test]
    fn test_filter_no_range() {
        let mappings = create_test_mappings();
        let filtered = Collector::filter(mappings.clone(), None);

        // 没有范围过滤，应该返回所有映射
        assert_eq!(filtered.len(), 3);
    }

    #[test]
    fn test_filter_with_range_single_match() {
        let mappings = create_test_mappings();
        let range = AddressRange::new(0x400000, Some(0x450000));
        let filtered = Collector::filter(mappings, Some(&range));

        // 只有第一个映射在范围内
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].address_start, 0x400000);
    }

    #[test]
    fn test_filter_with_range_multiple_matches() {
        let mappings = create_test_mappings();
        let range = AddressRange::new(0x400000, Some(0x550000));
        let filtered = Collector::filter(mappings, Some(&range));

        // 前两个映射在范围内
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].address_start, 0x400000);
        assert_eq!(filtered[1].address_start, 0x500000);
    }

    #[test]
    fn test_filter_with_range_no_upper_bound() {
        let mappings = create_test_mappings();
        let range = AddressRange::new(0x500000, None);
        let filtered = Collector::filter(mappings, Some(&range));

        // 后两个映射在范围内（>= 0x500000）
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].address_start, 0x500000);
        assert_eq!(filtered[1].address_start, 0x600000);
    }

    #[test]
    fn test_filter_with_range_no_matches() {
        let mappings = create_test_mappings();
        let range = AddressRange::new(0x800000, Some(0x900000));
        let filtered = Collector::filter(mappings, Some(&range));

        // 没有映射在范围内
        assert_eq!(filtered.len(), 0);
    }

    #[test]
    fn test_filter_empty_mappings() {
        let mappings: Vec<MemoryMapping> = vec![];
        let range = AddressRange::new(0x400000, Some(0x500000));
        let filtered = Collector::filter(mappings, Some(&range));

        assert_eq!(filtered.len(), 0);
    }

    // ==================== collect_with_rc_config() 测试 ====================

    #[test]
    fn test_collect_with_rc_config_maps_only() {
        use crate::types::RcField;

        let pid = std::process::id() as i32;
        let rc_config = crate::types::RcConfig {
            enabled_fields: vec![RcField::Perm, RcField::Size, RcField::Mapping],
            show_path: false,
        };

        let result = Collector::collect_with_rc_config(pid, &rc_config);
        assert!(result.is_ok());
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());

        // maps 数据源不包含 smaps 字段，所以 rss/pss 应该为 0
        for mapping in &mappings {
            assert_eq!(mapping.rss, 0);
            assert_eq!(mapping.pss, 0);
        }
    }

    #[test]
    fn test_collect_with_rc_config_smaps_fields() {
        use crate::types::RcField;

        let pid = std::process::id() as i32;
        let rc_config = crate::types::RcConfig {
            enabled_fields: vec![RcField::Perm, RcField::Rss, RcField::Pss, RcField::Mapping],
            show_path: false,
        };

        let result = Collector::collect_with_rc_config(pid, &rc_config);
        assert!(result.is_ok());
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());

        // smaps 数据源包含 smaps 字段，size 应该大于 0
        for mapping in &mappings {
            assert!(mapping.size > 0);
        }
    }

    #[test]
    fn test_collect_with_rc_config_empty_fields() {
        let pid = std::process::id() as i32;
        let rc_config = crate::types::RcConfig::default();

        // 空字段列表不需要 smaps，应该使用 maps
        let result = Collector::collect_with_rc_config(pid, &rc_config);
        assert!(result.is_ok());
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());

        // maps 数据源不包含 smaps 字段
        for mapping in &mappings {
            assert_eq!(mapping.rss, 0);
            assert_eq!(mapping.pss, 0);
        }
    }

    #[test]
    fn test_collect_with_rc_config_nonexistent_process() {
        use crate::types::RcField;

        let rc_config = crate::types::RcConfig {
            enabled_fields: vec![RcField::Perm, RcField::Size],
            show_path: false,
        };

        // 使用一个不太可能存在的 PID
        let result = Collector::collect_with_rc_config(999999, &rc_config);
        assert!(result.is_err());
    }
}
