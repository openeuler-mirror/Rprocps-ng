//! 输出格式化模块
//!
//! 本模块负责将内存映射数据格式化为不同的输出格式。
//! 支持多种显示格式：默认、扩展、详细、完整和设备格式。

use crate::types::{DisplayFormat, MemoryMapping, MappingTotals};

// 格式化常量
/// 地址字段宽度（16位十六进制）
const ADDR_WIDTH: usize = 16;

/// 大小字段宽度（KB）
const SIZE_WIDTH: usize = 7;

/// 权限字段宽度
const PERMS_WIDTH: usize = 5;

/// RSS 字段宽度
const RSS_WIDTH: usize = 7;

/// Dirty 字段宽度
const DIRTY_WIDTH: usize = 7;

/// 设备号字段宽度
const DEVICE_WIDTH: usize = 9;

/// 偏移量字段宽度
const OFFSET_WIDTH: usize = 16;

/// 输出格式化器
///
/// 负责将内存映射数据格式化为不同的输出格式。
///
/// # 示例
///
/// ```
/// use pmap::formatter::OutputFormatter;
/// use pmap::types::DisplayFormat;
///
/// let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
/// ```
pub struct OutputFormatter {
    /// 显示格式
    format: DisplayFormat,
    
    /// 是否显示完整路径
    show_path: bool,
    
    /// 是否安静模式（不显示头部和尾部）
    quiet: bool,
}

impl OutputFormatter {
    /// 创建新的输出格式化器
    ///
    /// # 参数
    ///
    /// - `format`: 显示格式
    /// - `show_path`: 是否显示完整路径
    /// - `quiet`: 是否安静模式
    ///
    /// # 示例
    ///
    /// ```
    /// use pmap::formatter::OutputFormatter;
    /// use pmap::types::DisplayFormat;
    ///
    /// let formatter = OutputFormatter::new(DisplayFormat::Extended, true, false);
    /// ```
    pub fn new(format: DisplayFormat, show_path: bool, quiet: bool) -> Self {
        Self {
            format,
            show_path,
            quiet,
        }
    }
    
    /// 格式化内存映射输出
    ///
    /// 根据配置的格式类型，将内存映射数据格式化为字符串输出。
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    /// - `mappings`: 内存映射列表
    ///
    /// # 返回值
    ///
    /// 格式化后的字符串输出
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use pmap::formatter::OutputFormatter;
    /// use pmap::types::{DisplayFormat, MemoryMapping};
    ///
    /// let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
    /// let mappings = vec![]; // 实际的内存映射数据
    /// let output = formatter.format(1234, &mappings);
    /// println!("{}", output);
    /// ```
    pub fn format(&self, pid: i32, mappings: &[MemoryMapping]) -> String {
        match self.format {
            DisplayFormat::Default => self.format_default(pid, mappings),
            DisplayFormat::Extended => self.format_extended(pid, mappings),
            DisplayFormat::Detailed => self.format_detailed(pid, mappings),
            DisplayFormat::Everything => self.format_everything(pid, mappings),
            DisplayFormat::Device => self.format_device(pid, mappings),
        }
    }
    
    /// 格式化默认格式输出
    fn format_default(&self, pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();
        
        // 输出头部（除非是安静模式）
        if !self.quiet {
            output.push_str(&self.format_header_default(pid));
        }
        
        // 输出每个映射
        for mapping in mappings {
            output.push_str(&self.format_mapping_default(mapping));
        }
        
        // 输出尾部（除非是安静模式）
        if !self.quiet {
            let totals = self.calculate_totals(mappings);
            output.push_str(&self.format_footer_default(&totals));
        }
        
        output
    }
    
    /// 格式化默认格式的头部
    fn format_header_default(&self, pid: i32) -> String {
        // 格式: "1234:   /usr/bin/bash\n"
        // 注意：这里我们暂时不显示进程名，因为需要从 /proc/[pid]/cmdline 读取
        format!("{}:   \n", pid)
    }
    
    /// 格式化默认格式的单个映射
    fn format_mapping_default(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = self.format_size(mapping.size);
        let perms = self.format_perms(&mapping.perms);
        let pathname = if self.show_path {
            &mapping.pathname
        } else {
            // 只显示文件名，不显示完整路径
            mapping.pathname.rsplit('/').next().unwrap_or(&mapping.pathname)
        };
        
        format!("{} {} {} {}\n", addr, size, perms, pathname)
    }
    
    /// 格式化默认格式的尾部
    fn format_footer_default(&self, totals: &MappingTotals) -> String {
        let size = self.format_size(totals.total_size);
        format!(" total            {}\n", size)
    }
    
    /// 计算映射总计
    fn calculate_totals(&self, mappings: &[MemoryMapping]) -> MappingTotals {
        let mut totals = MappingTotals::new();
        for mapping in mappings {
            totals.add_mapping(mapping);
        }
        totals
    }
    
    /// 格式化地址（16位十六进制）
    fn format_address(&self, addr: u64) -> String {
        format!("{:016x}", addr)
    }
    
    /// 格式化大小（KB，右对齐）
    fn format_size(&self, kb: u64) -> String {
        format!("{:>7}K", kb)
    }
    
    /// 格式化权限（5字符）
    fn format_perms(&self, perms: &str) -> String {
        // 确保权限字符串是 5 个字符
        // 格式: rwxp- 或 r-x-- 等
        if perms.len() >= 4 {
            // 标准格式是 4 个字符（rwxp），我们需要 5 个字符
            // 添加一个额外的 - 来匹配 procps-ng 的格式
            let mut result = String::with_capacity(5);
            for (i, c) in perms.chars().take(4).enumerate() {
                result.push(c);
                if i == 2 {
                    // 在第3个字符后添加一个 -
                    result.push('-');
                }
            }
            // 如果结果不足 5 个字符，用 - 填充
            while result.len() < 5 {
                result.push('-');
            }
            result
        } else {
            format!("{:5}", perms)
        }
    }
    
    /// 格式化扩展格式输出
    fn format_extended(&self, pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();
        
        // 输出头部（除非是安静模式）
        if !self.quiet {
            output.push_str(&self.format_header_extended(pid));
        }
        
        // 输出每个映射
        for mapping in mappings {
            output.push_str(&self.format_mapping_extended(mapping));
        }
        
        // 输出尾部（除非是安静模式）
        if !self.quiet {
            let totals = self.calculate_totals(mappings);
            output.push_str(&self.format_footer_extended(&totals));
        }
        
        output
    }
    
    /// 格式化扩展格式的头部
    fn format_header_extended(&self, pid: i32) -> String {
        let mut output = String::new();
        // 第一行：PID 和进程名
        output.push_str(&format!("{}:   \n", pid));
        // 第二行：列标题
        output.push_str("Address           Kbytes     RSS   Dirty Mode  Mapping\n");
        output
    }
    
    /// 格式化扩展格式的单个映射
    fn format_mapping_extended(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = format!("{:>7}", mapping.size);
        let rss = format!("{:>7}", mapping.rss);
        // Dirty = private_dirty + shared_dirty
        let dirty = mapping.private_dirty + mapping.shared_dirty;
        let dirty_str = format!("{:>7}", dirty);
        let perms = self.format_perms(&mapping.perms);
        let pathname = if self.show_path {
            &mapping.pathname
        } else {
            mapping.pathname.rsplit('/').next().unwrap_or(&mapping.pathname)
        };
        
        format!("{} {} {} {} {} {}\n", addr, size, rss, dirty_str, perms, pathname)
    }
    
    /// 格式化扩展格式的尾部
    fn format_footer_extended(&self, totals: &MappingTotals) -> String {
        let mut output = String::new();
        // 分隔线
        output.push_str("----------------  ------  ------  ------\n");
        // 总计行
        let size = format!("{:>7}", totals.total_size);
        let rss = format!("{:>7}", totals.total_rss);
        let dirty = totals.total_private_dirty + totals.total_shared_dirty;
        let dirty_str = format!("{:>7}", dirty);
        output.push_str(&format!("total kB          {} {} {}\n", size, rss, dirty_str));
        output
    }
    
    /// 格式化详细格式输出
    fn format_detailed(&self, pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();
        
        // 输出头部（除非是安静模式）
        if !self.quiet {
            output.push_str(&self.format_header_detailed(pid));
        }
        
        // 输出每个映射
        for mapping in mappings {
            output.push_str(&self.format_mapping_detailed(mapping));
        }
        
        // 输出尾部（除非是安静模式）
        if !self.quiet {
            let totals = self.calculate_totals(mappings);
            output.push_str(&self.format_footer_detailed(&totals));
        }
        
        output
    }
    
    /// 格式化详细格式的头部
    fn format_header_detailed(&self, pid: i32) -> String {
        let mut output = String::new();
        // 第一行：PID 和进程名
        output.push_str(&format!("{}:   \n", pid));
        // 第二行：列标题
        output.push_str("Address           Kbytes     RSS     PSS Shared_Clean Shared_Dirty Private_Clean Private_Dirty Referenced Anonymous Swap Mode  Mapping\n");
        output
    }
    
    /// 格式化详细格式的单个映射
    fn format_mapping_detailed(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = format!("{:>7}", mapping.size);
        let rss = format!("{:>7}", mapping.rss);
        let pss = format!("{:>7}", mapping.pss);
        let shared_clean = format!("{:>12}", mapping.shared_clean);
        let shared_dirty = format!("{:>12}", mapping.shared_dirty);
        let private_clean = format!("{:>13}", mapping.private_clean);
        let private_dirty = format!("{:>13}", mapping.private_dirty);
        let referenced = format!("{:>10}", mapping.referenced);
        let anonymous = format!("{:>9}", mapping.anonymous);
        let swap = format!("{:>4}", mapping.swap);
        let perms = self.format_perms(&mapping.perms);
        let pathname = if self.show_path {
            &mapping.pathname
        } else {
            mapping.pathname.rsplit('/').next().unwrap_or(&mapping.pathname)
        };
        
        format!("{} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            addr, size, rss, pss, shared_clean, shared_dirty,
            private_clean, private_dirty, referenced, anonymous,
            swap, perms, pathname)
    }
    
    /// 格式化详细格式的尾部
    fn format_footer_detailed(&self, totals: &MappingTotals) -> String {
        let mut output = String::new();
        // 分隔线
        output.push_str("================  ======  ======  ======  ============  ============  =============  =============  ==========  =========  ====\n");
        // 总计行
        let size = format!("{:>7}", totals.total_size);
        let rss = format!("{:>7}", totals.total_rss);
        let pss = format!("{:>7}", totals.total_pss);
        let shared_clean = format!("{:>12}", totals.total_shared_clean);
        let shared_dirty = format!("{:>12}", totals.total_shared_dirty);
        let private_clean = format!("{:>13}", totals.total_private_clean);
        let private_dirty = format!("{:>13}", totals.total_private_dirty);
        let referenced = format!("{:>10}", totals.total_referenced);
        let anonymous = format!("{:>9}", totals.total_anonymous);
        let swap = format!("{:>4}", totals.total_swap);
        
        output.push_str(&format!("total kB          {} {} {} {} {} {} {} {} {} {}\n",
            size, rss, pss, shared_clean, shared_dirty,
            private_clean, private_dirty, referenced, anonymous, swap));
        output
    }
    
    /// 格式化完整格式输出（-XX）
    ///
    /// 显示内核提供的所有字段，包括详细格式的所有字段以及额外的内核信息
    fn format_everything(&self, pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();
        
        // 输出头部（除非是安静模式）
        if !self.quiet {
            output.push_str(&self.format_header_everything(pid));
        }
        
        // 输出每个映射
        for mapping in mappings {
            output.push_str(&self.format_mapping_everything(mapping));
        }
        
        // 输出尾部（除非是安静模式）
        if !self.quiet {
            let totals = self.calculate_totals(mappings);
            output.push_str(&self.format_footer_everything(&totals));
        }
        
        output
    }
    
    /// 格式化完整格式的头部
    fn format_header_everything(&self, pid: i32) -> String {
        let mut output = String::new();
        // 第一行：PID 和进程名
        output.push_str(&format!("{}:   \n", pid));
        // 第二行：列标题（包含所有字段）
        output.push_str("Address           Kbytes     RSS     PSS Shared_Clean Shared_Dirty Private_Clean Private_Dirty Referenced Anonymous Swap KernelPageSize MMUPageSize Locked Mode  Mapping\n");
        output
    }
    
    /// 格式化完整格式的单个映射
    fn format_mapping_everything(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = format!("{:>7}", mapping.size);
        let rss = format!("{:>7}", mapping.rss);
        let pss = format!("{:>7}", mapping.pss);
        let shared_clean = format!("{:>12}", mapping.shared_clean);
        let shared_dirty = format!("{:>12}", mapping.shared_dirty);
        let private_clean = format!("{:>13}", mapping.private_clean);
        let private_dirty = format!("{:>13}", mapping.private_dirty);
        let referenced = format!("{:>10}", mapping.referenced);
        let anonymous = format!("{:>9}", mapping.anonymous);
        let swap = format!("{:>4}", mapping.swap);
        let kernel_page_size = format!("{:>14}", mapping.kernel_page_size);
        let mmu_page_size = format!("{:>11}", mapping.mmu_page_size);
        let locked = format!("{:>6}", mapping.locked);
        let perms = self.format_perms(&mapping.perms);
        let pathname = if self.show_path {
            &mapping.pathname
        } else {
            mapping.pathname.rsplit('/').next().unwrap_or(&mapping.pathname)
        };
        
        format!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            addr, size, rss, pss, shared_clean, shared_dirty,
            private_clean, private_dirty, referenced, anonymous,
            swap, kernel_page_size, mmu_page_size, locked, perms, pathname)
    }
    
    /// 格式化完整格式的尾部
    fn format_footer_everything(&self, totals: &MappingTotals) -> String {
        let mut output = String::new();
        // 分隔线
        output.push_str("================  ======  ======  ======  ============  ============  =============  =============  ==========  =========  ====  ==============  ===========  ======\n");
        // 总计行
        let size = format!("{:>7}", totals.total_size);
        let rss = format!("{:>7}", totals.total_rss);
        let pss = format!("{:>7}", totals.total_pss);
        let shared_clean = format!("{:>12}", totals.total_shared_clean);
        let shared_dirty = format!("{:>12}", totals.total_shared_dirty);
        let private_clean = format!("{:>13}", totals.total_private_clean);
        let private_dirty = format!("{:>13}", totals.total_private_dirty);
        let referenced = format!("{:>10}", totals.total_referenced);
        let anonymous = format!("{:>9}", totals.total_anonymous);
        let swap = format!("{:>4}", totals.total_swap);
        
        output.push_str(&format!("total kB          {} {} {} {} {} {} {} {} {} {}\n",
            size, rss, pss, shared_clean, shared_dirty,
            private_clean, private_dirty, referenced, anonymous, swap));
        output
    }
    
    /// 格式化设备格式输出（-d）
    ///
    /// 显示设备号、偏移量和映射信息
    fn format_device(&self, pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();
        
        // 输出头部（除非是安静模式）
        if !self.quiet {
            output.push_str(&self.format_header_device(pid));
        }
        
        // 输出每个映射
        for mapping in mappings {
            output.push_str(&self.format_mapping_device(mapping));
        }
        
        // 输出尾部（除非是安静模式）
        if !self.quiet {
            let totals = self.calculate_totals(mappings);
            output.push_str(&self.format_footer_device(&totals));
        }
        
        output
    }
    
    /// 格式化设备格式的头部
    fn format_header_device(&self, pid: i32) -> String {
        let mut output = String::new();
        // 第一行：PID 和进程名
        output.push_str(&format!("{}:   \n", pid));
        // 第二行：列标题
        output.push_str("Address           Kbytes Mode  Offset           Device    Mapping\n");
        output
    }
    
    /// 格式化设备格式的单个映射
    fn format_mapping_device(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = format!("{:>7}", mapping.size);
        let perms = self.format_perms(&mapping.perms);
        let offset = self.format_offset(mapping.offset);
        let device = self.format_device_number(&mapping.dev);
        let pathname = if self.show_path {
            &mapping.pathname
        } else {
            mapping.pathname.rsplit('/').next().unwrap_or(&mapping.pathname)
        };
        
        format!("{} {} {} {} {} {}\n", addr, size, perms, offset, device, pathname)
    }
    
    /// 格式化设备格式的尾部
    fn format_footer_device(&self, totals: &MappingTotals) -> String {
        // 计算可写/私有和共享内存
        let writeable_private = totals.total_private_clean + totals.total_private_dirty;
        let shared = totals.total_shared_clean + totals.total_shared_dirty;
        
        format!("mapped: {}K    writeable/private: {}K    shared: {}K\n",
            totals.total_size, writeable_private, shared)
    }
    
    /// 格式化偏移量（16位十六进制）
    fn format_offset(&self, offset: u64) -> String {
        format!("{:016x}", offset)
    }
    
    /// 格式化设备号（格式：XXX:XXXXX）
    fn format_device_number(&self, dev: &str) -> String {
        // 输入格式: "08:02" 或 "00:00"
        // 输出格式: "008:00002" 或 "000:00000"
        let parts: Vec<&str> = dev.split(':').collect();
        if parts.len() == 2 {
            if let (Ok(major), Ok(minor)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                return format!("{:03}:{:05}", major, minor);
            }
        }
        // 如果解析失败，返回原始字符串
        format!("{:9}", dev)
    }
    
    /// 截断路径到指定长度
    ///
    /// 如果路径长度超过 max_len，则从中间截断并用 "..." 表示
    ///
    /// # 参数
    ///
    /// - `path`: 要截断的路径
    /// - `max_len`: 最大长度
    ///
    /// # 返回值
    ///
    /// 截断后的路径字符串
    ///
    /// # 示例
    ///
    /// ```
    /// # use pmap::formatter::OutputFormatter;
    /// # use pmap::types::DisplayFormat;
    /// let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
    /// // 注意：truncate_path 是私有方法，这里仅作示例
    /// ```
    fn truncate_path(&self, path: &str, max_len: usize) -> String {
        if path.len() <= max_len {
            return path.to_string();
        }
        
        if max_len < 3 {
            // 如果最大长度小于3，无法显示 "..."
            return path.chars().take(max_len).collect();
        }
        
        // 计算前后各保留多少字符
        let ellipsis = "...";
        let available = max_len - ellipsis.len();
        let prefix_len = (available + 1) / 2;
        let suffix_len = available / 2;
        
        let prefix: String = path.chars().take(prefix_len).collect();
        let suffix: String = path.chars().rev().take(suffix_len).collect::<String>()
            .chars().rev().collect();
        
        format!("{}{}{}", prefix, ellipsis, suffix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatter_new() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        assert_eq!(formatter.format, DisplayFormat::Default);
        assert!(!formatter.show_path);
        assert!(!formatter.quiet);
    }

    #[test]
    fn test_formatter_new_with_options() {
        let formatter = OutputFormatter::new(DisplayFormat::Extended, true, true);
        assert_eq!(formatter.format, DisplayFormat::Extended);
        assert!(formatter.show_path);
        assert!(formatter.quiet);
    }

    #[test]
    fn test_format_address() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        assert_eq!(formatter.format_address(0x400000), "0000000000400000");
        assert_eq!(formatter.format_address(0x0), "0000000000000000");
        assert_eq!(formatter.format_address(0xFFFFFFFFFFFFFFFF), "ffffffffffffffff");
    }

    #[test]
    fn test_format_size() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        assert_eq!(formatter.format_size(884), "    884K");
        assert_eq!(formatter.format_size(4), "      4K");
        assert_eq!(formatter.format_size(12345), "  12345K");
    }

    #[test]
    fn test_format_perms() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        assert_eq!(formatter.format_perms("r-xp"), "r-x-p");
        assert_eq!(formatter.format_perms("rw-p"), "rw--p");
        assert_eq!(formatter.format_perms("r--p"), "r---p");
        assert_eq!(formatter.format_perms("rwxp"), "rwx-p");
    }

    #[test]
    fn test_calculate_totals() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 328,
                rss: 296,
                pss: 296,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 296,
                private_dirty: 0,
                referenced: 296,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x601000,
                perms: "r--p".to_string(),
                offset: 0x52000,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 4,
                rss: 4,
                pss: 4,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 4,
                private_dirty: 0,
                referenced: 4,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let totals = formatter.calculate_totals(&mappings);
        assert_eq!(totals.total_size, 332);
        assert_eq!(totals.total_rss, 300);
        assert_eq!(totals.count, 2);
    }

    #[test]
    fn test_format_default() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 328,
                rss: 296,
                pss: 296,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 296,
                private_dirty: 0,
                referenced: 296,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        assert!(output.contains("1234:"));
        assert!(output.contains("0000000000400000"));
        assert!(output.contains("328K"));
        assert!(output.contains("r-x-p"));
        assert!(output.contains("bash"));
        assert!(output.contains("total"));
    }

    #[test]
    fn test_format_default_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, true);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 328,
                rss: 296,
                pss: 296,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 296,
                private_dirty: 0,
                referenced: 296,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 安静模式不应该包含头部和尾部
        assert!(!output.contains("1234:"));
        assert!(!output.contains("total"));
        // 但应该包含映射内容
        assert!(output.contains("0000000000400000"));
    }

    #[test]
    fn test_format_default_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, true, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 328,
                rss: 296,
                pss: 296,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 296,
                private_dirty: 0,
                referenced: 296,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // show_path 模式应该显示完整路径
        assert!(output.contains("/usr/bin/bash"));
    }

    #[test]
    fn test_format_default_no_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 328,
                rss: 296,
                pss: 296,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 296,
                private_dirty: 0,
                referenced: 296,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 不显示完整路径，只显示文件名
        assert!(output.contains("bash"));
        assert!(!output.contains("/usr/bin/"));
    }

    #[test]
    fn test_format_extended() {
        let formatter = OutputFormatter::new(DisplayFormat::Extended, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 884,
                pss: 884,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 884,
                private_dirty: 0,
                referenced: 884,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x601000,
                perms: "r--p".to_string(),
                offset: 0x52000,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 4,
                rss: 4,
                pss: 4,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 4,
                referenced: 4,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 检查头部
        assert!(output.contains("1234:"));
        assert!(output.contains("Address"));
        assert!(output.contains("Kbytes"));
        assert!(output.contains("RSS"));
        assert!(output.contains("Dirty"));
        assert!(output.contains("Mode"));
        assert!(output.contains("Mapping"));
        
        // 检查映射内容
        assert!(output.contains("0000000000400000"));
        assert!(output.contains("884"));
        assert!(output.contains("r-x-p"));
        assert!(output.contains("bash"));
        
        // 检查尾部
        assert!(output.contains("----------------"));
        assert!(output.contains("total kB"));
    }

    #[test]
    fn test_format_extended_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Extended, false, true);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 884,
                pss: 884,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 884,
                private_dirty: 0,
                referenced: 884,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 安静模式不应该包含头部和尾部
        assert!(!output.contains("1234:"));
        assert!(!output.contains("Address"));
        assert!(!output.contains("total kB"));
        // 但应该包含映射内容
        assert!(output.contains("0000000000400000"));
    }

    #[test]
    fn test_format_extended_with_dirty() {
        let formatter = OutputFormatter::new(DisplayFormat::Extended, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 0,
                pathname: "[heap]".to_string(),
                size: 100,
                rss: 80,
                pss: 80,
                shared_clean: 0,
                shared_dirty: 10,
                private_clean: 0,
                private_dirty: 70,
                referenced: 80,
                anonymous: 80,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // Dirty = private_dirty + shared_dirty = 70 + 10 = 80
        assert!(output.contains("     80"));
        assert!(output.contains("[heap]"));
    }

    #[test]
    fn test_format_extended_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Extended, true, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 884,
                pss: 884,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 884,
                private_dirty: 0,
                referenced: 884,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // show_path 模式应该显示完整路径
        assert!(output.contains("/usr/bin/bash"));
    }

    #[test]
    fn test_format_extended_totals() {
        let formatter = OutputFormatter::new(DisplayFormat::Extended, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 800,
                shared_clean: 0,
                shared_dirty: 10,
                private_clean: 790,
                private_dirty: 0,
                referenced: 800,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x601000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 0,
                pathname: "[heap]".to_string(),
                size: 100,
                rss: 80,
                pss: 80,
                shared_clean: 0,
                shared_dirty: 5,
                private_clean: 0,
                private_dirty: 75,
                referenced: 80,
                anonymous: 80,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 检查总计：size=984, rss=880, dirty=10+0+5+75=90
        assert!(output.contains("total kB"));
        let lines: Vec<&str> = output.lines().collect();
        let total_line = lines.iter().find(|l| l.contains("total kB")).unwrap();
        assert!(total_line.contains("984"));
        assert!(total_line.contains("880"));
        assert!(total_line.contains("90"));
    }

    #[test]
    fn test_format_detailed() {
        let formatter = OutputFormatter::new(DisplayFormat::Detailed, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 检查头部
        assert!(output.contains("1234:"));
        assert!(output.contains("Address"));
        assert!(output.contains("PSS"));
        assert!(output.contains("Shared_Clean"));
        assert!(output.contains("Shared_Dirty"));
        assert!(output.contains("Private_Clean"));
        assert!(output.contains("Private_Dirty"));
        assert!(output.contains("Referenced"));
        assert!(output.contains("Anonymous"));
        assert!(output.contains("Swap"));
        
        // 检查映射内容
        assert!(output.contains("0000000000400000"));
        assert!(output.contains("884"));
        assert!(output.contains("800"));
        assert!(output.contains("750"));
        assert!(output.contains("bash"));
        
        // 检查尾部
        assert!(output.contains("================"));
        assert!(output.contains("total kB"));
    }

    #[test]
    fn test_format_detailed_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Detailed, false, true);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 安静模式不应该包含头部和尾部
        assert!(!output.contains("1234:"));
        assert!(!output.contains("Address"));
        assert!(!output.contains("total kB"));
        // 但应该包含映射内容
        assert!(output.contains("0000000000400000"));
    }

    #[test]
    fn test_format_detailed_all_fields() {
        let formatter = OutputFormatter::new(DisplayFormat::Detailed, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x7f0000000000,
                address_end: 0x7f0000100000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "00:00".to_string(),
                inode: 0,
                pathname: "[heap]".to_string(),
                size: 1024,
                rss: 512,
                pss: 512,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 256,
                private_dirty: 256,
                referenced: 512,
                anonymous: 512,
                swap: 128,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(5678, &mappings);
        // 验证所有字段都正确显示
        assert!(output.contains("7f0000000000"));
        assert!(output.contains("1024"));
        assert!(output.contains("512"));
        assert!(output.contains("256"));
        assert!(output.contains("128"));
        assert!(output.contains("[heap]"));
    }

    #[test]
    fn test_format_detailed_totals() {
        let formatter = OutputFormatter::new(DisplayFormat::Detailed, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 10,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x601000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 0,
                pathname: "[heap]".to_string(),
                size: 100,
                rss: 80,
                pss: 80,
                shared_clean: 0,
                shared_dirty: 5,
                private_clean: 0,
                private_dirty: 75,
                referenced: 80,
                anonymous: 80,
                swap: 5,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 检查总计行包含所有累加值
        assert!(output.contains("total kB"));
        let lines: Vec<&str> = output.lines().collect();
        let total_line = lines.iter().find(|l| l.contains("total kB")).unwrap();
        // size=984, rss=880, pss=830, shared_clean=100, shared_dirty=55
        // private_clean=600, private_dirty=125, referenced=880, anonymous=80, swap=15
        assert!(total_line.contains("984"));
        assert!(total_line.contains("880"));
        assert!(total_line.contains("830"));
    }

    #[test]
    fn test_format_detailed_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Detailed, true, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/lib/x86_64-linux-gnu/libc.so.6".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // show_path 模式应该显示完整路径
        assert!(output.contains("/usr/lib/x86_64-linux-gnu/libc.so.6"));
    }

    #[test]
    fn test_format_everything() {
        let formatter = OutputFormatter::new(DisplayFormat::Everything, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 10,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 检查头部包含所有列
        assert!(output.contains("KernelPageSize"));
        assert!(output.contains("MMUPageSize"));
        assert!(output.contains("Locked"));
        
        // 检查映射内容
        assert!(output.contains("0000000000400000"));
        assert!(output.contains("884"));
        assert!(output.contains("bash"));
        
        // 检查尾部
        assert!(output.contains("total kB"));
    }

    #[test]
    fn test_format_everything_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Everything, false, true);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 10,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 安静模式不应该包含头部和尾部
        assert!(!output.contains("1234:"));
        assert!(!output.contains("KernelPageSize"));
        assert!(!output.contains("total kB"));
        // 但应该包含映射内容
        assert!(output.contains("0000000000400000"));
    }

    #[test]
    fn test_format_everything_all_fields() {
        let formatter = OutputFormatter::new(DisplayFormat::Everything, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x7f0000000000,
                address_end: 0x7f0000100000,
                perms: "rw-p".to_string(),
                offset: 0x1000,
                dev: "00:00".to_string(),
                inode: 0,
                pathname: "[heap]".to_string(),
                size: 1024,
                rss: 512,
                pss: 512,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 256,
                private_dirty: 256,
                referenced: 512,
                anonymous: 512,
                swap: 128,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 64,
            },
        ];
        
        let output = formatter.format(5678, &mappings);
        // 验证所有字段都正确显示
        assert!(output.contains("7f0000000000"));
        assert!(output.contains("1024"));
        assert!(output.contains("512"));
        assert!(output.contains("256"));
        assert!(output.contains("128"));
        assert!(output.contains("64")); // locked
        assert!(output.contains("[heap]"));
    }

    #[test]
    fn test_format_device() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x601000,
                perms: "r--p".to_string(),
                offset: 0x52000,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 4,
                rss: 4,
                pss: 4,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 4,
                referenced: 4,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 检查头部
        assert!(output.contains("1234:"));
        assert!(output.contains("Address"));
        assert!(output.contains("Offset"));
        assert!(output.contains("Device"));
        
        // 检查映射内容
        assert!(output.contains("0000000000400000"));
        assert!(output.contains("0000000000000000")); // offset
        assert!(output.contains("008:00002")); // device
        assert!(output.contains("bash"));
        
        // 检查尾部
        assert!(output.contains("mapped:"));
        assert!(output.contains("writeable/private:"));
        assert!(output.contains("shared:"));
    }

    #[test]
    fn test_format_device_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, true);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 安静模式不应该包含头部和尾部
        assert!(!output.contains("1234:"));
        assert!(!output.contains("Address"));
        assert!(!output.contains("mapped:"));
        // 但应该包含映射内容
        assert!(output.contains("0000000000400000"));
    }

    #[test]
    fn test_format_device_with_offset() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x601000,
                perms: "r--p".to_string(),
                offset: 0x19000,
                dev: "08:01".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 4,
                rss: 4,
                pss: 4,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 4,
                private_dirty: 0,
                referenced: 4,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 检查偏移量格式化
        assert!(output.contains("0000000000019000"));
        // 检查设备号格式化
        assert!(output.contains("008:00001"));
    }

    #[test]
    fn test_format_device_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, true, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/lib/x86_64-linux-gnu/libc.so.6".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // show_path 模式应该显示完整路径
        assert!(output.contains("/usr/lib/x86_64-linux-gnu/libc.so.6"));
    }

    #[test]
    fn test_format_device_totals() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 173521,
                pathname: "/usr/bin/bash".to_string(),
                size: 884,
                rss: 800,
                pss: 750,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x601000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "00:00".to_string(),
                inode: 0,
                pathname: "[heap]".to_string(),
                size: 100,
                rss: 80,
                pss: 80,
                shared_clean: 10,
                shared_dirty: 5,
                private_clean: 20,
                private_dirty: 45,
                referenced: 80,
                anonymous: 80,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let output = formatter.format(1234, &mappings);
        // 检查总计：mapped=984, writeable/private=600+50+20+45=715, shared=100+50+10+5=165
        assert!(output.contains("mapped: 984K"));
        assert!(output.contains("writeable/private: 715K"));
        assert!(output.contains("shared: 165K"));
    }

    #[test]
    fn test_format_offset() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        assert_eq!(formatter.format_offset(0), "0000000000000000");
        assert_eq!(formatter.format_offset(0x19000), "0000000000019000");
        assert_eq!(formatter.format_offset(0x52000), "0000000000052000");
        assert_eq!(formatter.format_offset(0xFFFFFFFFFFFFFFFF), "ffffffffffffffff");
    }

    #[test]
    fn test_format_device_number() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        assert_eq!(formatter.format_device_number("08:02"), "008:00002");
        assert_eq!(formatter.format_device_number("08:01"), "008:00001");
        assert_eq!(formatter.format_device_number("00:00"), "000:00000");
        assert_eq!(formatter.format_device_number("253:01"), "253:00001");
    }

    #[test]
    fn test_truncate_path_no_truncation() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        // 路径长度小于最大长度，不需要截断
        assert_eq!(formatter.truncate_path("/usr/bin/bash", 20), "/usr/bin/bash");
        assert_eq!(formatter.truncate_path("/usr/bin/bash", 13), "/usr/bin/bash");
    }

    #[test]
    fn test_truncate_path_with_truncation() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        // 路径长度超过最大长度，需要截断
        let long_path = "/usr/lib/x86_64-linux-gnu/libc.so.6";
        let truncated = formatter.truncate_path(long_path, 20);
        assert_eq!(truncated.len(), 20);
        assert!(truncated.contains("..."));
        assert!(truncated.starts_with("/usr/lib"));
        assert!(truncated.ends_with(".so.6"));
    }

    #[test]
    fn test_truncate_path_very_short() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        // 最大长度非常小
        let path = "/usr/bin/bash";
        let truncated = formatter.truncate_path(path, 5);
        assert_eq!(truncated.len(), 5);
        assert!(truncated.contains("..."));
    }

    #[test]
    fn test_truncate_path_exact_length() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        // 路径长度正好等于最大长度
        let path = "/usr/bin";
        assert_eq!(formatter.truncate_path(path, 8), "/usr/bin");
    }

    #[test]
    fn test_truncate_path_min_length() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        // 最大长度小于3，无法显示 "..."
        let path = "/usr/bin/bash";
        let truncated = formatter.truncate_path(path, 2);
        assert_eq!(truncated.len(), 2);
        assert_eq!(truncated, "/u");
    }

    #[test]
    fn test_truncate_path_balanced() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        // 验证前后平衡截断
        let path = "/very/long/path/to/some/file.txt";
        let truncated = formatter.truncate_path(path, 15);
        assert_eq!(truncated.len(), 15);
        // 应该保留前缀和后缀
        assert!(truncated.starts_with("/very"));
        assert!(truncated.ends_with(".txt"));
        assert!(truncated.contains("..."));
    }
}