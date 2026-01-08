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

    /// 自定义格式 (-c/-C)：根据 RC 文件配置生成的自定义输出格式
    Custom,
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

/// RC 文件中可配置的字段
///
/// 定义 RC 文件中可以启用的所有字段类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RcField {
    /// 权限字段
    Perm,
    /// 偏移量字段
    Offset,
    /// 设备号字段
    Device,
    /// Inode 字段
    Inode,
    /// 大小字段
    Size,
    /// RSS 字段
    Rss,
    /// PSS 字段
    Pss,
    /// 共享干净页面字段
    SharedClean,
    /// 共享脏页面字段
    SharedDirty,
    /// 私有干净页面字段
    PrivateClean,
    /// 私有脏页面字段
    PrivateDirty,
    /// 被引用内存字段
    Referenced,
    /// 匿名内存字段
    Anonymous,
    /// 匿名大页字段
    AnonHugePages,
    /// 交换内存字段
    Swap,
    /// 内核页面大小字段
    KernelPageSize,
    /// MMU 页面大小字段
    MmuPageSize,
    /// 锁定内存字段
    Locked,
    /// 虚拟内存标志字段
    VmFlags,
    /// 映射名称字段
    Mapping,
}

impl RcField {
    /// 从字符串解析字段名
    ///
    /// 注意：此方法返回 Option<Self> 而不是 Result，因为未知字段应该被静默忽略。
    /// 这与 FromStr trait 的语义不同，因此我们使用自定义方法名。
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Perm" => Some(Self::Perm),
            "Offset" => Some(Self::Offset),
            "Device" => Some(Self::Device),
            "Inode" => Some(Self::Inode),
            "Size" => Some(Self::Size),
            "Rss" => Some(Self::Rss),
            "Pss" => Some(Self::Pss),
            "Shared_Clean" => Some(Self::SharedClean),
            "Shared_Dirty" => Some(Self::SharedDirty),
            "Private_Clean" => Some(Self::PrivateClean),
            "Private_Dirty" => Some(Self::PrivateDirty),
            "Referenced" => Some(Self::Referenced),
            "Anonymous" => Some(Self::Anonymous),
            "AnonHugePages" => Some(Self::AnonHugePages),
            "Swap" => Some(Self::Swap),
            "KernelPageSize" => Some(Self::KernelPageSize),
            "MMUPageSize" => Some(Self::MmuPageSize),
            "Locked" => Some(Self::Locked),
            "VmFlags" => Some(Self::VmFlags),
            "Mapping" => Some(Self::Mapping),
            _ => None,
        }
    }

    /// 转换为字符串（用于 RC 文件）
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Perm => "Perm",
            Self::Offset => "Offset",
            Self::Device => "Device",
            Self::Inode => "Inode",
            Self::Size => "Size",
            Self::Rss => "Rss",
            Self::Pss => "Pss",
            Self::SharedClean => "Shared_Clean",
            Self::SharedDirty => "Shared_Dirty",
            Self::PrivateClean => "Private_Clean",
            Self::PrivateDirty => "Private_Dirty",
            Self::Referenced => "Referenced",
            Self::Anonymous => "Anonymous",
            Self::AnonHugePages => "AnonHugePages",
            Self::Swap => "Swap",
            Self::KernelPageSize => "KernelPageSize",
            Self::MmuPageSize => "MMUPageSize",
            Self::Locked => "Locked",
            Self::VmFlags => "VmFlags",
            Self::Mapping => "Mapping",
        }
    }

    /// 返回列标题名称
    ///
    /// 返回与原生 pmap 相同的列标题名称。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pmap::types::RcField;
    ///
    /// assert_eq!(RcField::Perm.header_name(), "Perm");
    /// assert_eq!(RcField::SharedClean.header_name(), "Shared_Clean");
    /// assert_eq!(RcField::MmuPageSize.header_name(), "MMUPageSize");
    /// ```
    pub fn header_name(&self) -> &'static str {
        match self {
            Self::Perm => "Perm",
            Self::Offset => "Offset",
            Self::Device => "Device",
            Self::Inode => "Inode",
            Self::Size => "Size",
            Self::Rss => "Rss",
            Self::Pss => "Pss",
            Self::SharedClean => "Shared_Clean",
            Self::SharedDirty => "Shared_Dirty",
            Self::PrivateClean => "Private_Clean",
            Self::PrivateDirty => "Private_Dirty",
            Self::Referenced => "Referenced",
            Self::Anonymous => "Anonymous",
            Self::AnonHugePages => "AnonHugePages",
            Self::Swap => "Swap",
            Self::KernelPageSize => "KernelPageSize",
            Self::MmuPageSize => "MMUPageSize",
            Self::Locked => "Locked",
            Self::VmFlags => "VmFlags",
            Self::Mapping => "Mapping",
        }
    }

    /// 返回列宽
    ///
    /// 返回与原生 pmap 相同的列宽。
    /// 注意：Mapping 字段的列宽是动态的，这里返回 0 表示动态宽度。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pmap::types::RcField;
    ///
    /// assert_eq!(RcField::Perm.column_width(), 4);
    /// assert_eq!(RcField::Offset.column_width(), 8);
    /// assert_eq!(RcField::SharedClean.column_width(), 12);
    /// assert_eq!(RcField::Mapping.column_width(), 0); // 动态宽度
    /// ```
    pub fn column_width(&self) -> usize {
        match self {
            Self::Perm => 4,
            Self::Offset => 8,
            Self::Device => 6,
            Self::Inode => 6,
            Self::Size => 5,
            Self::Rss => 5,
            Self::Pss => 4,
            Self::SharedClean => 12,
            Self::SharedDirty => 12,
            Self::PrivateClean => 13,
            Self::PrivateDirty => 13,
            Self::Referenced => 10,
            Self::Anonymous => 9,
            Self::AnonHugePages => 13,
            Self::Swap => 4,
            Self::KernelPageSize => 14,
            Self::MmuPageSize => 11,
            Self::Locked => 6,
            Self::VmFlags => 20,
            Self::Mapping => 0, // 动态宽度
        }
    }

    /// 判断是否需要 smaps 数据
    ///
    /// 返回该字段是否需要从 /proc/PID/smaps 读取数据。
    /// 如果返回 false，则可以从 /proc/PID/maps 读取。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pmap::types::RcField;
    ///
    /// // 不需要 smaps 的字段
    /// assert!(!RcField::Perm.needs_smaps());
    /// assert!(!RcField::Offset.needs_smaps());
    /// assert!(!RcField::Device.needs_smaps());
    /// assert!(!RcField::Inode.needs_smaps());
    /// assert!(!RcField::Size.needs_smaps());
    /// assert!(!RcField::Mapping.needs_smaps());
    ///
    /// // 需要 smaps 的字段
    /// assert!(RcField::Rss.needs_smaps());
    /// assert!(RcField::Pss.needs_smaps());
    /// assert!(RcField::SharedClean.needs_smaps());
    /// assert!(RcField::VmFlags.needs_smaps());
    /// ```
    pub fn needs_smaps(&self) -> bool {
        match self {
            // 不需要 smaps 的字段（可以从 maps 获取）
            Self::Perm | Self::Offset | Self::Device | Self::Inode | Self::Size | Self::Mapping => {
                false
            }
            // 需要 smaps 的字段
            Self::Rss
            | Self::Pss
            | Self::SharedClean
            | Self::SharedDirty
            | Self::PrivateClean
            | Self::PrivateDirty
            | Self::Referenced
            | Self::Anonymous
            | Self::AnonHugePages
            | Self::Swap
            | Self::KernelPageSize
            | Self::MmuPageSize
            | Self::Locked
            | Self::VmFlags => true,
        }
    }

    /// 判断是否是左对齐字段
    ///
    /// 返回该字段是否应该左对齐。
    /// 大多数字段是右对齐的，只有 Perm 和 Mapping 是左对齐的。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pmap::types::RcField;
    ///
    /// assert!(RcField::Perm.is_left_aligned());
    /// assert!(RcField::Mapping.is_left_aligned());
    /// assert!(!RcField::Size.is_left_aligned());
    /// assert!(!RcField::Rss.is_left_aligned());
    /// ```
    pub fn is_left_aligned(&self) -> bool {
        matches!(self, Self::Perm | Self::Mapping)
    }
}

/// RC 文件配置
///
/// 从 RC 文件解析出的配置对象，包含启用的字段列表和显示选项。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RcConfig {
    /// 启用的字段列表（按顺序）
    pub enabled_fields: Vec<RcField>,
    /// 是否显示完整路径
    pub show_path: bool,
}

impl RcConfig {
    /// 检查是否需要 smaps 数据
    ///
    /// 如果启用的字段中有任何一个需要 smaps 数据，则返回 true。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pmap::types::{RcConfig, RcField};
    ///
    /// // 只有 maps 字段
    /// let config = RcConfig {
    ///     enabled_fields: vec![RcField::Perm, RcField::Size, RcField::Mapping],
    ///     show_path: false,
    /// };
    /// assert!(!config.needs_smaps());
    ///
    /// // 包含 smaps 字段
    /// let config = RcConfig {
    ///     enabled_fields: vec![RcField::Perm, RcField::Rss, RcField::Mapping],
    ///     show_path: false,
    /// };
    /// assert!(config.needs_smaps());
    /// ```
    pub fn needs_smaps(&self) -> bool {
        self.enabled_fields.iter().any(|f| f.needs_smaps())
    }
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

    /// RC 配置（当使用 -c/-C 选项时）
    pub rc_config: Option<RcConfig>,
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

    /// 设置 RC 配置
    pub fn with_rc_config(mut self, rc_config: Option<RcConfig>) -> Self {
        self.rc_config = rc_config;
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
            DisplayFormat::Custom,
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

        // 测试 Custom 变体
        let custom_debug = format!("{:?}", DisplayFormat::Custom);
        assert!(custom_debug.contains("Custom"));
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

    // ==================== RcField 测试 ====================

    #[test]
    fn test_rc_field_from_str() {
        assert_eq!(RcField::parse("Perm"), Some(RcField::Perm));
        assert_eq!(RcField::parse("Offset"), Some(RcField::Offset));
        assert_eq!(RcField::parse("Device"), Some(RcField::Device));
        assert_eq!(RcField::parse("Inode"), Some(RcField::Inode));
        assert_eq!(RcField::parse("Size"), Some(RcField::Size));
        assert_eq!(RcField::parse("Rss"), Some(RcField::Rss));
        assert_eq!(RcField::parse("Pss"), Some(RcField::Pss));
        assert_eq!(RcField::parse("Shared_Clean"), Some(RcField::SharedClean));
        assert_eq!(RcField::parse("Shared_Dirty"), Some(RcField::SharedDirty));
        assert_eq!(RcField::parse("Private_Clean"), Some(RcField::PrivateClean));
        assert_eq!(RcField::parse("Private_Dirty"), Some(RcField::PrivateDirty));
        assert_eq!(RcField::parse("Referenced"), Some(RcField::Referenced));
        assert_eq!(RcField::parse("Anonymous"), Some(RcField::Anonymous));
        assert_eq!(
            RcField::parse("AnonHugePages"),
            Some(RcField::AnonHugePages)
        );
        assert_eq!(RcField::parse("Swap"), Some(RcField::Swap));
        assert_eq!(
            RcField::parse("KernelPageSize"),
            Some(RcField::KernelPageSize)
        );
        assert_eq!(RcField::parse("MMUPageSize"), Some(RcField::MmuPageSize));
        assert_eq!(RcField::parse("Locked"), Some(RcField::Locked));
        assert_eq!(RcField::parse("VmFlags"), Some(RcField::VmFlags));
        assert_eq!(RcField::parse("Mapping"), Some(RcField::Mapping));
        assert_eq!(RcField::parse("Unknown"), None);
        assert_eq!(RcField::parse(""), None);
    }

    #[test]
    fn test_rc_field_as_str() {
        assert_eq!(RcField::Perm.as_str(), "Perm");
        assert_eq!(RcField::Offset.as_str(), "Offset");
        assert_eq!(RcField::Device.as_str(), "Device");
        assert_eq!(RcField::Inode.as_str(), "Inode");
        assert_eq!(RcField::Size.as_str(), "Size");
        assert_eq!(RcField::Rss.as_str(), "Rss");
        assert_eq!(RcField::Pss.as_str(), "Pss");
        assert_eq!(RcField::SharedClean.as_str(), "Shared_Clean");
        assert_eq!(RcField::SharedDirty.as_str(), "Shared_Dirty");
        assert_eq!(RcField::PrivateClean.as_str(), "Private_Clean");
        assert_eq!(RcField::PrivateDirty.as_str(), "Private_Dirty");
        assert_eq!(RcField::Referenced.as_str(), "Referenced");
        assert_eq!(RcField::Anonymous.as_str(), "Anonymous");
        assert_eq!(RcField::AnonHugePages.as_str(), "AnonHugePages");
        assert_eq!(RcField::Swap.as_str(), "Swap");
        assert_eq!(RcField::KernelPageSize.as_str(), "KernelPageSize");
        assert_eq!(RcField::MmuPageSize.as_str(), "MMUPageSize");
        assert_eq!(RcField::Locked.as_str(), "Locked");
        assert_eq!(RcField::VmFlags.as_str(), "VmFlags");
        assert_eq!(RcField::Mapping.as_str(), "Mapping");
    }

    #[test]
    fn test_rc_field_roundtrip() {
        // 测试所有字段的往返转换
        let fields = [
            RcField::Perm,
            RcField::Offset,
            RcField::Device,
            RcField::Inode,
            RcField::Size,
            RcField::Rss,
            RcField::Pss,
            RcField::SharedClean,
            RcField::SharedDirty,
            RcField::PrivateClean,
            RcField::PrivateDirty,
            RcField::Referenced,
            RcField::Anonymous,
            RcField::AnonHugePages,
            RcField::Swap,
            RcField::KernelPageSize,
            RcField::MmuPageSize,
            RcField::Locked,
            RcField::VmFlags,
            RcField::Mapping,
        ];

        for field in &fields {
            let str_repr = field.as_str();
            let parsed = RcField::parse(str_repr);
            assert_eq!(parsed, Some(*field), "Roundtrip failed for {:?}", field);
        }
    }

    // ==================== RcConfig 测试 ====================

    #[test]
    fn test_rc_config_default() {
        let config = RcConfig::default();
        assert!(config.enabled_fields.is_empty());
        assert!(!config.show_path);
    }

    #[test]
    fn test_rc_config_with_fields() {
        let config = RcConfig {
            enabled_fields: vec![RcField::Rss, RcField::Pss, RcField::Size],
            show_path: true,
        };

        assert_eq!(config.enabled_fields.len(), 3);
        assert_eq!(config.enabled_fields[0], RcField::Rss);
        assert_eq!(config.enabled_fields[1], RcField::Pss);
        assert_eq!(config.enabled_fields[2], RcField::Size);
        assert!(config.show_path);
    }

    #[test]
    fn test_config_with_rc_config() {
        let rc_config = RcConfig {
            enabled_fields: vec![RcField::Rss, RcField::Pss],
            show_path: true,
        };

        let config = Config::new()
            .with_pids(vec![1234])
            .with_format(DisplayFormat::Custom)
            .with_rc_config(Some(rc_config.clone()));

        assert_eq!(config.format, DisplayFormat::Custom);
        assert!(config.rc_config.is_some());
        let stored_rc = config.rc_config.unwrap();
        assert_eq!(stored_rc.enabled_fields.len(), 2);
        assert!(stored_rc.show_path);
    }

    #[test]
    fn test_config_default_rc_config_is_none() {
        let config = Config::default();
        assert!(config.rc_config.is_none());
    }

    // ==================== RcField 列信息方法测试 ====================

    #[test]
    fn test_rc_field_header_name() {
        assert_eq!(RcField::Perm.header_name(), "Perm");
        assert_eq!(RcField::Offset.header_name(), "Offset");
        assert_eq!(RcField::Device.header_name(), "Device");
        assert_eq!(RcField::Inode.header_name(), "Inode");
        assert_eq!(RcField::Size.header_name(), "Size");
        assert_eq!(RcField::Rss.header_name(), "Rss");
        assert_eq!(RcField::Pss.header_name(), "Pss");
        assert_eq!(RcField::SharedClean.header_name(), "Shared_Clean");
        assert_eq!(RcField::SharedDirty.header_name(), "Shared_Dirty");
        assert_eq!(RcField::PrivateClean.header_name(), "Private_Clean");
        assert_eq!(RcField::PrivateDirty.header_name(), "Private_Dirty");
        assert_eq!(RcField::Referenced.header_name(), "Referenced");
        assert_eq!(RcField::Anonymous.header_name(), "Anonymous");
        assert_eq!(RcField::AnonHugePages.header_name(), "AnonHugePages");
        assert_eq!(RcField::Swap.header_name(), "Swap");
        assert_eq!(RcField::KernelPageSize.header_name(), "KernelPageSize");
        assert_eq!(RcField::MmuPageSize.header_name(), "MMUPageSize");
        assert_eq!(RcField::Locked.header_name(), "Locked");
        assert_eq!(RcField::VmFlags.header_name(), "VmFlags");
        assert_eq!(RcField::Mapping.header_name(), "Mapping");
    }

    #[test]
    fn test_rc_field_column_width() {
        assert_eq!(RcField::Perm.column_width(), 4);
        assert_eq!(RcField::Offset.column_width(), 8);
        assert_eq!(RcField::Device.column_width(), 6);
        assert_eq!(RcField::Inode.column_width(), 6);
        assert_eq!(RcField::Size.column_width(), 5);
        assert_eq!(RcField::Rss.column_width(), 5);
        assert_eq!(RcField::Pss.column_width(), 4);
        assert_eq!(RcField::SharedClean.column_width(), 12);
        assert_eq!(RcField::SharedDirty.column_width(), 12);
        assert_eq!(RcField::PrivateClean.column_width(), 13);
        assert_eq!(RcField::PrivateDirty.column_width(), 13);
        assert_eq!(RcField::Referenced.column_width(), 10);
        assert_eq!(RcField::Anonymous.column_width(), 9);
        assert_eq!(RcField::AnonHugePages.column_width(), 13);
        assert_eq!(RcField::Swap.column_width(), 4);
        assert_eq!(RcField::KernelPageSize.column_width(), 14);
        assert_eq!(RcField::MmuPageSize.column_width(), 11);
        assert_eq!(RcField::Locked.column_width(), 6);
        assert_eq!(RcField::VmFlags.column_width(), 20);
        assert_eq!(RcField::Mapping.column_width(), 0); // 动态宽度
    }

    #[test]
    fn test_rc_field_needs_smaps() {
        // 不需要 smaps 的字段
        assert!(!RcField::Perm.needs_smaps());
        assert!(!RcField::Offset.needs_smaps());
        assert!(!RcField::Device.needs_smaps());
        assert!(!RcField::Inode.needs_smaps());
        assert!(!RcField::Size.needs_smaps());
        assert!(!RcField::Mapping.needs_smaps());

        // 需要 smaps 的字段
        assert!(RcField::Rss.needs_smaps());
        assert!(RcField::Pss.needs_smaps());
        assert!(RcField::SharedClean.needs_smaps());
        assert!(RcField::SharedDirty.needs_smaps());
        assert!(RcField::PrivateClean.needs_smaps());
        assert!(RcField::PrivateDirty.needs_smaps());
        assert!(RcField::Referenced.needs_smaps());
        assert!(RcField::Anonymous.needs_smaps());
        assert!(RcField::AnonHugePages.needs_smaps());
        assert!(RcField::Swap.needs_smaps());
        assert!(RcField::KernelPageSize.needs_smaps());
        assert!(RcField::MmuPageSize.needs_smaps());
        assert!(RcField::Locked.needs_smaps());
        assert!(RcField::VmFlags.needs_smaps());
    }

    #[test]
    fn test_rc_field_is_left_aligned() {
        // 左对齐字段
        assert!(RcField::Perm.is_left_aligned());
        assert!(RcField::Mapping.is_left_aligned());

        // 右对齐字段
        assert!(!RcField::Offset.is_left_aligned());
        assert!(!RcField::Device.is_left_aligned());
        assert!(!RcField::Inode.is_left_aligned());
        assert!(!RcField::Size.is_left_aligned());
        assert!(!RcField::Rss.is_left_aligned());
        assert!(!RcField::Pss.is_left_aligned());
        assert!(!RcField::SharedClean.is_left_aligned());
        assert!(!RcField::SharedDirty.is_left_aligned());
        assert!(!RcField::PrivateClean.is_left_aligned());
        assert!(!RcField::PrivateDirty.is_left_aligned());
        assert!(!RcField::Referenced.is_left_aligned());
        assert!(!RcField::Anonymous.is_left_aligned());
        assert!(!RcField::AnonHugePages.is_left_aligned());
        assert!(!RcField::Swap.is_left_aligned());
        assert!(!RcField::KernelPageSize.is_left_aligned());
        assert!(!RcField::MmuPageSize.is_left_aligned());
        assert!(!RcField::Locked.is_left_aligned());
        assert!(!RcField::VmFlags.is_left_aligned());
    }

    // ==================== RcConfig::needs_smaps() 测试 ====================

    #[test]
    fn test_rc_config_needs_smaps_empty() {
        let config = RcConfig::default();
        assert!(!config.needs_smaps());
    }

    #[test]
    fn test_rc_config_needs_smaps_only_maps_fields() {
        let config = RcConfig {
            enabled_fields: vec![RcField::Perm, RcField::Size, RcField::Mapping],
            show_path: false,
        };
        assert!(!config.needs_smaps());
    }

    #[test]
    fn test_rc_config_needs_smaps_with_smaps_fields() {
        let config = RcConfig {
            enabled_fields: vec![RcField::Perm, RcField::Rss, RcField::Mapping],
            show_path: false,
        };
        assert!(config.needs_smaps());
    }

    #[test]
    fn test_rc_config_needs_smaps_all_smaps_fields() {
        let config = RcConfig {
            enabled_fields: vec![
                RcField::Rss,
                RcField::Pss,
                RcField::SharedClean,
                RcField::VmFlags,
            ],
            show_path: false,
        };
        assert!(config.needs_smaps());
    }
}
