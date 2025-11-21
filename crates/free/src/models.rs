//! 数据模型定义
//!
//! 定义 free 命令使用的所有数据结构。

/// 内存统计信息
///
/// 包含计算好的内存使用统计，所有值的单位取决于用户选择的单位。
#[derive(Clone, Debug, PartialEq)]
pub struct MemoryStats {
    /// 总内存
    pub total: u64,
    /// 已用内存
    pub used: u64,
    /// 空闲内存
    pub free: u64,
    /// 共享内存
    pub shared: u64,
    /// 缓冲区/缓存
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

impl Default for MemoryStats {
    fn default() -> Self {
        Self {
            total: 0,
            used: 0,
            free: 0,
            shared: 0,
            buff_cache: 0,
            available: 0,
            swap_total: 0,
            swap_used: 0,
            swap_free: 0,
        }
    }
}

/// Low/High 内存统计（32位系统）
///
/// 在32位系统上，内存被分为 Low 和 High 两部分。
#[derive(Clone, Debug, PartialEq)]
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
#[derive(Clone, Debug, PartialEq)]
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
#[derive(Clone, Debug, PartialEq)]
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
    pub fn new(memory: MemoryStats) -> Self {
        Self {
            memory,
            lowhigh: None,
            commit: None,
            wide: None,
        }
    }

    /// 设置 Low/High 统计
    pub fn with_lowhigh(mut self, lowhigh: LowHighStats) -> Self {
        self.lowhigh = Some(lowhigh);
        self
    }

    /// 设置提交内存统计
    pub fn with_commit(mut self, commit: CommitStats) -> Self {
        self.commit = Some(commit);
        self
    }

    /// 设置 Wide 模式信息
    pub fn with_wide(mut self, wide: WideStats) -> Self {
        self.wide = Some(wide);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_stats_default() {
        let stats = MemoryStats::default();
        assert_eq!(stats.total, 0);
        assert_eq!(stats.used, 0);
        assert_eq!(stats.free, 0);
    }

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