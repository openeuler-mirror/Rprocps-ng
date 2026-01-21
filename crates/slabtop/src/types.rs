//! slabtop 核心类型定义
//!
//! 本模块定义了 slabtop 命令使用的所有核心数据类型，包括：
//! - `RunMode` - 运行模式（交互/一次性）
//! - `SortKey` - 排序键枚举
//! - `SlabSummary` - Slab 摘要统计

/// 运行模式
///
/// 定义 slabtop 的两种运行模式：
/// - `Interactive`: 交互模式，持续刷新显示（默认）
/// - `Once`: 一次性模式，输出一次后退出
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunMode {
    /// 交互模式（默认）
    #[default]
    Interactive,
    /// 一次性模式
    Once,
}

/// 排序键
///
/// 对应上游 slabtop 的排序选项，支持按不同列排序。
/// 默认按对象数（NumObjs）排序。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortKey {
    /// 'a' - 按活跃对象数排序
    ActiveObjs,
    /// 'b' - 按每 slab 对象数排序
    ObjsPerSlab,
    /// 'c' - 按缓存大小排序
    CacheSize,
    /// 'l' - 按 slab 数排序
    NumSlabs,
    /// 'v' - 按活跃 slab 数排序（不显示列）
    ActiveSlabs,
    /// 'n' - 按名称排序
    Name,
    /// 'o' - 按对象数排序（默认）
    #[default]
    NumObjs,
    /// 'p' - 按每 slab 页数排序（不显示列）
    PagesPerSlab,
    /// 's' - 按对象大小排序
    ObjSize,
    /// 'u' - 按使用率排序
    Use,
}

impl SortKey {
    /// 从字符解析排序键
    ///
    /// # 参数
    /// - `c`: 排序键字符
    ///
    /// # 返回值
    /// - `Some(SortKey)`: 有效的排序键
    /// - `None`: 无效字符
    ///
    /// # 示例
    /// ```
    /// use slabtop::types::SortKey;
    ///
    /// assert_eq!(SortKey::from_char('o'), Some(SortKey::NumObjs));
    /// assert_eq!(SortKey::from_char('a'), Some(SortKey::ActiveObjs));
    /// assert_eq!(SortKey::from_char('x'), None);
    /// ```
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'a' => Some(Self::ActiveObjs),
            'b' => Some(Self::ObjsPerSlab),
            'c' => Some(Self::CacheSize),
            'l' => Some(Self::NumSlabs),
            'v' => Some(Self::ActiveSlabs),
            'n' => Some(Self::Name),
            'o' => Some(Self::NumObjs),
            'p' => Some(Self::PagesPerSlab),
            's' => Some(Self::ObjSize),
            'u' => Some(Self::Use),
            _ => None,
        }
    }

    /// 获取排序键对应的字符
    ///
    /// # 返回值
    /// 排序键对应的单字符标识符
    pub fn to_char(self) -> char {
        match self {
            Self::ActiveObjs => 'a',
            Self::ObjsPerSlab => 'b',
            Self::CacheSize => 'c',
            Self::NumSlabs => 'l',
            Self::ActiveSlabs => 'v',
            Self::Name => 'n',
            Self::NumObjs => 'o',
            Self::PagesPerSlab => 'p',
            Self::ObjSize => 's',
            Self::Use => 'u',
        }
    }

    /// 获取所有有效的排序键字符
    ///
    /// # 返回值
    /// 包含所有有效排序键字符的静态切片
    pub fn all_chars() -> &'static [char] {
        &['a', 'b', 'c', 'l', 'v', 'n', 'o', 'p', 's', 'u']
    }
}

/// Slab 摘要统计
///
/// 包含所有 slab 缓存的汇总统计信息。
#[derive(Clone, Debug, Default)]
pub struct SlabSummary {
    /// 活跃 slab 数
    pub active_slabs: u64,
    /// slab 总数
    pub total_slabs: u64,
    /// 活跃对象数
    pub active_objs: u64,
    /// 对象总数
    pub total_objs: u64,
    /// 活跃大小（字节）
    pub active_size: u64,
    /// 总大小（字节）
    pub total_size: u64,
    /// 最小对象大小
    pub min_obj_size: u64,
    /// 平均对象大小
    pub avg_obj_size: u64,
    /// 最大对象大小
    pub max_obj_size: u64,
    /// 活跃缓存数（有活跃对象的缓存数量）
    pub active_caches: u64,
    /// 缓存总数
    pub total_caches: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== RunMode 测试 ====================

    #[test]
    fn test_run_mode_default() {
        assert_eq!(RunMode::default(), RunMode::Interactive);
    }

    #[test]
    fn test_run_mode_equality() {
        assert_eq!(RunMode::Interactive, RunMode::Interactive);
        assert_eq!(RunMode::Once, RunMode::Once);
        assert_ne!(RunMode::Interactive, RunMode::Once);
    }

    #[test]
    fn test_run_mode_clone() {
        let mode = RunMode::Once;
        let cloned = mode;
        assert_eq!(mode, cloned);
    }

    #[test]
    fn test_run_mode_debug() {
        let debug_str = format!("{:?}", RunMode::Interactive);
        assert!(debug_str.contains("Interactive"));
    }

    // ==================== SortKey 测试 ====================

    #[test]
    fn test_sort_key_default() {
        assert_eq!(SortKey::default(), SortKey::NumObjs);
    }

    #[test]
    fn test_sort_key_from_char_valid() {
        assert_eq!(SortKey::from_char('a'), Some(SortKey::ActiveObjs));
        assert_eq!(SortKey::from_char('b'), Some(SortKey::ObjsPerSlab));
        assert_eq!(SortKey::from_char('c'), Some(SortKey::CacheSize));
        assert_eq!(SortKey::from_char('l'), Some(SortKey::NumSlabs));
        assert_eq!(SortKey::from_char('v'), Some(SortKey::ActiveSlabs));
        assert_eq!(SortKey::from_char('n'), Some(SortKey::Name));
        assert_eq!(SortKey::from_char('o'), Some(SortKey::NumObjs));
        assert_eq!(SortKey::from_char('p'), Some(SortKey::PagesPerSlab));
        assert_eq!(SortKey::from_char('s'), Some(SortKey::ObjSize));
        assert_eq!(SortKey::from_char('u'), Some(SortKey::Use));
    }

    #[test]
    fn test_sort_key_from_char_invalid() {
        assert_eq!(SortKey::from_char('x'), None);
        assert_eq!(SortKey::from_char('A'), None); // 大写无效
        assert_eq!(SortKey::from_char('0'), None);
        assert_eq!(SortKey::from_char(' '), None);
        assert_eq!(SortKey::from_char('z'), None);
    }

    #[test]
    fn test_sort_key_to_char() {
        assert_eq!(SortKey::ActiveObjs.to_char(), 'a');
        assert_eq!(SortKey::ObjsPerSlab.to_char(), 'b');
        assert_eq!(SortKey::CacheSize.to_char(), 'c');
        assert_eq!(SortKey::NumSlabs.to_char(), 'l');
        assert_eq!(SortKey::ActiveSlabs.to_char(), 'v');
        assert_eq!(SortKey::Name.to_char(), 'n');
        assert_eq!(SortKey::NumObjs.to_char(), 'o');
        assert_eq!(SortKey::PagesPerSlab.to_char(), 'p');
        assert_eq!(SortKey::ObjSize.to_char(), 's');
        assert_eq!(SortKey::Use.to_char(), 'u');
    }

    #[test]
    fn test_sort_key_roundtrip() {
        // 测试 from_char 和 to_char 的往返一致性
        for &c in SortKey::all_chars() {
            let key = SortKey::from_char(c).expect("valid char should parse");
            assert_eq!(key.to_char(), c);
        }
    }

    #[test]
    fn test_sort_key_all_chars() {
        let chars = SortKey::all_chars();
        assert_eq!(chars.len(), 10);
        assert!(chars.contains(&'a'));
        assert!(chars.contains(&'b'));
        assert!(chars.contains(&'c'));
        assert!(chars.contains(&'l'));
        assert!(chars.contains(&'v'));
        assert!(chars.contains(&'n'));
        assert!(chars.contains(&'o'));
        assert!(chars.contains(&'p'));
        assert!(chars.contains(&'s'));
        assert!(chars.contains(&'u'));
    }

    #[test]
    fn test_sort_key_equality() {
        assert_eq!(SortKey::NumObjs, SortKey::NumObjs);
        assert_ne!(SortKey::NumObjs, SortKey::Name);
    }

    #[test]
    fn test_sort_key_clone() {
        let key = SortKey::CacheSize;
        let cloned = key;
        assert_eq!(key, cloned);
    }

    #[test]
    fn test_sort_key_debug() {
        let debug_str = format!("{:?}", SortKey::NumObjs);
        assert!(debug_str.contains("NumObjs"));
    }

    // ==================== SlabSummary 测试 ====================

    #[test]
    fn test_slab_summary_default() {
        let summary = SlabSummary::default();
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
    fn test_slab_summary_clone() {
        let summary = SlabSummary {
            active_slabs: 100,
            total_slabs: 200,
            active_objs: 1000,
            total_objs: 2000,
            active_size: 4096000,
            total_size: 8192000,
            min_obj_size: 32,
            avg_obj_size: 128,
            max_obj_size: 4096,
            active_caches: 50,
            total_caches: 100,
        };
        let cloned = summary.clone();
        assert_eq!(summary.active_slabs, cloned.active_slabs);
        assert_eq!(summary.total_slabs, cloned.total_slabs);
        assert_eq!(summary.active_objs, cloned.active_objs);
        assert_eq!(summary.total_objs, cloned.total_objs);
        assert_eq!(summary.active_size, cloned.active_size);
        assert_eq!(summary.total_size, cloned.total_size);
        assert_eq!(summary.min_obj_size, cloned.min_obj_size);
        assert_eq!(summary.avg_obj_size, cloned.avg_obj_size);
        assert_eq!(summary.max_obj_size, cloned.max_obj_size);
    }

    #[test]
    fn test_slab_summary_debug() {
        let summary = SlabSummary::default();
        let debug_str = format!("{:?}", summary);
        assert!(debug_str.contains("SlabSummary"));
        assert!(debug_str.contains("active_slabs"));
    }
}
