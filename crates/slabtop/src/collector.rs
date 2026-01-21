//! slabtop 数据采集模块
//!
//! 提供 slab 缓存数据的采集和摘要统计功能。
//!
//! # 示例
//!
//! ```rust,no_run
//! use slabtop::collector::SlabCollector;
//!
//! let collector = SlabCollector::new();
//! let slabs = collector.collect().expect("采集失败");
//! let summary = collector.calculate_summary(&slabs);
//! println!("总 slab 数: {}", summary.total_slabs);
//! ```

use libproc::slabinfo::{self, SlabInfo};

use crate::error::{Result, SlabtopError};
use crate::types::SlabSummary;

/// 页大小常量（字节）
const PAGE_SIZE: u64 = 4096;

/// Slab 数据采集器
///
/// 负责从 /proc/slabinfo 采集 slab 缓存数据，并计算摘要统计。
#[derive(Debug, Default)]
pub struct SlabCollector;

impl SlabCollector {
    /// 创建新的采集器
    ///
    /// # 示例
    ///
    /// ```rust
    /// use slabtop::collector::SlabCollector;
    ///
    /// let collector = SlabCollector::new();
    /// ```
    pub fn new() -> Self {
        Self
    }

    /// 采集 slab 信息
    ///
    /// 从 /proc/slabinfo 读取并解析 slab 缓存数据。
    ///
    /// # 返回值
    ///
    /// 成功时返回 SlabInfo 列表，失败时返回错误。
    ///
    /// # 错误
    ///
    /// - 如果 /proc/slabinfo 不存在或无法读取，返回 I/O 错误
    /// - 如果文件格式不符合预期，返回解析错误
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use slabtop::collector::SlabCollector;
    ///
    /// let collector = SlabCollector::new();
    /// match collector.collect() {
    ///     Ok(slabs) => println!("找到 {} 个 slab 缓存", slabs.len()),
    ///     Err(e) => eprintln!("错误: {}", e),
    /// }
    /// ```
    pub fn collect(&self) -> Result<Vec<SlabInfo>> {
        slabinfo::read_slabinfo().map_err(SlabtopError::from)
    }

    /// 计算摘要统计
    ///
    /// 根据 slab 列表计算汇总统计信息，包括：
    /// - 活跃/总 slab 数
    /// - 活跃/总对象数
    /// - 活跃/总大小
    /// - 最小/平均/最大对象大小
    ///
    /// # 参数
    ///
    /// * `slabs` - SlabInfo 列表
    ///
    /// # 返回值
    ///
    /// 包含汇总统计的 SlabSummary 结构体
    ///
    /// # 示例
    ///
    /// ```rust
    /// use slabtop::collector::SlabCollector;
    /// use libproc::slabinfo::SlabInfo;
    ///
    /// let collector = SlabCollector::new();
    /// let slabs = vec![
    ///     SlabInfo {
    ///         name: "test".to_string(),
    ///         active_objs: 100,
    ///         num_objs: 200,
    ///         obj_size: 64,
    ///         objs_per_slab: 32,
    ///         pages_per_slab: 1,
    ///         active_slabs: 5,
    ///         num_slabs: 10,
    ///     },
    /// ];
    /// let summary = collector.calculate_summary(&slabs);
    /// assert_eq!(summary.total_slabs, 10);
    /// ```
    pub fn calculate_summary(&self, slabs: &[SlabInfo]) -> SlabSummary {
        if slabs.is_empty() {
            return SlabSummary::default();
        }

        let mut summary = SlabSummary::default();
        let mut min_obj_size = u64::MAX;
        let mut max_obj_size = 0u64;
        let mut total_obj_size = 0u64;
        let mut obj_count = 0u64;

        for slab in slabs {
            // 累加 slab 数
            summary.active_slabs += slab.active_slabs;
            summary.total_slabs += slab.num_slabs;

            // 累加对象数
            summary.active_objs += slab.active_objs;
            summary.total_objs += slab.num_objs;

            // 计算缓存大小: num_slabs × pages_per_slab × PAGE_SIZE
            let cache_size = slab.num_slabs * slab.pages_per_slab * PAGE_SIZE;
            summary.total_size += cache_size;

            // 计算活跃大小: active_slabs × pages_per_slab × PAGE_SIZE
            let active_size = slab.active_slabs * slab.pages_per_slab * PAGE_SIZE;
            summary.active_size += active_size;

            // 统计缓存数量
            summary.total_caches += 1;
            if slab.active_objs > 0 {
                summary.active_caches += 1;
            }

            // 统计对象大小
            if slab.obj_size > 0 {
                min_obj_size = min_obj_size.min(slab.obj_size);
                max_obj_size = max_obj_size.max(slab.obj_size);
                total_obj_size += slab.obj_size;
                obj_count += 1;
            }
        }

        // 设置对象大小统计
        if obj_count > 0 {
            summary.min_obj_size = min_obj_size;
            summary.max_obj_size = max_obj_size;
            summary.avg_obj_size = total_obj_size / obj_count;
        }

        summary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== SlabCollector 基础测试 ====================

    #[test]
    fn test_collector_new() {
        let collector = SlabCollector::new();
        // 验证可以创建采集器
        let _ = format!("{:?}", collector);
    }

    #[test]
    fn test_collector_default() {
        let collector = SlabCollector;
        let _ = format!("{:?}", collector);
    }

    // ==================== calculate_summary 测试 ====================

    #[test]
    fn test_calculate_summary_empty_list() {
        let collector = SlabCollector::new();
        let slabs: Vec<SlabInfo> = vec![];
        let summary = collector.calculate_summary(&slabs);

        assert_eq!(summary.active_slabs, 0);
        assert_eq!(summary.total_slabs, 0);
        assert_eq!(summary.active_objs, 0);
        assert_eq!(summary.total_objs, 0);
        assert_eq!(summary.active_size, 0);
        assert_eq!(summary.total_size, 0);
        assert_eq!(summary.min_obj_size, 0);
        assert_eq!(summary.avg_obj_size, 0);
        assert_eq!(summary.max_obj_size, 0);
    }

    #[test]
    fn test_calculate_summary_single_slab() {
        let collector = SlabCollector::new();
        let slabs = vec![SlabInfo {
            name: "kmalloc-64".to_string(),
            active_objs: 100,
            num_objs: 200,
            obj_size: 64,
            objs_per_slab: 32,
            pages_per_slab: 1,
            active_slabs: 5,
            num_slabs: 10,
        }];

        let summary = collector.calculate_summary(&slabs);

        assert_eq!(summary.active_slabs, 5);
        assert_eq!(summary.total_slabs, 10);
        assert_eq!(summary.active_objs, 100);
        assert_eq!(summary.total_objs, 200);
        // total_size = 10 * 1 * 4096 = 40960
        assert_eq!(summary.total_size, 40960);
        // active_size = 5 * 1 * 4096 = 20480
        assert_eq!(summary.active_size, 20480);
        assert_eq!(summary.min_obj_size, 64);
        assert_eq!(summary.avg_obj_size, 64);
        assert_eq!(summary.max_obj_size, 64);
    }

    #[test]
    fn test_calculate_summary_multiple_slabs() {
        let collector = SlabCollector::new();
        let slabs = vec![
            SlabInfo {
                name: "kmalloc-64".to_string(),
                active_objs: 100,
                num_objs: 200,
                obj_size: 64,
                objs_per_slab: 32,
                pages_per_slab: 1,
                active_slabs: 5,
                num_slabs: 10,
            },
            SlabInfo {
                name: "kmalloc-256".to_string(),
                active_objs: 50,
                num_objs: 100,
                obj_size: 256,
                objs_per_slab: 16,
                pages_per_slab: 2,
                active_slabs: 3,
                num_slabs: 8,
            },
            SlabInfo {
                name: "dentry".to_string(),
                active_objs: 1000,
                num_objs: 1500,
                obj_size: 192,
                objs_per_slab: 21,
                pages_per_slab: 1,
                active_slabs: 50,
                num_slabs: 75,
            },
        ];

        let summary = collector.calculate_summary(&slabs);

        // 验证累加
        assert_eq!(summary.active_slabs, 5 + 3 + 50);
        assert_eq!(summary.total_slabs, 10 + 8 + 75);
        assert_eq!(summary.active_objs, 100 + 50 + 1000);
        assert_eq!(summary.total_objs, 200 + 100 + 1500);

        // total_size = (10*1 + 8*2 + 75*1) * 4096 = (10 + 16 + 75) * 4096 = 101 * 4096
        assert_eq!(summary.total_size, 101 * PAGE_SIZE);

        // active_size = (5*1 + 3*2 + 50*1) * 4096 = (5 + 6 + 50) * 4096 = 61 * 4096
        assert_eq!(summary.active_size, 61 * PAGE_SIZE);

        // 对象大小统计
        assert_eq!(summary.min_obj_size, 64);
        assert_eq!(summary.max_obj_size, 256);
        // avg = (64 + 256 + 192) / 3 = 512 / 3 = 170
        assert_eq!(summary.avg_obj_size, 170);
    }

    #[test]
    fn test_calculate_summary_zero_obj_size() {
        let collector = SlabCollector::new();
        let slabs = vec![
            SlabInfo {
                name: "test1".to_string(),
                active_objs: 100,
                num_objs: 200,
                obj_size: 0, // 零大小
                objs_per_slab: 32,
                pages_per_slab: 1,
                active_slabs: 5,
                num_slabs: 10,
            },
            SlabInfo {
                name: "test2".to_string(),
                active_objs: 50,
                num_objs: 100,
                obj_size: 128,
                objs_per_slab: 16,
                pages_per_slab: 1,
                active_slabs: 3,
                num_slabs: 5,
            },
        ];

        let summary = collector.calculate_summary(&slabs);

        // 零大小的 slab 不参与对象大小统计
        assert_eq!(summary.min_obj_size, 128);
        assert_eq!(summary.avg_obj_size, 128);
        assert_eq!(summary.max_obj_size, 128);
    }

    #[test]
    fn test_calculate_summary_all_zero_obj_size() {
        let collector = SlabCollector::new();
        let slabs = vec![SlabInfo {
            name: "test".to_string(),
            active_objs: 100,
            num_objs: 200,
            obj_size: 0,
            objs_per_slab: 32,
            pages_per_slab: 1,
            active_slabs: 5,
            num_slabs: 10,
        }];

        let summary = collector.calculate_summary(&slabs);

        // 所有 slab 的 obj_size 都为 0 时，统计值也为 0
        assert_eq!(summary.min_obj_size, 0);
        assert_eq!(summary.avg_obj_size, 0);
        assert_eq!(summary.max_obj_size, 0);
    }

    #[test]
    fn test_calculate_summary_large_values() {
        let collector = SlabCollector::new();
        let slabs = vec![SlabInfo {
            name: "large".to_string(),
            active_objs: 1_000_000,
            num_objs: 2_000_000,
            obj_size: 8192,
            objs_per_slab: 4,
            pages_per_slab: 8,
            active_slabs: 100_000,
            num_slabs: 200_000,
        }];

        let summary = collector.calculate_summary(&slabs);

        assert_eq!(summary.active_slabs, 100_000);
        assert_eq!(summary.total_slabs, 200_000);
        assert_eq!(summary.active_objs, 1_000_000);
        assert_eq!(summary.total_objs, 2_000_000);
        // total_size = 200_000 * 8 * 4096 = 6_553_600_000
        assert_eq!(summary.total_size, 200_000 * 8 * PAGE_SIZE);
        // active_size = 100_000 * 8 * 4096 = 3_276_800_000
        assert_eq!(summary.active_size, 100_000 * 8 * PAGE_SIZE);
    }

    #[test]
    fn test_calculate_summary_cache_size_formula() {
        // 验证需求 7.1: 缓存大小 = num_slabs × pages_per_slab × PAGE_SIZE
        let collector = SlabCollector::new();
        let slabs = vec![SlabInfo {
            name: "test".to_string(),
            active_objs: 100,
            num_objs: 200,
            obj_size: 64,
            objs_per_slab: 32,
            pages_per_slab: 4,
            active_slabs: 5,
            num_slabs: 10,
        }];

        let summary = collector.calculate_summary(&slabs);

        // 验证公式: 10 * 4 * 4096 = 163840
        let expected_size = 10u64 * 4 * PAGE_SIZE;
        assert_eq!(summary.total_size, expected_size);
    }
}
