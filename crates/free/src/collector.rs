//! 内存信息收集器
//!
//! 负责从系统收集内存信息并计算统计数据。
//!
//! # 示例
//!
//! ```no_run
//! use free::collector::MemoryCollector;
//! use free::config::Config;
//!
//! let collector = MemoryCollector::new();
//! let config = Config::default();
//! let info = collector.collect(&config).unwrap();
//! println!("Total: {} KiB", info.memory.total);
//! ```

use crate::cli::Cli;
use crate::config::Config;
use crate::error::FreeError;
use crate::models;
use crate::types::{CommitStats, LowHighStats, MemoryInfo, MemoryStats, WideStats};
use libproc::{MemInfoData, SysInfo};

/// 内存信息收集器
///
/// 使用 libproc 的 SysInfo API 收集系统内存信息，并根据配置计算相应的统计数据。
///
/// # 示例
///
/// ```no_run
/// use free::collector::MemoryCollector;
/// use free::config::Config;
///
/// let collector = MemoryCollector::new();
/// let config = Config::default();
/// let info = collector.collect(&config).unwrap();
/// ```
pub struct MemoryCollector {
    /// libproc 系统信息接口
    sysinfo: SysInfo,
}

impl MemoryCollector {
    /// 创建新的收集器
    ///
    /// # 返回值
    ///
    /// 新的 `MemoryCollector` 实例。
    pub fn new() -> Self {
        Self {
            sysinfo: SysInfo::new(),
        }
    }

    /// 收集内存信息
    ///
    /// 根据配置收集并计算相应的内存统计信息。
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 返回值
    ///
    /// 成功返回 `MemoryInfo`，失败返回 `FreeError`。
    ///
    /// # 错误
    ///
    /// 如果无法读取 /proc/meminfo，返回 `FreeError::Libproc`。
    pub fn collect(&self, config: &Config) -> Result<MemoryInfo, FreeError> {
        // 获取原始内存信息
        let meminfo = self
            .sysinfo
            .meminfo()
            .map_err(|e| FreeError::Libproc(format!("Failed to read memory info: {e}")))?;

        // 计算基本内存统计
        let memory = self.compute_memory_stats(&meminfo);

        // 创建 MemoryInfo
        let mut info = MemoryInfo::new(memory);

        // 根据配置添加额外统计
        if config.lohi {
            info = info.with_lowhigh(self.compute_lowhigh_stats(&meminfo));
        }

        if config.committed {
            info = info.with_commit(self.compute_commit_stats(&meminfo));
        }

        if config.wide {
            info = info.with_wide(self.compute_wide_stats(&meminfo));
        }

        Ok(info)
    }

    /// 计算基本内存统计
    ///
    /// 遵循 procps-ng 的算法：
    /// - used = total - available (如果 available 存在)
    /// - used = total - free - buff_cache (如果 available 不存在，旧内核)
    ///
    /// # 参数
    ///
    /// * `meminfo` - 原始内存信息数据
    ///
    /// # 返回值
    ///
    /// 计算后的 `MemoryStats`。
    fn compute_memory_stats(&self, meminfo: &MemInfoData) -> MemoryStats {
        let total = meminfo.mem_total;
        let free = meminfo.mem_free;
        let shared = meminfo.shmem;
        let buff_cache = meminfo.buffers + meminfo.cached + meminfo.sreclaimable;

        // 计算可用内存
        let available = if meminfo.mem_available > 0 {
            meminfo.mem_available
        } else {
            // 旧内核回退算法
            let mut avail = free + buff_cache;
            if avail > total {
                avail = total;
            }
            avail
        };

        // 计算已用内存
        let used = if meminfo.mem_available > 0 {
            // 新内核：used = total - available
            total.saturating_sub(meminfo.mem_available)
        } else {
            // 旧内核：used = total - free - buff_cache
            total.saturating_sub(free).saturating_sub(buff_cache)
        };

        // 交换空间统计
        let swap_total = meminfo.swap_total;
        let swap_free = meminfo.swap_free;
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

    /// 计算 Low/High 内存统计
    ///
    /// 在 32 位系统上，内存被分为 Low 和 High 两部分。
    /// 在 64 位系统上，所有内存显示为 Low，High 显示为 0。
    ///
    /// # 参数
    ///
    /// * `meminfo` - 原始内存信息数据
    ///
    /// # 返回值
    ///
    /// 计算后的 `LowHighStats`。
    fn compute_lowhigh_stats(&self, meminfo: &MemInfoData) -> LowHighStats {
        // Low 内存总量
        let low_total = if meminfo.low_total > 0 {
            meminfo.low_total
        } else if meminfo.high_total > 0 {
            // 如果没有 LowTotal 但有 HighTotal，计算 Low = Total - High
            meminfo.mem_total.saturating_sub(meminfo.high_total)
        } else {
            // 64 位系统，所有内存都是 Low
            meminfo.mem_total
        };

        // Low 内存空闲
        let low_free = if meminfo.low_free > 0 {
            meminfo.low_free
        } else if meminfo.high_free > 0 {
            // 如果没有 LowFree 但有 HighFree，计算 Low = Free - High
            meminfo.mem_free.saturating_sub(meminfo.high_free)
        } else {
            // 64 位系统
            meminfo.mem_free
        };

        // High 内存
        let high_total = meminfo.high_total;
        let high_free = meminfo.high_free;

        // 计算已用
        let low_used = low_total.saturating_sub(low_free);
        let high_used = high_total.saturating_sub(high_free);

        LowHighStats {
            low_total,
            low_used,
            low_free,
            high_total,
            high_used,
            high_free,
        }
    }

    /// 计算提交内存统计
    ///
    /// # 参数
    ///
    /// * `meminfo` - 原始内存信息数据
    ///
    /// # 返回值
    ///
    /// 计算后的 `CommitStats`。
    fn compute_commit_stats(&self, meminfo: &MemInfoData) -> CommitStats {
        let limit = meminfo.commit_limit;
        let committed = meminfo.committed_as;
        let free = limit.saturating_sub(committed);

        CommitStats {
            limit,
            committed,
            free,
        }
    }

    /// 计算 Wide 模式统计
    ///
    /// 在 wide 模式下，分别显示 buffers 和 cache。
    ///
    /// # 参数
    ///
    /// * `meminfo` - 原始内存信息数据
    ///
    /// # 返回值
    ///
    /// 计算后的 `WideStats`。
    fn compute_wide_stats(&self, meminfo: &MemInfoData) -> WideStats {
        WideStats {
            buffers: meminfo.buffers,
            cache: meminfo.cached + meminfo.sreclaimable,
        }
    }

    /// 清除缓存
    ///
    /// 在循环模式下调用此方法以获取最新的内存信息。
    pub fn clear_cache(&self) {
        self.sysinfo.clear_cache();
    }

    // ========== 兼容旧接口（供 runner.rs 使用，待后续任务重构） ==========

    /// 使用 Cli 收集内存信息（兼容旧接口）
    ///
    /// 此方法为向后兼容而保留，待 runner.rs 和 formatter.rs 重构后移除。
    #[doc(hidden)]
    pub fn collect_with_cli(&self, cli: &Cli) -> Result<models::MemoryInfo, String> {
        // 获取原始内存信息
        let meminfo = self
            .sysinfo
            .meminfo()
            .map_err(|e| format!("Failed to read memory info: {e}"))?;

        // 计算基本内存统计
        let memory = self.compute_memory_stats_legacy(&meminfo);

        // 创建 MemoryInfo
        let mut info = models::MemoryInfo::new(memory);

        // 根据选项添加额外统计
        if cli.lohi {
            info = info.with_lowhigh(self.compute_lowhigh_stats_legacy(&meminfo));
        }

        if cli.committed {
            info = info.with_commit(self.compute_commit_stats_legacy(&meminfo));
        }

        if cli.wide {
            info = info.with_wide(self.compute_wide_stats_legacy(&meminfo));
        }

        Ok(info)
    }

    /// 计算基本内存统计（兼容旧接口）
    fn compute_memory_stats_legacy(&self, meminfo: &MemInfoData) -> models::MemoryStats {
        let stats = self.compute_memory_stats(meminfo);
        models::MemoryStats {
            total: stats.total,
            used: stats.used,
            free: stats.free,
            shared: stats.shared,
            buff_cache: stats.buff_cache,
            available: stats.available,
            swap_total: stats.swap_total,
            swap_used: stats.swap_used,
            swap_free: stats.swap_free,
        }
    }

    /// 计算 Low/High 内存统计（兼容旧接口）
    fn compute_lowhigh_stats_legacy(&self, meminfo: &MemInfoData) -> models::LowHighStats {
        let stats = self.compute_lowhigh_stats(meminfo);
        models::LowHighStats {
            low_total: stats.low_total,
            low_used: stats.low_used,
            low_free: stats.low_free,
            high_total: stats.high_total,
            high_used: stats.high_used,
            high_free: stats.high_free,
        }
    }

    /// 计算提交内存统计（兼容旧接口）
    fn compute_commit_stats_legacy(&self, meminfo: &MemInfoData) -> models::CommitStats {
        let stats = self.compute_commit_stats(meminfo);
        models::CommitStats {
            limit: stats.limit,
            committed: stats.committed,
            free: stats.free,
        }
    }

    /// 计算 Wide 模式统计（兼容旧接口）
    fn compute_wide_stats_legacy(&self, meminfo: &MemInfoData) -> models::WideStats {
        let stats = self.compute_wide_stats(meminfo);
        models::WideStats {
            buffers: stats.buffers,
            cache: stats.cache,
        }
    }
}

impl Default for MemoryCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 创建测试用的 MemInfoData
    fn create_test_meminfo() -> MemInfoData {
        MemInfoData {
            mem_total: 16_000_000,    // 16 GB
            mem_free: 4_000_000,      // 4 GB
            mem_available: 8_000_000, // 8 GB
            buffers: 500_000,         // 500 MB
            cached: 3_000_000,        // 3 GB
            sreclaimable: 500_000,    // 500 MB
            shmem: 100_000,           // 100 MB
            swap_total: 8_000_000,    // 8 GB
            swap_free: 6_000_000,     // 6 GB
            swap_cached: 0,
            commit_limit: 20_000_000, // 20 GB
            committed_as: 12_000_000, // 12 GB
            active: 0,
            active_file: 0,
            active_anon: 0,
            inactive: 0,
            inactive_file: 0,
            inactive_anon: 0,
            dirty: 0,
            writeback: 0,
            anon_pages: 0,
            mapped: 0,
            slab: 0,
            page_tables: 0,
            hugepages_total: 0,
            hugepages_free: 0,
            hugepages_rsvd: 0,
            hugepages_surp: 0,
            hugepagesize: 0,
            high_total: 0,
            high_free: 0,
            low_total: 0,
            low_free: 0,
            sunreclaim: 0,
            kernel_stack: 0,
            unevictable: 0,
            mlocked: 0,
            kreclaimable: 0,
            hugetlb: 0,
            anon_huge_pages: 0,
            file_huge_pages: 0,
            file_pmd_mapped: 0,
        }
    }

    // ========== MemoryCollector 基本测试 ==========

    /// 测试创建新的收集器
    #[test]
    fn test_collector_new() {
        let _collector = MemoryCollector::new();
    }

    /// 测试默认收集器
    #[test]
    fn test_collector_default() {
        let _collector = MemoryCollector::default();
    }

    // ========== compute_memory_stats 测试 ==========

    /// 测试有 MemAvailable 时的内存计算
    #[test]
    fn test_compute_memory_stats_with_available() {
        let collector = MemoryCollector::new();
        let meminfo = create_test_meminfo();
        let stats = collector.compute_memory_stats(&meminfo);

        assert_eq!(stats.total, 16_000_000);
        assert_eq!(stats.free, 4_000_000);
        assert_eq!(stats.available, 8_000_000);
        assert_eq!(stats.shared, 100_000);
        // buff_cache = buffers + cached + sreclaimable = 500k + 3000k + 500k
        assert_eq!(stats.buff_cache, 4_000_000);

        // used = total - available = 16M - 8M = 8M
        assert_eq!(stats.used, 8_000_000);

        // swap
        assert_eq!(stats.swap_total, 8_000_000);
        assert_eq!(stats.swap_free, 6_000_000);
        assert_eq!(stats.swap_used, 2_000_000);
    }

    /// 测试无 MemAvailable 时的内存计算（旧内核回退）
    #[test]
    fn test_compute_memory_stats_without_available() {
        let collector = MemoryCollector::new();
        let mut meminfo = create_test_meminfo();
        meminfo.mem_available = 0; // 模拟旧内核

        let stats = collector.compute_memory_stats(&meminfo);

        assert_eq!(stats.total, 16_000_000);
        assert_eq!(stats.free, 4_000_000);

        // available = free + buff_cache = 4M + 4M = 8M
        assert_eq!(stats.available, 8_000_000);

        // used = total - free - buff_cache = 16M - 4M - 4M = 8M
        assert_eq!(stats.used, 8_000_000);
    }

    /// 测试 available 超过 total 时的处理
    #[test]
    fn test_compute_memory_stats_available_overflow() {
        let collector = MemoryCollector::new();
        let mut meminfo = create_test_meminfo();
        meminfo.mem_available = 0;
        meminfo.mem_free = 15_000_000;
        meminfo.buffers = 2_000_000;
        meminfo.cached = 2_000_000;
        meminfo.sreclaimable = 1_000_000;
        // free + buff_cache = 15M + 5M = 20M > total (16M)

        let stats = collector.compute_memory_stats(&meminfo);

        // available 应该被限制为 total
        assert_eq!(stats.available, 16_000_000);
    }

    /// 测试无交换空间的情况
    #[test]
    fn test_compute_memory_stats_no_swap() {
        let collector = MemoryCollector::new();
        let mut meminfo = create_test_meminfo();
        meminfo.swap_total = 0;
        meminfo.swap_free = 0;

        let stats = collector.compute_memory_stats(&meminfo);

        assert_eq!(stats.swap_total, 0);
        assert_eq!(stats.swap_free, 0);
        assert_eq!(stats.swap_used, 0);
    }

    // ========== compute_lowhigh_stats 测试 ==========

    /// 测试 64 位系统的 Low/High 内存计算
    #[test]
    fn test_compute_lowhigh_stats_64bit() {
        let collector = MemoryCollector::new();
        let meminfo = create_test_meminfo();
        let stats = collector.compute_lowhigh_stats(&meminfo);

        // 64 位系统：所有内存都是 Low
        assert_eq!(stats.low_total, 16_000_000);
        assert_eq!(stats.low_free, 4_000_000);
        assert_eq!(stats.low_used, 12_000_000);
        assert_eq!(stats.high_total, 0);
        assert_eq!(stats.high_free, 0);
        assert_eq!(stats.high_used, 0);
    }

    /// 测试 32 位系统的 Low/High 内存计算
    #[test]
    fn test_compute_lowhigh_stats_32bit() {
        let collector = MemoryCollector::new();
        let mut meminfo = create_test_meminfo();
        meminfo.high_total = 4_000_000;
        meminfo.high_free = 1_000_000;

        let stats = collector.compute_lowhigh_stats(&meminfo);

        // Low = Total - High
        assert_eq!(stats.low_total, 12_000_000);
        assert_eq!(stats.low_free, 3_000_000);
        assert_eq!(stats.low_used, 9_000_000);
        assert_eq!(stats.high_total, 4_000_000);
        assert_eq!(stats.high_free, 1_000_000);
        assert_eq!(stats.high_used, 3_000_000);
    }

    /// 测试有 LowTotal/LowFree 字段的情况
    #[test]
    fn test_compute_lowhigh_stats_with_low_fields() {
        let collector = MemoryCollector::new();
        let mut meminfo = create_test_meminfo();
        meminfo.low_total = 10_000_000;
        meminfo.low_free = 2_000_000;
        meminfo.high_total = 6_000_000;
        meminfo.high_free = 2_000_000;

        let stats = collector.compute_lowhigh_stats(&meminfo);

        // 使用 LowTotal/LowFree 字段
        assert_eq!(stats.low_total, 10_000_000);
        assert_eq!(stats.low_free, 2_000_000);
        assert_eq!(stats.low_used, 8_000_000);
        assert_eq!(stats.high_total, 6_000_000);
        assert_eq!(stats.high_free, 2_000_000);
        assert_eq!(stats.high_used, 4_000_000);
    }

    // ========== compute_commit_stats 测试 ==========

    /// 测试提交内存计算
    #[test]
    fn test_compute_commit_stats() {
        let collector = MemoryCollector::new();
        let meminfo = create_test_meminfo();
        let stats = collector.compute_commit_stats(&meminfo);

        assert_eq!(stats.limit, 20_000_000);
        assert_eq!(stats.committed, 12_000_000);
        assert_eq!(stats.free, 8_000_000);
    }

    /// 测试提交内存超过限制的情况
    #[test]
    fn test_compute_commit_stats_overcommit() {
        let collector = MemoryCollector::new();
        let mut meminfo = create_test_meminfo();
        meminfo.commit_limit = 10_000_000;
        meminfo.committed_as = 15_000_000;

        let stats = collector.compute_commit_stats(&meminfo);

        assert_eq!(stats.limit, 10_000_000);
        assert_eq!(stats.committed, 15_000_000);
        // free 使用 saturating_sub，不会下溢
        assert_eq!(stats.free, 0);
    }

    // ========== compute_wide_stats 测试 ==========

    /// 测试 Wide 模式计算
    #[test]
    fn test_compute_wide_stats() {
        let collector = MemoryCollector::new();
        let meminfo = create_test_meminfo();
        let stats = collector.compute_wide_stats(&meminfo);

        assert_eq!(stats.buffers, 500_000);
        // cache = cached + sreclaimable = 3M + 500k = 3.5M
        assert_eq!(stats.cache, 3_500_000);
    }

    /// 测试 Wide 模式无 SReclaimable 的情况
    #[test]
    fn test_compute_wide_stats_no_sreclaimable() {
        let collector = MemoryCollector::new();
        let mut meminfo = create_test_meminfo();
        meminfo.sreclaimable = 0;

        let stats = collector.compute_wide_stats(&meminfo);

        assert_eq!(stats.buffers, 500_000);
        assert_eq!(stats.cache, 3_000_000);
    }

    // ========== collect 方法测试 ==========

    /// 测试基本收集（无额外选项）
    #[test]
    fn test_collect_basic() {
        let collector = MemoryCollector::new();
        let config = Config::default();
        let info = collector.collect(&config).unwrap();

        // 基本内存统计应该存在
        assert!(info.memory.total > 0);
        // 可选统计应该为 None
        assert!(info.lowhigh.is_none());
        assert!(info.commit.is_none());
        assert!(info.wide.is_none());
    }

    /// 测试带 lohi 选项的收集
    #[test]
    fn test_collect_with_lohi() {
        let collector = MemoryCollector::new();
        let mut config = Config::default();
        config.lohi = true;

        let info = collector.collect(&config).unwrap();

        assert!(info.lowhigh.is_some());
        assert!(info.commit.is_none());
        assert!(info.wide.is_none());
    }

    /// 测试带 committed 选项的收集
    #[test]
    fn test_collect_with_committed() {
        let collector = MemoryCollector::new();
        let mut config = Config::default();
        config.committed = true;

        let info = collector.collect(&config).unwrap();

        assert!(info.lowhigh.is_none());
        assert!(info.commit.is_some());
        assert!(info.wide.is_none());
    }

    /// 测试带 wide 选项的收集
    #[test]
    fn test_collect_with_wide() {
        let collector = MemoryCollector::new();
        let mut config = Config::default();
        config.wide = true;

        let info = collector.collect(&config).unwrap();

        assert!(info.lowhigh.is_none());
        assert!(info.commit.is_none());
        assert!(info.wide.is_some());
    }

    /// 测试带所有选项的收集
    #[test]
    fn test_collect_with_all_options() {
        let collector = MemoryCollector::new();
        let mut config = Config::default();
        config.lohi = true;
        config.committed = true;
        config.wide = true;

        let info = collector.collect(&config).unwrap();

        assert!(info.lowhigh.is_some());
        assert!(info.commit.is_some());
        assert!(info.wide.is_some());
    }

    // ========== clear_cache 测试 ==========

    /// 测试清除缓存
    #[test]
    fn test_clear_cache() {
        let collector = MemoryCollector::new();
        let config = Config::default();

        // 第一次收集
        let info1 = collector.collect(&config).unwrap();

        // 清除缓存
        collector.clear_cache();

        // 第二次收集
        let info2 = collector.collect(&config).unwrap();

        // 两次收集的 total 应该相同（系统内存不会变）
        assert_eq!(info1.memory.total, info2.memory.total);
    }
}
