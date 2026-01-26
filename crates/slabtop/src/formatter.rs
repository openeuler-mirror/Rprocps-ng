//! slabtop 输出格式化模块
//!
//! 提供 slab 缓存数据的格式化输出功能，与上游 procps-ng slabtop 输出格式兼容。
//!
//! # 示例
//!
//! ```rust
//! use slabtop::formatter::SlabtopFormatter;
//! use slabtop::types::SlabSummary;
//! use libproc::slabinfo::SlabInfo;
//!
//! let formatter = SlabtopFormatter::new(80, 24);
//! let summary = SlabSummary::default();
//! let lines = formatter.format_summary(&summary);
//! ```

use libproc::slabinfo::SlabInfo;

use crate::types::SlabSummary;

/// 页大小常量（字节）
const PAGE_SIZE: u64 = 4096;

/// Slabtop 输出格式化器
///
/// 负责将 slab 缓存数据格式化为与上游 slabtop 兼容的输出格式。
#[derive(Debug)]
pub struct SlabtopFormatter {
    /// 终端宽度
    #[allow(dead_code)]
    width: u16,
    /// 终端高度
    #[allow(dead_code)]
    height: u16,
}

impl SlabtopFormatter {
    /// 创建新的格式化器
    ///
    /// # 参数
    ///
    /// * `width` - 终端宽度
    /// * `height` - 终端高度
    ///
    /// # 示例
    ///
    /// ```rust
    /// use slabtop::formatter::SlabtopFormatter;
    ///
    /// let formatter = SlabtopFormatter::new(80, 24);
    /// ```
    pub fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    /// 计算缓存大小
    ///
    /// 使用公式: num_slabs × pages_per_slab × PAGE_SIZE
    ///
    /// # 参数
    ///
    /// * `slab` - Slab 信息
    ///
    /// # 返回值
    ///
    /// 缓存大小（字节）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use slabtop::formatter::SlabtopFormatter;
    /// use libproc::slabinfo::SlabInfo;
    ///
    /// let slab = SlabInfo {
    ///     name: "test".to_string(),
    ///     num_slabs: 10,
    ///     pages_per_slab: 2,
    ///     ..Default::default()
    /// };
    /// // cache_size = 10 * 2 * 4096 = 81920
    /// assert_eq!(SlabtopFormatter::cache_size(&slab), 81920);
    /// ```
    pub fn cache_size(slab: &SlabInfo) -> u64 {
        slab.num_slabs * slab.pages_per_slab * PAGE_SIZE
    }

    /// 计算使用率
    ///
    /// 使用公式: (active_objs / num_objs) × 100
    /// 当 num_objs 为 0 时返回 0.0
    ///
    /// # 参数
    ///
    /// * `slab` - Slab 信息
    ///
    /// # 返回值
    ///
    /// 使用率百分比 (0.0 - 100.0)
    ///
    /// # 示例
    ///
    /// ```rust
    /// use slabtop::formatter::SlabtopFormatter;
    /// use libproc::slabinfo::SlabInfo;
    ///
    /// let slab = SlabInfo {
    ///     active_objs: 50,
    ///     num_objs: 100,
    ///     ..Default::default()
    /// };
    /// assert!((SlabtopFormatter::use_percent(&slab) - 50.0).abs() < 0.01);
    ///
    /// // num_objs 为 0 时返回 0
    /// let empty_slab = SlabInfo::default();
    /// assert_eq!(SlabtopFormatter::use_percent(&empty_slab), 0.0);
    /// ```
    pub fn use_percent(slab: &SlabInfo) -> f64 {
        if slab.num_objs == 0 {
            0.0
        } else {
            (slab.active_objs as f64 / slab.num_objs as f64) * 100.0
        }
    }

    /// 格式化摘要区域
    ///
    /// 生成与上游 slabtop 兼容的摘要信息，包括：
    /// - Active / Total Objects
    /// - Active / Total Slabs
    /// - Active / Total Caches (固定显示)
    /// - Active / Total Size
    /// - Minimum / Average / Maximum Object
    ///
    /// # 参数
    ///
    /// * `summary` - Slab 摘要统计
    ///
    /// # 返回值
    ///
    /// 格式化后的摘要行列表
    pub fn format_summary(&self, summary: &SlabSummary) -> Vec<String> {
        let mut lines = Vec::with_capacity(5);

        // Active / Total Objects (% used)
        let obj_percent = if summary.total_objs == 0 {
            0.0
        } else {
            (summary.active_objs as f64 / summary.total_objs as f64) * 100.0
        };
        lines.push(format!(
            " Active / Total Objects (% used)    : {} / {} ({:.1}%)",
            summary.active_objs, summary.total_objs, obj_percent
        ));

        // Active / Total Slabs (% used)
        let slab_percent = if summary.total_slabs == 0 {
            0.0
        } else {
            (summary.active_slabs as f64 / summary.total_slabs as f64) * 100.0
        };
        lines.push(format!(
            " Active / Total Slabs (% used)      : {} / {} ({:.1}%)",
            summary.active_slabs, summary.total_slabs, slab_percent
        ));

        // Active / Total Caches (% used)
        let cache_percent = if summary.total_caches == 0 {
            0.0
        } else {
            (summary.active_caches as f64 / summary.total_caches as f64) * 100.0
        };
        lines.push(format!(
            " Active / Total Caches (% used)     : {} / {} ({:.1}%)",
            summary.active_caches, summary.total_caches, cache_percent
        ));

        // Active / Total Size (% used)
        let size_percent = if summary.total_size == 0 {
            0.0
        } else {
            (summary.active_size as f64 / summary.total_size as f64) * 100.0
        };
        let active_size_k = summary.active_size as f64 / 1024.0;
        let total_size_k = summary.total_size as f64 / 1024.0;
        lines.push(format!(
            " Active / Total Size (% used)       : {:.2}K / {:.2}K ({:.1}%)",
            active_size_k, total_size_k, size_percent
        ));

        // Minimum / Average / Maximum Object
        let min_k = summary.min_obj_size as f64 / 1024.0;
        let avg_k = summary.avg_obj_size as f64 / 1024.0;
        let max_k = summary.max_obj_size as f64 / 1024.0;
        lines.push(format!(
            " Minimum / Average / Maximum Object : {:.2}K / {:.2}K / {:.2}K",
            min_k, avg_k, max_k
        ));

        lines
    }

    /// 格式化列标题
    ///
    /// 生成与上游 slabtop 兼容的列标题行。
    ///
    /// # 返回值
    ///
    /// 格式化后的标题行
    pub fn format_header(&self) -> String {
        // 上游格式:
        //   OBJS ACTIVE  USE OBJ SIZE  SLABS OBJ/SLAB CACHE SIZE NAME
        let header = format!(
            "{:>6} {:>6} {:>4} {:>8} {:>6} {:>8} {:>10} {}",
            "OBJS", "ACTIVE", "USE", "OBJ SIZE", "SLABS", "OBJ/SLAB", "CACHE SIZE", "NAME"
        );
        // 填充到78列（与原生 slabtop 一致）
        format!("{:<78}", header)
    }

    /// 格式化单行 slab 信息
    ///
    /// 生成与上游 slabtop 兼容的单行 slab 数据。
    ///
    /// # 参数
    ///
    /// * `slab` - Slab 信息
    ///
    /// # 返回值
    ///
    /// 格式化后的数据行
    pub fn format_slab(&self, slab: &SlabInfo) -> String {
        let use_pct = Self::use_percent(slab);
        let cache_size = Self::cache_size(slab);

        // 格式化对象大小为 K
        let obj_size_k = slab.obj_size as f64 / 1024.0;

        // 格式化缓存大小为 K
        let cache_size_k = cache_size as f64 / 1024.0;

        // 上游格式:
        // 46848  46824  99%    0.03K    366      128      1464K kmalloc-32
        let line = format!(
            "{:>6} {:>6} {:>3.0}% {:>7.2}K {:>6} {:>8} {:>9.0}K {}",
            slab.num_objs,
            slab.active_objs,
            use_pct,
            obj_size_k,
            slab.num_slabs,
            slab.objs_per_slab,
            cache_size_k,
            slab.name
        );
        // 填充到78列（与原生 slabtop 一致）
        format!("{:<78}", line)
    }
}

impl Default for SlabtopFormatter {
    fn default() -> Self {
        Self::new(80, 24)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== SlabtopFormatter 基础测试 ====================

    #[test]
    fn test_formatter_new() {
        let formatter = SlabtopFormatter::new(120, 40);
        assert_eq!(formatter.width, 120);
        assert_eq!(formatter.height, 40);
    }

    #[test]
    fn test_formatter_default() {
        let formatter = SlabtopFormatter::default();
        assert_eq!(formatter.width, 80);
        assert_eq!(formatter.height, 24);
    }

    #[test]
    fn test_formatter_debug() {
        let formatter = SlabtopFormatter::new(80, 24);
        let debug_str = format!("{:?}", formatter);
        assert!(debug_str.contains("SlabtopFormatter"));
    }

    // ==================== cache_size 测试 ====================

    #[test]
    fn test_cache_size_basic() {
        let slab = SlabInfo {
            name: "test".to_string(),
            num_slabs: 10,
            pages_per_slab: 1,
            ..Default::default()
        };
        // 10 * 1 * 4096 = 40960
        assert_eq!(SlabtopFormatter::cache_size(&slab), 40960);
    }

    #[test]
    fn test_cache_size_multiple_pages() {
        let slab = SlabInfo {
            name: "test".to_string(),
            num_slabs: 5,
            pages_per_slab: 4,
            ..Default::default()
        };
        // 5 * 4 * 4096 = 81920
        assert_eq!(SlabtopFormatter::cache_size(&slab), 81920);
    }

    #[test]
    fn test_cache_size_zero_slabs() {
        let slab = SlabInfo {
            name: "test".to_string(),
            num_slabs: 0,
            pages_per_slab: 4,
            ..Default::default()
        };
        assert_eq!(SlabtopFormatter::cache_size(&slab), 0);
    }

    #[test]
    fn test_cache_size_zero_pages() {
        let slab = SlabInfo {
            name: "test".to_string(),
            num_slabs: 10,
            pages_per_slab: 0,
            ..Default::default()
        };
        assert_eq!(SlabtopFormatter::cache_size(&slab), 0);
    }

    #[test]
    fn test_cache_size_large_values() {
        let slab = SlabInfo {
            name: "large".to_string(),
            num_slabs: 100_000,
            pages_per_slab: 8,
            ..Default::default()
        };
        // 100_000 * 8 * 4096 = 3_276_800_000
        assert_eq!(SlabtopFormatter::cache_size(&slab), 3_276_800_000);
    }

    // ==================== use_percent 测试 ====================

    #[test]
    fn test_use_percent_basic() {
        let slab = SlabInfo {
            active_objs: 50,
            num_objs: 100,
            ..Default::default()
        };
        let pct = SlabtopFormatter::use_percent(&slab);
        assert!((pct - 50.0).abs() < 0.001);
    }

    #[test]
    fn test_use_percent_full() {
        let slab = SlabInfo {
            active_objs: 100,
            num_objs: 100,
            ..Default::default()
        };
        let pct = SlabtopFormatter::use_percent(&slab);
        assert!((pct - 100.0).abs() < 0.001);
    }

    #[test]
    fn test_use_percent_empty() {
        let slab = SlabInfo {
            active_objs: 0,
            num_objs: 100,
            ..Default::default()
        };
        let pct = SlabtopFormatter::use_percent(&slab);
        assert!((pct - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_use_percent_zero_num_objs() {
        // 需求 7.3: 当 num_objs 为零时，使用率显示为 0%
        let slab = SlabInfo {
            active_objs: 0,
            num_objs: 0,
            ..Default::default()
        };
        assert_eq!(SlabtopFormatter::use_percent(&slab), 0.0);
    }

    #[test]
    fn test_use_percent_partial() {
        let slab = SlabInfo {
            active_objs: 75,
            num_objs: 100,
            ..Default::default()
        };
        let pct = SlabtopFormatter::use_percent(&slab);
        assert!((pct - 75.0).abs() < 0.001);
    }

    #[test]
    fn test_use_percent_precision() {
        let slab = SlabInfo {
            active_objs: 333,
            num_objs: 1000,
            ..Default::default()
        };
        let pct = SlabtopFormatter::use_percent(&slab);
        assert!((pct - 33.3).abs() < 0.001);
    }

    // ==================== format_summary 测试 ====================

    #[test]
    fn test_format_summary_basic() {
        let formatter = SlabtopFormatter::new(80, 24);
        let summary = SlabSummary {
            active_slabs: 100,
            total_slabs: 200,
            active_objs: 1000,
            total_objs: 2000,
            active_size: 409600,
            total_size: 819200,
            min_obj_size: 32,
            avg_obj_size: 128,
            max_obj_size: 4096,
            active_caches: 50,
            total_caches: 100,
        };

        let lines = formatter.format_summary(&summary);
        assert_eq!(lines.len(), 5);

        // 验证 Objects 行
        assert!(lines[0].contains("Active / Total Objects"));
        assert!(lines[0].contains("1000 / 2000"));
        assert!(lines[0].contains("50.0%"));

        // 验证 Slabs 行
        assert!(lines[1].contains("Active / Total Slabs"));
        assert!(lines[1].contains("100 / 200"));
        assert!(lines[1].contains("50.0%"));

        // 验证 Caches 行
        assert!(lines[2].contains("Active / Total Caches"));

        // 验证 Size 行
        assert!(lines[3].contains("Active / Total Size"));

        // 验证 Object 大小行
        assert!(lines[4].contains("Minimum / Average / Maximum Object"));
    }

    #[test]
    fn test_format_summary_empty() {
        let formatter = SlabtopFormatter::new(80, 24);
        let summary = SlabSummary::default();

        let lines = formatter.format_summary(&summary);
        assert_eq!(lines.len(), 5);

        // 空摘要应该显示 0 值
        assert!(lines[0].contains("0 / 0"));
        assert!(lines[0].contains("0.0%"));
    }

    // ==================== format_header 测试 ====================

    #[test]
    fn test_format_header() {
        let formatter = SlabtopFormatter::new(80, 24);
        let header = formatter.format_header();

        // 验证包含所有列名
        assert!(header.contains("OBJS"));
        assert!(header.contains("ACTIVE"));
        assert!(header.contains("USE"));
        assert!(header.contains("OBJ SIZE"));
        assert!(header.contains("SLABS"));
        assert!(header.contains("OBJ/SLAB"));
        assert!(header.contains("CACHE SIZE"));
        assert!(header.contains("NAME"));
    }

    // ==================== format_slab 测试 ====================

    #[test]
    fn test_format_slab_basic() {
        let formatter = SlabtopFormatter::new(80, 24);
        let slab = SlabInfo {
            name: "kmalloc-64".to_string(),
            active_objs: 100,
            num_objs: 200,
            obj_size: 64,
            objs_per_slab: 32,
            pages_per_slab: 1,
            active_slabs: 5,
            num_slabs: 10,
        };

        let line = formatter.format_slab(&slab);

        // 验证包含关键数据
        assert!(line.contains("200")); // num_objs
        assert!(line.contains("100")); // active_objs
        assert!(line.contains("50%")); // use percent
        assert!(line.contains("10")); // num_slabs
        assert!(line.contains("32")); // objs_per_slab
        assert!(line.contains("kmalloc-64")); // name
    }

    #[test]
    fn test_format_slab_zero_objs() {
        let formatter = SlabtopFormatter::new(80, 24);
        let slab = SlabInfo {
            name: "empty".to_string(),
            active_objs: 0,
            num_objs: 0,
            obj_size: 64,
            objs_per_slab: 32,
            pages_per_slab: 1,
            active_slabs: 0,
            num_slabs: 0,
        };

        let line = formatter.format_slab(&slab);

        // 验证 0% 使用率
        assert!(line.contains("0%"));
        assert!(line.contains("empty"));
    }

    #[test]
    fn test_format_slab_large_values() {
        let formatter = SlabtopFormatter::new(80, 24);
        let slab = SlabInfo {
            name: "large_cache".to_string(),
            active_objs: 1_000_000,
            num_objs: 1_000_000,
            obj_size: 8192,
            objs_per_slab: 4,
            pages_per_slab: 8,
            active_slabs: 250_000,
            num_slabs: 250_000,
        };

        let line = formatter.format_slab(&slab);

        // 验证 100% 使用率
        assert!(line.contains("100%"));
        assert!(line.contains("large_cache"));
    }

    #[test]
    fn test_format_slab_obj_size_in_k() {
        let formatter = SlabtopFormatter::new(80, 24);
        let slab = SlabInfo {
            name: "test".to_string(),
            obj_size: 1024, // 1K
            ..Default::default()
        };

        let line = formatter.format_slab(&slab);

        // 验证对象大小以 K 为单位显示
        assert!(line.contains("1.00K"));
    }
}
