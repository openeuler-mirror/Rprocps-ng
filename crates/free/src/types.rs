//! 类型定义模块
//!
//! 定义 free 命令使用的所有核心类型，包括运行模式、单位类型和内存统计结构体。

/// 运行模式
///
/// 定义 free 命令的执行模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    /// 单次执行
    Once,
    /// 循环执行（带计数）
    LoopWithCount(usize),
    /// 无限循环
    LoopInfinite,
}

impl Default for RunMode {
    fn default() -> Self {
        Self::Once
    }
}

/// 单位类型
///
/// 定义了所有支持的内存单位，包括二进制单位（1024 进制）和十进制单位（1000 进制）。
///
/// # 二进制单位（IEC 标准）
///
/// | 单位 | 缩写 | 字节数 |
/// |------|------|--------|
/// | Bytes | B | 1 |
/// | Kibi | KiB | 1024 |
/// | Mebi | MiB | 1024² |
/// | Gibi | GiB | 1024³ |
/// | Tebi | TiB | 1024⁴ |
/// | Pebi | PiB | 1024⁵ |
///
/// # 十进制单位（SI 标准）
///
/// | 单位 | 缩写 | 字节数 |
/// |------|------|--------|
/// | Kilo | KB | 1000 |
/// | Mega | MB | 1000² |
/// | Giga | GB | 1000³ |
/// | Tera | TB | 1000⁴ |
/// | Peta | PB | 1000⁵ |
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Unit {
    /// 字节
    Bytes,
    /// KiB（1024 字节）- 默认
    #[default]
    Kibi,
    /// MiB（1024² 字节）
    Mebi,
    /// GiB（1024³ 字节）
    Gibi,
    /// TiB（1024⁴ 字节）
    Tebi,
    /// PiB（1024⁵ 字节）
    Pebi,
    /// KB（1000 字节）
    Kilo,
    /// MB（1000² 字节）
    Mega,
    /// GB（1000³ 字节）
    Giga,
    /// TB（1000⁴ 字节）
    Tera,
    /// PB（1000⁵ 字节）
    Peta,
}

/// 内存统计信息
///
/// 包含计算好的内存使用统计，所有值的单位为 KiB。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MemoryStats {
    /// 总内存
    pub total: u64,
    /// 已用内存
    pub used: u64,
    /// 空闲内存
    pub free: u64,
    /// 共享内存
    pub shared: u64,
    /// 缓冲区/缓存（合并值）
    pub buff_cache: u64,
    /// 可用内存
    pub available: u64,
    /// 交换空间总量
    pub swap_total: u64,
    /// 已用交换空间
    pub swap_used: u64,
    /// 空闲交换空间
    pub swap_free: u64,
}

/// Low/High 内存统计
///
/// 在 32 位系统上，内存被分为 Low 和 High 两部分。
/// 在 64 位系统上，所有内存显示为 Low，High 显示为 0。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LowHighStats {
    /// Low 内存总量
    pub low_total: u64,
    /// Low 内存已用
    pub low_used: u64,
    /// Low 内存空闲
    pub low_free: u64,
    /// High 内存总量
    pub high_total: u64,
    /// High 内存已用
    pub high_used: u64,
    /// High 内存空闲
    pub high_free: u64,
}

/// 提交内存统计
///
/// 显示系统的内存提交限制和已提交的内存量。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommitStats {
    /// 提交限制
    pub limit: u64,
    /// 已提交内存
    pub committed: u64,
    /// 可提交内存（limit - committed）
    pub free: u64,
}

/// Wide 模式额外信息
///
/// 在 wide 模式下，分别显示 buffers 和 cache。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WideStats {
    /// 缓冲区
    pub buffers: u64,
    /// 缓存
    pub cache: u64,
}

/// 完整的内存信息
///
/// 包含所有可能的内存统计信息，根据命令行选项决定哪些字段有值。
#[derive(Clone, Debug)]
pub struct MemoryInfo {
    /// 基本内存统计（总是存在）
    pub memory: MemoryStats,
    /// Low/High 内存统计（--lohi 选项）
    pub lowhigh: Option<LowHighStats>,
    /// 提交内存统计（--committed 选项）
    pub commit: Option<CommitStats>,
    /// Wide 模式信息（--wide 选项）
    pub wide: Option<WideStats>,
}

impl MemoryInfo {
    /// 创建新的 MemoryInfo
    ///
    /// # 参数
    ///
    /// * `memory` - 基本内存统计
    ///
    /// # 返回值
    ///
    /// 新的 `MemoryInfo` 实例，可选字段均为 `None`。
    pub fn new(memory: MemoryStats) -> Self {
        Self {
            memory,
            lowhigh: None,
            commit: None,
            wide: None,
        }
    }

    /// 设置 Low/High 统计
    ///
    /// # 参数
    ///
    /// * `lowhigh` - Low/High 内存统计
    ///
    /// # 返回值
    ///
    /// 返回 `self`，支持链式调用。
    pub fn with_lowhigh(mut self, lowhigh: LowHighStats) -> Self {
        self.lowhigh = Some(lowhigh);
        self
    }

    /// 设置提交内存统计
    ///
    /// # 参数
    ///
    /// * `commit` - 提交内存统计
    ///
    /// # 返回值
    ///
    /// 返回 `self`，支持链式调用。
    pub fn with_commit(mut self, commit: CommitStats) -> Self {
        self.commit = Some(commit);
        self
    }

    /// 设置 Wide 模式信息
    ///
    /// # 参数
    ///
    /// * `wide` - Wide 模式统计
    ///
    /// # 返回值
    ///
    /// 返回 `self`，支持链式调用。
    pub fn with_wide(mut self, wide: WideStats) -> Self {
        self.wide = Some(wide);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== Unit 枚举测试 ==========

    /// 测试 Unit 默认值为 Kibi
    #[test]
    fn test_unit_default() {
        let unit = Unit::default();
        assert_eq!(unit, Unit::Kibi);
    }

    /// 测试 Unit 枚举的 Clone 和 Copy
    #[test]
    fn test_unit_clone_copy() {
        let unit = Unit::Mebi;
        let cloned = unit;
        assert_eq!(unit, cloned);
    }

    /// 测试 Unit 枚举的 Debug
    #[test]
    fn test_unit_debug() {
        let unit = Unit::Gibi;
        let debug_str = format!("{:?}", unit);
        assert_eq!(debug_str, "Gibi");
    }

    /// 测试 Unit 枚举的 PartialEq
    #[test]
    fn test_unit_partial_eq() {
        assert_eq!(Unit::Bytes, Unit::Bytes);
        assert_ne!(Unit::Bytes, Unit::Kibi);
        assert_eq!(Unit::Kilo, Unit::Kilo);
        assert_ne!(Unit::Kilo, Unit::Kibi);
    }

    // ========== RunMode 枚举测试 ==========

    /// 测试 RunMode 默认值为 Once
    #[test]
    fn test_run_mode_default() {
        let mode = RunMode::default();
        assert_eq!(mode, RunMode::Once);
    }

    /// 测试 RunMode 枚举变体
    #[test]
    fn test_run_mode_variants() {
        let once = RunMode::Once;
        let loop_count = RunMode::LoopWithCount(5);
        let infinite = RunMode::LoopInfinite;

        assert_eq!(once, RunMode::Once);
        assert_eq!(loop_count, RunMode::LoopWithCount(5));
        assert_ne!(loop_count, RunMode::LoopWithCount(10));
        assert_eq!(infinite, RunMode::LoopInfinite);
    }

    // ========== MemoryStats 测试 ==========

    /// 测试 MemoryStats 默认值
    #[test]
    fn test_memory_stats_default() {
        let stats = MemoryStats::default();
        assert_eq!(stats.total, 0);
        assert_eq!(stats.used, 0);
        assert_eq!(stats.free, 0);
        assert_eq!(stats.shared, 0);
        assert_eq!(stats.buff_cache, 0);
        assert_eq!(stats.available, 0);
        assert_eq!(stats.swap_total, 0);
        assert_eq!(stats.swap_used, 0);
        assert_eq!(stats.swap_free, 0);
    }

    // ========== LowHighStats 测试 ==========

    /// 测试 LowHighStats 默认值
    #[test]
    fn test_lowhigh_stats_default() {
        let stats = LowHighStats::default();
        assert_eq!(stats.low_total, 0);
        assert_eq!(stats.low_used, 0);
        assert_eq!(stats.low_free, 0);
        assert_eq!(stats.high_total, 0);
        assert_eq!(stats.high_used, 0);
        assert_eq!(stats.high_free, 0);
    }

    // ========== CommitStats 测试 ==========

    /// 测试 CommitStats 默认值
    #[test]
    fn test_commit_stats_default() {
        let stats = CommitStats::default();
        assert_eq!(stats.limit, 0);
        assert_eq!(stats.committed, 0);
        assert_eq!(stats.free, 0);
    }

    // ========== WideStats 测试 ==========

    /// 测试 WideStats 默认值
    #[test]
    fn test_wide_stats_default() {
        let stats = WideStats::default();
        assert_eq!(stats.buffers, 0);
        assert_eq!(stats.cache, 0);
    }

    // ========== MemoryInfo 构建器测试 ==========

    /// 测试 MemoryInfo::new
    #[test]
    fn test_memory_info_new() {
        let stats = MemoryStats {
            total: 1000,
            used: 600,
            free: 400,
            shared: 50,
            buff_cache: 200,
            available: 600,
            swap_total: 500,
            swap_used: 100,
            swap_free: 400,
        };

        let info = MemoryInfo::new(stats.clone());
        assert_eq!(info.memory, stats);
        assert!(info.lowhigh.is_none());
        assert!(info.commit.is_none());
        assert!(info.wide.is_none());
    }

    /// 测试 MemoryInfo::with_lowhigh
    #[test]
    fn test_memory_info_with_lowhigh() {
        let stats = MemoryStats::default();
        let lowhigh = LowHighStats {
            low_total: 800,
            low_used: 500,
            low_free: 300,
            high_total: 200,
            high_used: 100,
            high_free: 100,
        };

        let info = MemoryInfo::new(stats).with_lowhigh(lowhigh.clone());
        assert!(info.lowhigh.is_some());
        assert_eq!(info.lowhigh.unwrap(), lowhigh);
    }

    /// 测试 MemoryInfo::with_commit
    #[test]
    fn test_memory_info_with_commit() {
        let stats = MemoryStats::default();
        let commit = CommitStats {
            limit: 2000,
            committed: 1500,
            free: 500,
        };

        let info = MemoryInfo::new(stats).with_commit(commit.clone());
        assert!(info.commit.is_some());
        assert_eq!(info.commit.unwrap(), commit);
    }

    /// 测试 MemoryInfo::with_wide
    #[test]
    fn test_memory_info_with_wide() {
        let stats = MemoryStats::default();
        let wide = WideStats {
            buffers: 100,
            cache: 300,
        };

        let info = MemoryInfo::new(stats).with_wide(wide.clone());
        assert!(info.wide.is_some());
        assert_eq!(info.wide.unwrap(), wide);
    }

    /// 测试 MemoryInfo 构建器链式调用
    #[test]
    fn test_memory_info_builder_chain() {
        let stats = MemoryStats::default();
        let lowhigh = LowHighStats {
            low_total: 800,
            low_used: 500,
            low_free: 300,
            high_total: 200,
            high_used: 100,
            high_free: 100,
        };
        let commit = CommitStats {
            limit: 2000,
            committed: 1500,
            free: 500,
        };
        let wide = WideStats {
            buffers: 100,
            cache: 300,
        };

        let info = MemoryInfo::new(stats)
            .with_lowhigh(lowhigh)
            .with_commit(commit)
            .with_wide(wide);

        assert!(info.lowhigh.is_some());
        assert!(info.commit.is_some());
        assert!(info.wide.is_some());
    }
}
