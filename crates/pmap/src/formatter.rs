//! 输出格式化模块
//!
//! 本模块负责将内存映射数据格式化为不同的输出格式。
//! 支持多种显示格式：默认、扩展、详细、完整和设备格式。

use crate::types::{DisplayFormat, MappingTotals, MemoryMapping};
use std::fs;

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
    pub fn format(&self, pid: i32, mappings: &[MemoryMapping]) -> String {
        match self.format {
            DisplayFormat::Default => self.format_default(pid, mappings),
            DisplayFormat::Extended => self.format_extended(pid, mappings),
            DisplayFormat::Detailed => self.format_detailed(pid, mappings),
            DisplayFormat::Everything => self.format_everything(pid, mappings),
            DisplayFormat::Device => self.format_device(pid, mappings),
        }
    }

    /// 获取进程的命令行
    fn get_cmdline(&self, pid: i32) -> String {
        let cmdline_path = format!("/proc/{}/cmdline", pid);
        match fs::read_to_string(&cmdline_path) {
            Ok(content) => {
                // cmdline 中的参数以 \0 分隔
                content.replace('\0', " ").trim().to_string()
            }
            Err(_) => String::new(),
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
        let cmdline = self.get_cmdline(pid);
        format!("{}:   {}\n", pid, cmdline)
    }

    /// 格式化默认格式的单个映射
    fn format_mapping_default(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = self.format_size_with_k(mapping.size);
        let perms = self.format_perms(&mapping.perms);
        let pathname = self.format_pathname(&mapping.pathname);

        format!("{} {} {} {}\n", addr, size, perms, pathname)
    }

    /// 格式化默认格式的尾部
    fn format_footer_default(&self, totals: &MappingTotals) -> String {
        let size = self.format_size_with_k(totals.total_size);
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

    /// 格式化大小（带 K 后缀，右对齐 7 位）
    fn format_size_with_k(&self, kb: u64) -> String {
        format!("{:>7}K", kb)
    }

    /// 格式化大小（不带 K 后缀，右对齐 7 位）
    fn format_size(&self, kb: u64) -> String {
        format!("{:>7}", kb)
    }

    /// 格式化权限（5字符）
    ///
    /// 原生 pmap 的权限格式是 5 个字符：r/- w/- x/- - p/s
    /// 例如：r-x--, rw---, r----, rwx-p
    fn format_perms(&self, perms: &str) -> String {
        // 输入格式: "r-xp" (4字符)
        // 输出格式: "r-x--" (5字符)
        if perms.len() >= 4 {
            let chars: Vec<char> = perms.chars().collect();
            format!(
                "{}{}{}{}{}",
                chars.first().unwrap_or(&'-'),
                chars.get(1).unwrap_or(&'-'),
                chars.get(2).unwrap_or(&'-'),
                '-',
                chars.get(3).unwrap_or(&'-')
            )
        } else {
            format!("{:5}", perms)
        }
    }

    /// 格式化路径名
    fn format_pathname(&self, pathname: &str) -> String {
        if self.show_path {
            pathname.to_string()
        } else {
            // 只显示文件名，不显示完整路径
            pathname.rsplit('/').next().unwrap_or(pathname).to_string()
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
        let cmdline = self.get_cmdline(pid);
        output.push_str(&format!("{}:   {}\n", pid, cmdline));
        output.push_str("Address           Kbytes     RSS   Dirty Mode  Mapping\n");
        output
    }

    /// 格式化扩展格式的单个映射
    fn format_mapping_extended(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = self.format_size(mapping.size);
        let rss = self.format_size(mapping.rss);
        // Dirty = private_dirty + shared_dirty
        let dirty = mapping.private_dirty + mapping.shared_dirty;
        let dirty_str = self.format_size(dirty);
        let perms = self.format_perms(&mapping.perms);
        let pathname = self.format_pathname(&mapping.pathname);

        format!(
            "{} {} {} {} {} {}\n",
            addr, size, rss, dirty_str, perms, pathname
        )
    }

    /// 格式化扩展格式的尾部
    fn format_footer_extended(&self, totals: &MappingTotals) -> String {
        let mut output = String::new();
        output.push_str("---------------- ------- ------- ------- \n");
        let size = self.format_size(totals.total_size);
        let rss = self.format_size(totals.total_rss);
        let dirty = totals.total_private_dirty + totals.total_shared_dirty;
        let dirty_str = self.format_size(dirty);
        output.push_str(&format!(
            "total kB         {} {} {}\n",
            size, rss, dirty_str
        ));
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
        let cmdline = self.get_cmdline(pid);
        output.push_str(&format!("{}:   {}\n", pid, cmdline));
        output.push_str(
            "         Address Perm   Offset Device  Inode  Size  Rss Pss Referenced Anonymous Swap Mapping\n",
        );
        output
    }

    /// 格式化详细格式的单个映射
    fn format_mapping_detailed(&self, mapping: &MemoryMapping) -> String {
        let addr = format!("{:>16x}", mapping.address_start);
        let perms = &mapping.perms;
        let offset = format!("{:08x}", mapping.offset);
        let device = &mapping.dev;
        let inode = format!("{:>6}", mapping.inode);
        let size = format!("{:>5}", mapping.size);
        let rss = format!("{:>4}", mapping.rss);
        let pss = format!("{:>3}", mapping.pss);
        let referenced = format!("{:>10}", mapping.referenced);
        let anonymous = format!("{:>9}", mapping.anonymous);
        let swap = format!("{:>4}", mapping.swap);
        let pathname = self.format_pathname(&mapping.pathname);

        format!(
            "{} {} {} {} {} {} {} {} {} {} {} {}\n",
            addr,
            perms,
            offset,
            device,
            inode,
            size,
            rss,
            pss,
            referenced,
            anonymous,
            swap,
            pathname
        )
    }

    /// 格式化详细格式的尾部
    fn format_footer_detailed(&self, totals: &MappingTotals) -> String {
        let mut output = String::new();
        output.push_str(
            "                                        ====== ==== === ========== ========= ====\n",
        );
        let size = format!("{:>5}", totals.total_size);
        let rss = format!("{:>4}", totals.total_rss);
        let pss = format!("{:>3}", totals.total_pss);
        let referenced = format!("{:>10}", totals.total_referenced);
        let anonymous = format!("{:>9}", totals.total_anonymous);
        let swap = format!("{:>4}", totals.total_swap);

        output.push_str(&format!(
            "                                        {} {} {} {} {} {} KB\n",
            size, rss, pss, referenced, anonymous, swap
        ));
        output
    }

    /// 格式化完整格式输出（-XX）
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
        let cmdline = self.get_cmdline(pid);
        output.push_str(&format!("{}:   {}\n", pid, cmdline));
        output.push_str(
            "         Address Perm   Offset Device  Inode  Size KernelPageSize MMUPageSize  Rss Pss Shared_Clean Shared_Dirty Private_Clean Private_Dirty Referenced Anonymous Swap Locked Mapping\n",
        );
        output
    }

    /// 格式化完整格式的单个映射
    fn format_mapping_everything(&self, mapping: &MemoryMapping) -> String {
        let addr = format!("{:>16x}", mapping.address_start);
        let perms = &mapping.perms;
        let offset = format!("{:08x}", mapping.offset);
        let device = &mapping.dev;
        let inode = format!("{:>6}", mapping.inode);
        let size = format!("{:>5}", mapping.size);
        let kernel_page_size = format!("{:>14}", mapping.kernel_page_size);
        let mmu_page_size = format!("{:>11}", mapping.mmu_page_size);
        let rss = format!("{:>4}", mapping.rss);
        let pss = format!("{:>3}", mapping.pss);
        let shared_clean = format!("{:>12}", mapping.shared_clean);
        let shared_dirty = format!("{:>12}", mapping.shared_dirty);
        let private_clean = format!("{:>13}", mapping.private_clean);
        let private_dirty = format!("{:>13}", mapping.private_dirty);
        let referenced = format!("{:>10}", mapping.referenced);
        let anonymous = format!("{:>9}", mapping.anonymous);
        let swap = format!("{:>4}", mapping.swap);
        let locked = format!("{:>6}", mapping.locked);
        let pathname = self.format_pathname(&mapping.pathname);

        format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            addr,
            perms,
            offset,
            device,
            inode,
            size,
            kernel_page_size,
            mmu_page_size,
            rss,
            pss,
            shared_clean,
            shared_dirty,
            private_clean,
            private_dirty,
            referenced,
            anonymous,
            swap,
            locked,
            pathname
        )
    }

    /// 格式化完整格式的尾部
    fn format_footer_everything(&self, totals: &MappingTotals) -> String {
        let mut output = String::new();
        output.push_str(
            "                                        ====== ============== ===========  ==== === ============ ============ ============= ============= ========== ========= ==== ======\n",
        );
        let size = format!("{:>5}", totals.total_size);
        let rss = format!("{:>4}", totals.total_rss);
        let pss = format!("{:>3}", totals.total_pss);
        let shared_clean = format!("{:>12}", totals.total_shared_clean);
        let shared_dirty = format!("{:>12}", totals.total_shared_dirty);
        let private_clean = format!("{:>13}", totals.total_private_clean);
        let private_dirty = format!("{:>13}", totals.total_private_dirty);
        let referenced = format!("{:>10}", totals.total_referenced);
        let anonymous = format!("{:>9}", totals.total_anonymous);
        let swap = format!("{:>4}", totals.total_swap);
        let locked = format!("{:>6}", totals.total_locked);

        output.push_str(&format!(
            "                                        {}                            {} {} {} {} {} {} {} {} {} {} KB\n",
            size, rss, pss, shared_clean, shared_dirty, private_clean, private_dirty, referenced, anonymous, swap, locked
        ));
        output
    }

    /// 格式化设备格式输出（-d）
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
            let (total_size, writeable_private, shared) = self.calculate_device_totals(mappings);
            output.push_str(&format!(
                "mapped: {}K    writeable/private: {}K    shared: {}K\n",
                total_size, writeable_private, shared
            ));
        }

        output
    }

    /// 格式化设备格式的头部
    fn format_header_device(&self, pid: i32) -> String {
        let mut output = String::new();
        let cmdline = self.get_cmdline(pid);
        output.push_str(&format!("{}:   {}\n", pid, cmdline));
        output.push_str("Address           Kbytes Mode  Offset           Device    Mapping\n");
        output
    }

    /// 格式化设备格式的单个映射
    fn format_mapping_device(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = self.format_size(mapping.size);
        let perms = self.format_perms(&mapping.perms);
        let offset = self.format_offset(mapping.offset);
        let device = self.format_device_number(&mapping.dev);
        let pathname = self.format_pathname(&mapping.pathname);

        format!(
            "{} {} {} {} {} {}\n",
            addr, size, perms, offset, device, pathname
        )
    }

    /// 计算设备格式的统计（基于权限）
    fn calculate_device_totals(&self, mappings: &[MemoryMapping]) -> (u64, u64, u64) {
        let mut total_size = 0u64;
        let mut writeable_private = 0u64;
        let mut shared = 0u64;

        for mapping in mappings {
            total_size += mapping.size;

            // 检查权限
            let is_writable = mapping.perms.contains('w');
            let is_private = mapping.perms.contains('p');
            let is_shared = mapping.perms.contains('s');

            if is_writable && is_private {
                writeable_private += mapping.size;
            }
            if is_shared {
                shared += mapping.size;
            }
        }

        (total_size, writeable_private, shared)
    }

    /// 格式化偏移量（16位十六进制）
    fn format_offset(&self, offset: u64) -> String {
        format!("{:016x}", offset)
    }

    /// 格式化设备号（格式：0XX:XXXXX）
    ///
    /// 原生 pmap 的设备号格式是 3位:5位（十六进制）
    fn format_device_number(&self, dev: &str) -> String {
        // 输入格式: "08:02" 或 "fd:00"
        // 输出格式: "008:00002" 或 "0fd:00000"
        let parts: Vec<&str> = dev.split(':').collect();
        if parts.len() == 2 {
            if let (Ok(major), Ok(minor)) = (
                u32::from_str_radix(parts[0], 16),
                u32::from_str_radix(parts[1], 16),
            ) {
                return format!("{:03x}:{:05}", major, minor);
            }
        }
        // 如果解析失败，返回原始字符串
        format!("{:9}", dev)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_mapping() -> MemoryMapping {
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
        }
    }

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
        assert_eq!(
            formatter.format_address(0xFFFFFFFFFFFFFFFF),
            "ffffffffffffffff"
        );
    }

    #[test]
    fn test_format_size_with_k() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        assert_eq!(formatter.format_size_with_k(884), "    884K");
        assert_eq!(formatter.format_size_with_k(4), "      4K");
        assert_eq!(formatter.format_size_with_k(12345), "  12345K");
    }

    #[test]
    fn test_format_size() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        assert_eq!(formatter.format_size(884), "    884");
        assert_eq!(formatter.format_size(4), "      4");
        assert_eq!(formatter.format_size(12345), "  12345");
    }

    #[test]
    fn test_format_perms() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        assert_eq!(formatter.format_perms("r-xp"), "r-x-p");
        assert_eq!(formatter.format_perms("rw-p"), "rw--p");
        assert_eq!(formatter.format_perms("r--p"), "r---p");
        assert_eq!(formatter.format_perms("rwxp"), "rwx-p");
        assert_eq!(formatter.format_perms("---p"), "----p");
        assert_eq!(formatter.format_perms("r-xs"), "r-x-s");
    }

    #[test]
    fn test_format_pathname_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, true, false);
        assert_eq!(formatter.format_pathname("/usr/bin/bash"), "/usr/bin/bash");
        assert_eq!(
            formatter.format_pathname("/usr/lib/x86_64-linux-gnu/libc.so.6"),
            "/usr/lib/x86_64-linux-gnu/libc.so.6"
        );
    }

    #[test]
    fn test_format_pathname_no_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        assert_eq!(formatter.format_pathname("/usr/bin/bash"), "bash");
        assert_eq!(
            formatter.format_pathname("/usr/lib/x86_64-linux-gnu/libc.so.6"),
            "libc.so.6"
        );
        assert_eq!(formatter.format_pathname("[heap]"), "[heap]");
        assert_eq!(formatter.format_pathname("[stack]"), "[stack]");
        assert_eq!(formatter.format_pathname("  [ anon ]"), "  [ anon ]");
    }

    #[test]
    fn test_format_offset() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        assert_eq!(formatter.format_offset(0), "0000000000000000");
        assert_eq!(formatter.format_offset(0x19000), "0000000000019000");
        assert_eq!(formatter.format_offset(0x52000), "0000000000052000");
        assert_eq!(
            formatter.format_offset(0xFFFFFFFFFFFFFFFF),
            "ffffffffffffffff"
        );
    }

    #[test]
    fn test_format_device_number() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        assert_eq!(formatter.format_device_number("08:02"), "008:00002");
        assert_eq!(formatter.format_device_number("08:01"), "008:00001");
        assert_eq!(formatter.format_device_number("00:00"), "000:00000");
        assert_eq!(formatter.format_device_number("fd:00"), "0fd:00000");
        assert_eq!(formatter.format_device_number("fe:01"), "0fe:00001");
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

    // ==================== 默认格式测试 ====================

    #[test]
    fn test_format_default() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        let mappings = vec![create_test_mapping()];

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
        let mappings = vec![create_test_mapping()];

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
        let mappings = vec![create_test_mapping()];

        let output = formatter.format(1234, &mappings);
        // show_path 模式应该显示完整路径
        assert!(output.contains("/usr/bin/bash"));
    }

    #[test]
    fn test_format_default_no_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        let mappings = vec![create_test_mapping()];

        let output = formatter.format(1234, &mappings);
        // 不显示完整路径，只显示文件名
        assert!(output.contains("bash"));
        assert!(!output.contains("/usr/bin/"));
    }

    // ==================== 扩展格式测试 ====================

    #[test]
    fn test_format_extended() {
        let formatter = OutputFormatter::new(DisplayFormat::Extended, false, false);
        let mappings = vec![MemoryMapping {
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
        }];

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
        let mappings = vec![create_test_mapping()];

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
        let mappings = vec![MemoryMapping {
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
        }];

        let output = formatter.format(1234, &mappings);
        // Dirty = private_dirty + shared_dirty = 70 + 10 = 80
        assert!(output.contains("     80"));
        assert!(output.contains("[heap]"));
    }

    // ==================== 详细格式测试 ====================

    #[test]
    fn test_format_detailed() {
        let formatter = OutputFormatter::new(DisplayFormat::Detailed, false, false);
        let mappings = vec![create_test_mapping()];

        let output = formatter.format(1234, &mappings);
        // 检查头部
        assert!(output.contains("1234:"));
        assert!(output.contains("Address"));
        assert!(output.contains("Perm"));
        assert!(output.contains("Offset"));
        assert!(output.contains("Device"));
        assert!(output.contains("Inode"));
        assert!(output.contains("Size"));
        assert!(output.contains("Rss"));
        assert!(output.contains("Pss"));
        assert!(output.contains("Referenced"));
        assert!(output.contains("Anonymous"));
        assert!(output.contains("Swap"));
        assert!(output.contains("Mapping"));

        // 检查映射内容
        assert!(output.contains("400000"));
        assert!(output.contains("bash"));

        // 检查尾部
        assert!(output.contains("===="));
        assert!(output.contains("KB"));
    }

    #[test]
    fn test_format_detailed_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Detailed, false, true);
        let mappings = vec![create_test_mapping()];

        let output = formatter.format(1234, &mappings);
        // 安静模式不应该包含头部和尾部
        assert!(!output.contains("1234:"));
        assert!(!output.contains("Address"));
        assert!(!output.contains("KB"));
        // 但应该包含映射内容
        assert!(output.contains("400000"));
    }

    // ==================== 完整格式测试 ====================

    #[test]
    fn test_format_everything() {
        let formatter = OutputFormatter::new(DisplayFormat::Everything, false, false);
        let mappings = vec![create_test_mapping()];

        let output = formatter.format(1234, &mappings);
        // 检查头部包含所有列
        assert!(output.contains("KernelPageSize"));
        assert!(output.contains("MMUPageSize"));
        assert!(output.contains("Locked"));
        assert!(output.contains("Shared_Clean"));
        assert!(output.contains("Shared_Dirty"));
        assert!(output.contains("Private_Clean"));
        assert!(output.contains("Private_Dirty"));

        // 检查映射内容
        assert!(output.contains("400000"));
        assert!(output.contains("bash"));

        // 检查尾部
        assert!(output.contains("===="));
        assert!(output.contains("KB"));
    }

    #[test]
    fn test_format_everything_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Everything, false, true);
        let mappings = vec![create_test_mapping()];

        let output = formatter.format(1234, &mappings);
        // 安静模式不应该包含头部和尾部
        assert!(!output.contains("1234:"));
        assert!(!output.contains("KernelPageSize"));
        assert!(!output.contains("KB"));
        // 但应该包含映射内容
        assert!(output.contains("400000"));
    }

    // ==================== 设备格式测试 ====================

    #[test]
    fn test_format_device() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        let mappings = vec![MemoryMapping {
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
        }];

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
        let mappings = vec![create_test_mapping()];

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
        let mappings = vec![MemoryMapping {
            address_start: 0x600000,
            address_end: 0x601000,
            perms: "r--p".to_string(),
            offset: 0x19000,
            dev: "fd:00".to_string(),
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
        }];

        let output = formatter.format(1234, &mappings);
        // 检查偏移量格式化
        assert!(output.contains("0000000000019000"));
        // 检查设备号格式化
        assert!(output.contains("0fd:00000"));
    }

    #[test]
    fn test_format_device_totals() {
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x452000,
                perms: "r-xp".to_string(), // 只读，私有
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
                perms: "rw-p".to_string(), // 可写，私有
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
            MemoryMapping {
                address_start: 0x700000,
                address_end: 0x701000,
                perms: "rw-s".to_string(), // 可写，共享
                offset: 0,
                dev: "00:00".to_string(),
                inode: 0,
                pathname: "[shared]".to_string(),
                size: 50,
                rss: 50,
                pss: 50,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 0,
                referenced: 50,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];

        let output = formatter.format(1234, &mappings);
        // 检查总计：mapped=1034, writeable/private=100 (只有 rw-p 的), shared=50 (只有 rw-s 的)
        assert!(output.contains("mapped: 1034K"));
        assert!(output.contains("writeable/private: 100K"));
        assert!(output.contains("shared: 50K"));
    }

    // ==================== 空映射测试 ====================

    #[test]
    fn test_format_empty_mappings() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        let mappings: Vec<MemoryMapping> = vec![];

        let output = formatter.format(1234, &mappings);
        // 应该包含头部和尾部
        assert!(output.contains("1234:"));
        assert!(output.contains("total"));
        assert!(output.contains("0K"));
    }

    #[test]
    fn test_format_empty_mappings_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, true);
        let mappings: Vec<MemoryMapping> = vec![];

        let output = formatter.format(1234, &mappings);
        // 安静模式下应该是空的
        assert!(output.is_empty());
    }

    // ==================== 获取进程命令行测试 ====================

    #[test]
    fn test_get_cmdline_self() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        let pid = std::process::id() as i32;
        let cmdline = formatter.get_cmdline(pid);
        // 应该能获取到当前进程的命令行
        assert!(!cmdline.is_empty());
    }

    #[test]
    fn test_get_cmdline_invalid_pid() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        let cmdline = formatter.get_cmdline(999999);
        // 无效 PID 应该返回空字符串
        assert!(cmdline.is_empty());
    }
}
