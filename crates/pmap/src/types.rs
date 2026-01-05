//! 核心类型定义
//!
//! 本模块定义了 pmap 使用的所有核心数据类型。

use crate::error::{PmapError, Result};

/// 显示格式
///
/// 定义 pmap 支持的不同输出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DisplayFormat {
    /// 默认格式：地址范围、大小、权限、映射名称
    #[default]
    Default,

    /// 扩展格式 (-x)：包含 RSS、Dirty 等信息
    Extended,

    /// 详细格式 (-X)：根据 /proc/PID/smaps 显示详细信息
    Detailed,

    /// 完整格式 (-XX)：显示内核提供的所有信息
    Everything,

    /// 设备格式 (-d)：显示设备号和 inode
    Device,
}

/// 地址范围
///
/// 用于过滤内存映射的地址范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddressRange {
    /// 起始地址（包含）
    pub low: u64,

    /// 结束地址（包含），None 表示无上限
    pub high: Option<u64>,
}

impl AddressRange {
    /// 创建新的地址范围
    ///
    /// # 参数
    ///
    /// - `low`: 起始地址
    /// - `high`: 结束地址（可选）
    pub fn new(low: u64, high: Option<u64>) -> Self {
        Self { low, high }
    }

    /// 从字符串解析地址范围
    ///
    /// 支持的格式：
    /// - `low`: 只有起始地址，high 默认等于 low（精确匹配）
    /// - `low,high`: 起始地址和结束地址
    ///
    /// 地址可以是十进制或十六进制（以 0x 或 0X 开头）。
    ///
    /// # 参数
    ///
    /// - `s`: 要解析的字符串
    ///
    /// # 返回值
    ///
    /// 成功返回 AddressRange，失败返回 PmapError::Parse。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pmap::types::AddressRange;
    ///
    /// // 只有起始地址（high 默认等于 low，精确匹配）
    /// let range = AddressRange::parse("0x1000").unwrap();
    /// assert_eq!(range.low, 0x1000);
    /// assert_eq!(range.high, Some(0x1000));
    ///
    /// // 起始和结束地址
    /// let range = AddressRange::parse("0x1000,0x2000").unwrap();
    /// assert_eq!(range.low, 0x1000);
    /// assert_eq!(range.high, Some(0x2000));
    ///
    /// // 十进制地址
    /// let range = AddressRange::parse("4096,8192").unwrap();
    /// assert_eq!(range.low, 4096);
    /// assert_eq!(range.high, Some(8192));
    /// ```
    pub fn parse(s: &str) -> Result<Self> {
        let parts: Vec<&str> = s.split(',').collect();

        match parts.len() {
            1 => {
                let low = Self::parse_address(parts[0])?;
                // 原生 pmap 行为：只指定 low 时，high 默认等于 low（精确匹配）
                Ok(Self::new(low, Some(low)))
            }
            2 => {
                let low = Self::parse_address(parts[0])?;
                let high = Self::parse_address(parts[1])?;
                Ok(Self::new(low, Some(high)))
            }
            _ => Err(PmapError::Parse(format!(
                "invalid address range format: '{}' (expected 'low' or 'low,high')",
                s
            ))),
        }
    }

    /// 解析单个地址
    ///
    /// 支持十进制和十六进制（0x 或 0X 前缀）格式。
    fn parse_address(s: &str) -> Result<u64> {
        let s = s.trim();
        if s.is_empty() {
            return Err(PmapError::Parse("empty address".to_string()));
        }

        let (radix, num_str) = if s.starts_with("0x") || s.starts_with("0X") {
            (16, &s[2..])
        } else {
            (10, s)
        };

        u64::from_str_radix(num_str, radix)
            .map_err(|e| PmapError::Parse(format!("invalid address '{}': {}", s, e)))
    }

    /// 检查给定地址是否在范围内
    ///
    /// # 参数
    ///
    /// - `addr`: 要检查的地址
    ///
    /// # 返回值
    ///
    /// 如果地址在范围内返回 true，否则返回 false。
    pub fn contains(&self, addr: u64) -> bool {
        if addr < self.low {
            return false;
        }

        match self.high {
            Some(high) => addr <= high,
            None => true,
        }
    }
}

/// RC 文件选项
///
/// 定义如何处理配置文件（RC 文件）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RcOption {
    /// 不使用 RC 文件
    #[default]
    None,

    /// 读取默认 RC 文件
    Read,

    /// 从指定文件读取 RC
    ReadFrom(String),

    /// 创建新的默认 RC 文件
    Create,

    /// 创建新的 RC 文件到指定路径
    CreateTo(String),
}

/// 内存映射信息
///
/// 表示一个内存映射区域的完整信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryMapping {
    /// 起始地址
    pub address_start: u64,

    /// 结束地址
    pub address_end: u64,

    /// 权限字符串（如 "r-xp"）
    pub perms: String,

    /// 文件偏移量
    pub offset: u64,

    /// 设备号（如 "08:02"）
    pub dev: String,

    /// Inode 号
    pub inode: u64,

    /// 映射的文件路径或特殊标记
    pub pathname: String,

    /// 映射大小（KB）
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

impl MemoryMapping {
    /// 计算映射区域的大小（字节）
    pub fn size_bytes(&self) -> u64 {
        self.address_end.saturating_sub(self.address_start)
    }

    /// 计算映射区域的大小（KB）
    pub fn size_kb(&self) -> u64 {
        self.size_bytes() / 1024
    }
}

/// 内存映射统计总计
///
/// 用于汇总所有内存映射的统计信息。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MappingTotals {
    /// 总映射大小（KB）
    pub total_size: u64,

    /// 总常驻内存（KB）
    pub total_rss: u64,

    /// 总按比例共享内存（KB）
    pub total_pss: u64,

    /// 总 PSS 脏页面（KB）
    pub total_pss_dirty: u64,

    /// 总共享干净页面（KB）
    pub total_shared_clean: u64,

    /// 总共享脏页面（KB）
    pub total_shared_dirty: u64,

    /// 总私有干净页面（KB）
    pub total_private_clean: u64,

    /// 总私有脏页面（KB）
    pub total_private_dirty: u64,

    /// 总被引用内存（KB）
    pub total_referenced: u64,

    /// 总匿名内存（KB）
    pub total_anonymous: u64,

    /// 总 KSM 内存（KB）
    pub total_ksm: u64,

    /// 总延迟释放内存（KB）
    pub total_lazy_free: u64,

    /// 总共享内存大页映射（KB）
    pub total_shmem_pmd_mapped: u64,

    /// 总文件大页映射（KB）
    pub total_file_pmd_mapped: u64,

    /// 总共享大页（KB）
    pub total_shared_hugetlb: u64,

    /// 总私有大页（KB）
    pub total_private_hugetlb: u64,

    /// 总交换内存（KB）
    pub total_swap: u64,

    /// 总交换 PSS（KB）
    pub total_swap_pss: u64,

    /// 总内核页面大小（KB）
    pub total_kernel_page_size: u64,

    /// 总 MMU 页面大小（KB）
    pub total_mmu_page_size: u64,

    /// 总锁定内存（KB）
    pub total_locked: u64,

    /// 总 THP 符合条件的映射数量
    pub total_thp_eligible: u64,

    /// 映射数量
    pub count: usize,
}

impl MappingTotals {
    /// 创建新的空统计
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加一个映射到统计中
    pub fn add_mapping(&mut self, mapping: &MemoryMapping) {
        self.total_size += mapping.size;
        self.total_rss += mapping.rss;
        self.total_pss += mapping.pss;
        self.total_pss_dirty += mapping.pss_dirty;
        self.total_shared_clean += mapping.shared_clean;
        self.total_shared_dirty += mapping.shared_dirty;
        self.total_private_clean += mapping.private_clean;
        self.total_private_dirty += mapping.private_dirty;
        self.total_referenced += mapping.referenced;
        self.total_anonymous += mapping.anonymous;
        self.total_ksm += mapping.ksm;
        self.total_lazy_free += mapping.lazy_free;
        self.total_shmem_pmd_mapped += mapping.shmem_pmd_mapped;
        self.total_file_pmd_mapped += mapping.file_pmd_mapped;
        self.total_shared_hugetlb += mapping.shared_hugetlb;
        self.total_private_hugetlb += mapping.private_hugetlb;
        self.total_swap += mapping.swap;
        self.total_swap_pss += mapping.swap_pss;
        self.total_kernel_page_size += mapping.kernel_page_size;
        self.total_mmu_page_size += mapping.mmu_page_size;
        self.total_locked += mapping.locked;
        self.total_thp_eligible += mapping.thp_eligible;
        self.count += 1;
    }
}

/// pmap 配置
///
/// 包含 pmap 运行所需的所有配置选项。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Config {
    /// 要查询的进程 ID 列表
    pub pids: Vec<i32>,

    /// 显示格式
    pub format: DisplayFormat,

    /// 是否显示完整路径
    pub show_path: bool,

    /// 是否安静模式（不显示头部和尾部）
    pub quiet: bool,

    /// 地址范围过滤（可选）
    pub range: Option<AddressRange>,

    /// RC 文件选项
    pub rc_option: RcOption,
}

impl Config {
    /// 创建新的配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置进程 ID 列表
    pub fn with_pids(mut self, pids: Vec<i32>) -> Self {
        self.pids = pids;
        self
    }

    /// 设置显示格式
    pub fn with_format(mut self, format: DisplayFormat) -> Self {
        self.format = format;
        self
    }

    /// 设置是否显示完整路径
    pub fn with_show_path(mut self, show_path: bool) -> Self {
        self.show_path = show_path;
        self
    }

    /// 设置是否安静模式
    pub fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// 设置地址范围过滤
    pub fn with_range(mut self, range: Option<AddressRange>) -> Self {
        self.range = range;
        self
    }

    /// 设置 RC 文件选项
    pub fn with_rc_option(mut self, rc_option: RcOption) -> Self {
        self.rc_option = rc_option;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_format_variants() {
        // 测试默认值
        assert_eq!(DisplayFormat::default(), DisplayFormat::Default);

        // 测试所有变体都能正确创建
        let formats = vec![
            DisplayFormat::Default,
            DisplayFormat::Extended,
            DisplayFormat::Detailed,
            DisplayFormat::Everything,
            DisplayFormat::Device,
        ];

        // 验证每个格式都是唯一的
        for (i, format1) in formats.iter().enumerate() {
            for (j, format2) in formats.iter().enumerate() {
                if i == j {
                    assert_eq!(format1, format2);
                } else {
                    assert_ne!(format1, format2);
                }
            }
        }

        // 测试 Clone 和 Copy
        let format = DisplayFormat::Extended;
        let cloned = format.clone();
        let copied = format;
        assert_eq!(format, cloned);
        assert_eq!(format, copied);

        // 测试 Debug
        let debug_str = format!("{:?}", DisplayFormat::Default);
        assert!(debug_str.contains("Default"));
    }

    // ==================== AddressRange::parse() 测试 ====================

    #[test]
    fn test_address_range_parse_hex_only_low() {
        let range = AddressRange::parse("0x1000").unwrap();
        assert_eq!(range.low, 0x1000);
        // 原生 pmap 行为：只指定 low 时，high 默认等于 low（精确匹配）
        assert_eq!(range.high, Some(0x1000));
    }

    #[test]
    fn test_address_range_parse_hex_uppercase() {
        let range = AddressRange::parse("0X1000").unwrap();
        assert_eq!(range.low, 0x1000);
        // 原生 pmap 行为：只指定 low 时，high 默认等于 low（精确匹配）
        assert_eq!(range.high, Some(0x1000));
    }

    #[test]
    fn test_address_range_parse_hex_with_high() {
        let range = AddressRange::parse("0x1000,0x2000").unwrap();
        assert_eq!(range.low, 0x1000);
        assert_eq!(range.high, Some(0x2000));
    }

    #[test]
    fn test_address_range_parse_decimal_only_low() {
        let range = AddressRange::parse("4096").unwrap();
        assert_eq!(range.low, 4096);
        // 原生 pmap 行为：只指定 low 时，high 默认等于 low（精确匹配）
        assert_eq!(range.high, Some(4096));
    }

    #[test]
    fn test_address_range_parse_decimal_with_high() {
        let range = AddressRange::parse("4096,8192").unwrap();
        assert_eq!(range.low, 4096);
        assert_eq!(range.high, Some(8192));
    }

    #[test]
    fn test_address_range_parse_mixed_formats() {
        let range = AddressRange::parse("0x1000,8192").unwrap();
        assert_eq!(range.low, 0x1000);
        assert_eq!(range.high, Some(8192));
    }

    #[test]
    fn test_address_range_parse_with_whitespace() {
        let range = AddressRange::parse(" 0x1000 , 0x2000 ").unwrap();
        assert_eq!(range.low, 0x1000);
        assert_eq!(range.high, Some(0x2000));
    }

    #[test]
    fn test_address_range_parse_empty_error() {
        let result = AddressRange::parse("");
        assert!(result.is_err());
    }

    #[test]
    fn test_address_range_parse_invalid_format_error() {
        let result = AddressRange::parse("0x1000,0x2000,0x3000");
        assert!(result.is_err());
    }

    #[test]
    fn test_address_range_parse_invalid_hex_error() {
        let result = AddressRange::parse("0xGGGG");
        assert!(result.is_err());
    }

    #[test]
    fn test_address_range_parse_invalid_decimal_error() {
        let result = AddressRange::parse("abc");
        assert!(result.is_err());
    }

    // ==================== AddressRange::contains() 测试 ====================

    #[test]
    fn test_address_range_contains() {
        let range = AddressRange::new(0x1000, Some(0x2000));

        assert!(!range.contains(0x0FFF));
        assert!(range.contains(0x1000));
        assert!(range.contains(0x1500));
        assert!(range.contains(0x2000));
        assert!(!range.contains(0x2001));
    }

    #[test]
    fn test_address_range_no_high() {
        let range = AddressRange::new(0x1000, None);

        assert!(!range.contains(0x0FFF));
        assert!(range.contains(0x1000));
        assert!(range.contains(0xFFFFFFFF));
        assert!(range.contains(u64::MAX));
    }

    // ==================== Config 测试 ====================

    #[test]
    fn test_config_default() {
        let config = Config::default();

        assert!(config.pids.is_empty());
        assert_eq!(config.format, DisplayFormat::Default);
        assert!(!config.show_path);
        assert!(!config.quiet);
        assert!(config.range.is_none());
        assert_eq!(config.rc_option, RcOption::None);
    }

    #[test]
    fn test_memory_mapping_size_calculation() {
        let mapping = MemoryMapping {
            address_start: 0x00400000,
            address_end: 0x00452000,
            perms: "r-xp".to_string(),
            offset: 0,
            dev: "08:02".to_string(),
            inode: 173521,
            pathname: "/usr/bin/bash".to_string(),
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

        // 0x00452000 - 0x00400000 = 0x52000 = 335872 bytes
        assert_eq!(mapping.size_bytes(), 335872);
        // 335872 / 1024 = 328 KB
        assert_eq!(mapping.size_kb(), 328);
    }

    #[test]
    fn test_mapping_totals_add() {
        let mut totals = MappingTotals::new();

        let mapping = MemoryMapping {
            address_start: 0x00400000,
            address_end: 0x00452000,
            perms: "r-xp".to_string(),
            offset: 0,
            dev: "08:02".to_string(),
            inode: 173521,
            pathname: "/usr/bin/bash".to_string(),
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

        totals.add_mapping(&mapping);

        assert_eq!(totals.total_size, 328);
        assert_eq!(totals.total_rss, 296);
        assert_eq!(totals.total_pss, 296);
        assert_eq!(totals.count, 1);
    }

    #[test]
    fn test_config_builder() {
        let config = Config::new()
            .with_pids(vec![1, 2, 3])
            .with_format(DisplayFormat::Extended)
            .with_show_path(true)
            .with_quiet(true);

        assert_eq!(config.pids, vec![1, 2, 3]);
        assert_eq!(config.format, DisplayFormat::Extended);
        assert!(config.show_path);
        assert!(config.quiet);
    }
}
