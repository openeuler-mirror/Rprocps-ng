//! 输出格式化模块
//!
//! 本模块负责将内存映射数据格式化为不同的输出格式。
//! 支持多种显示格式：默认、扩展、详细、完整、设备格式和自定义格式。

use crate::types::{DisplayFormat, MappingTotals, MemoryMapping, RcConfig, RcField};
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

    /// RC 配置（用于自定义格式）
    rc_config: Option<RcConfig>,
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
            rc_config: None,
        }
    }

    /// 创建自定义格式化器
    ///
    /// # 参数
    ///
    /// - `rc_config`: RC 配置
    /// - `quiet`: 是否安静模式
    ///
    /// # 示例
    ///
    /// ```
    /// use pmap::formatter::OutputFormatter;
    /// use pmap::types::{RcConfig, RcField};
    ///
    /// let rc_config = RcConfig {
    ///     enabled_fields: vec![RcField::Perm, RcField::Size, RcField::Rss],
    ///     show_path: false,
    /// };
    /// let formatter = OutputFormatter::new_custom(&rc_config, false);
    /// ```
    pub fn new_custom(rc_config: &RcConfig, quiet: bool) -> Self {
        Self {
            format: DisplayFormat::Custom,
            show_path: rc_config.show_path,
            quiet,
            rc_config: Some(rc_config.clone()),
        }
    }

    /// 格式化内存映射输出（包含进程信息行）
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
        let mut output = self.format_process_info_only(pid);
        output.push_str(&self.format_mappings_only(pid, mappings));
        output
    }

    /// 仅格式化进程信息行（PID: cmdline）
    pub fn format_process_info_only(&self, pid: i32) -> String {
        self.format_process_info(pid)
    }

    /// 仅格式化内存映射数据（不包含进程信息行）
    pub fn format_mappings_only(&self, pid: i32, mappings: &[MemoryMapping]) -> String {
        match self.format {
            DisplayFormat::Default => self.format_default_mappings(pid, mappings),
            DisplayFormat::Extended => self.format_extended_mappings(pid, mappings),
            DisplayFormat::Detailed => self.format_detailed_mappings(pid, mappings),
            DisplayFormat::Everything => self.format_everything_mappings(pid, mappings),
            DisplayFormat::Device => self.format_device_mappings(pid, mappings),
            DisplayFormat::Custom => self.format_custom_mappings(pid, mappings),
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

    /// 格式化默认格式输出（不含进程信息行）
    fn format_default_mappings(&self, _pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();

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

    /// 格式化进程信息行（PID: cmdline）
    fn format_process_info(&self, pid: i32) -> String {
        let cmdline = self.get_cmdline(pid);
        format!("{}:   {}\n", pid, cmdline)
    }

    /// 格式化默认格式的单个映射
    fn format_mapping_default(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = self.format_size_with_k(mapping.size);
        let perms = self.format_perms(&mapping.perms);
        let pathname = self.format_pathname_default(&mapping.pathname);

        format!("{} {} {} {}\n", addr, size, perms, pathname)
    }

    /// 格式化默认格式的尾部
    ///
    /// 原生 pmap 的 total 行格式：` total            XXXXXK`
    /// ` total`(6字符) + 11个空格 + 大小(右对齐7字符含K)
    fn format_footer_default(&self, totals: &MappingTotals) -> String {
        let size = self.format_size_with_k(totals.total_size);
        format!(" total           {}\n", size)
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

    /// 格式化大小（带 K 后缀，右对齐 6 位）
    ///
    /// 原生 pmap 使用 6 位宽度，例如：`  1160K`
    fn format_size_with_k(&self, kb: u64) -> String {
        format!("{:>6}K", kb)
    }

    /// 格式化大小（不带 K 后缀，右对齐 7 位）
    fn format_size(&self, kb: u64) -> String {
        format!("{:>7}", kb)
    }

    /// 格式化权限（5字符）
    ///
    /// 原生 pmap 的权限格式是 5 个字符：r/- w/- x/- - -
    /// 例如：r-x--, rw---, r----, rwx--
    /// 注意：原生 pmap 不显示 p/s 标志，最后一位始终是 '-'
    fn format_perms(&self, perms: &str) -> String {
        // 输入格式: "r-xp" (4字符)
        // 输出格式: "r-x--" (5字符)
        // 原生 pmap 不显示 private/shared 标志
        if perms.len() >= 4 {
            let chars: Vec<char> = perms.chars().collect();
            format!(
                "{}{}{}--",
                chars.first().unwrap_or(&'-'),
                chars.get(1).unwrap_or(&'-'),
                chars.get(2).unwrap_or(&'-'),
            )
        } else {
            format!("{:5}", perms)
        }
    }

    /// 格式化路径名
    ///
    /// 原生 pmap 的路径名格式规则（详细模式 -X）：
    /// - 空路径名不显示任何内容（空字符串）
    /// - `[heap]`、`[stack]`、`[vvar]`、`[vdso]` 保持原样显示
    /// - 有文件路径时，根据 show_path 决定显示完整路径还是文件名
    fn format_pathname(&self, pathname: &str) -> String {
        // 空路径名不显示任何内容
        if pathname.is_empty() {
            return String::new();
        }

        // 特殊映射保持原样
        if pathname.starts_with('[') && pathname.ends_with(']') {
            return pathname.to_string();
        }

        if self.show_path {
            pathname.to_string()
        } else {
            // 只显示文件名，不显示完整路径
            pathname.rsplit('/').next().unwrap_or(pathname).to_string()
        }
    }

    /// 格式化默认模式的路径名
    ///
    /// 默认模式下的路径名格式规则：
    /// - 空路径名显示为 `  [ anon ]`
    /// - `[heap]` 显示为 `  [ anon ]`（匿名堆内存）
    /// - `[stack]` 显示为 `  [ stack ]`
    /// - `[vvar]` 和 `[vdso]` 显示为 `  [ anon ]`
    /// - 有文件路径时，根据 show_path 决定显示完整路径还是文件名
    fn format_pathname_default(&self, pathname: &str) -> String {
        // 处理特殊映射名称，匹配原生 pmap 的格式
        if pathname.is_empty() {
            return "  [ anon ]".to_string();
        }

        // 特殊映射的处理
        match pathname {
            "[heap]" => "  [ anon ]".to_string(),
            "[stack]" => "  [ stack ]".to_string(),
            "[vvar]" | "[vdso]" => "  [ anon ]".to_string(),
            _ => {
                if self.show_path {
                    pathname.to_string()
                } else {
                    // 只显示文件名，不显示完整路径
                    pathname.rsplit('/').next().unwrap_or(pathname).to_string()
                }
            }
        }
    }

    /// 格式化扩展格式输出（不含进程信息行）
    fn format_extended_mappings(&self, _pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();

        // 输出列标题（除非是安静模式）
        if !self.quiet {
            output.push_str("Address           Kbytes     RSS   Dirty Mode  Mapping\n");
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

    /// 格式化扩展格式的单个映射
    fn format_mapping_extended(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = self.format_size(mapping.size);
        let rss = self.format_size(mapping.rss);
        // Dirty = private_dirty + shared_dirty
        let dirty = mapping.private_dirty + mapping.shared_dirty;
        let dirty_str = self.format_size(dirty);
        let perms = self.format_perms(&mapping.perms);
        let pathname = self.format_pathname_default(&mapping.pathname);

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

    /// 格式化详细格式输出（不含进程信息行）
    fn format_detailed_mappings(&self, _pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();

        // 输出列标题（除非是安静模式）
        if !self.quiet {
            output.push_str(
                "     Address Perm   Offset Device  Inode  Size  Rss  Pss Pss_Dirty Referenced Anonymous KSM LazyFree ShmemPmdMapped FilePmdMapped Shared_Hugetlb Private_Hugetlb Swap SwapPss Locked THPeligible Mapping\n",
            );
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

    /// 格式化详细格式的单个映射
    fn format_mapping_detailed(&self, mapping: &MemoryMapping) -> String {
        let addr = format!("{:>12x}", mapping.address_start);
        let perms = &mapping.perms;
        let offset = format!("{:08x}", mapping.offset);

        // 根据 quiet 模式使用不同的格式宽度
        if self.quiet {
            // 安静模式：紧凑格式
            // 原生 pmap -X -q 的列宽格式：
            // Address(12) Perm(4) Offset(8) Device(5) Inode(6) Size(5) Rss(4) Pss(4) PssDirty(3) Referenced(4) Anonymous(3) ...
            let device = &mapping.dev;
            let inode = format!("{:>6}", mapping.inode);
            let size = format!("{:>5}", mapping.size);
            let rss = format!("{:>4}", mapping.rss);
            let pss = format!("{:>4}", mapping.pss);
            let pss_dirty = format!("{:>3}", mapping.pss_dirty);
            let referenced = format!("{:>4}", mapping.referenced);
            let anonymous = format!("{:>3}", mapping.anonymous);
            let ksm = format!("{}", mapping.ksm);
            let lazy_free = format!("{}", mapping.lazy_free);
            let shmem_pmd_mapped = format!("{}", mapping.shmem_pmd_mapped);
            let file_pmd_mapped = format!("{}", mapping.file_pmd_mapped);
            let shared_hugetlb = format!("{}", mapping.shared_hugetlb);
            let private_hugetlb = format!("{}", mapping.private_hugetlb);
            let swap = format!("{}", mapping.swap);
            let swap_pss = format!("{}", mapping.swap_pss);
            let locked = format!("{}", mapping.locked);
            let thp_eligible = format!("{}", mapping.thp_eligible);
            let pathname = self.format_pathname(&mapping.pathname);

            format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
                addr,
                perms,
                offset,
                device,
                inode,
                size,
                rss,
                pss,
                pss_dirty,
                referenced,
                anonymous,
                ksm,
                lazy_free,
                shmem_pmd_mapped,
                file_pmd_mapped,
                shared_hugetlb,
                private_hugetlb,
                swap,
                swap_pss,
                locked,
                thp_eligible,
                pathname
            )
        } else {
            // 非安静模式：宽格式（与头部对齐）
            let device = format!("{:>6}", mapping.dev);
            let inode = format!("{:>6}", mapping.inode);
            let size = format!("{:>5}", mapping.size);
            let rss = format!("{:>4}", mapping.rss);
            let pss = format!("{:>4}", mapping.pss);
            let pss_dirty = format!("{:>9}", mapping.pss_dirty);
            let referenced = format!("{:>10}", mapping.referenced);
            let anonymous = format!("{:>9}", mapping.anonymous);
            let ksm = format!("{:>3}", mapping.ksm);
            let lazy_free = format!("{:>8}", mapping.lazy_free);
            let shmem_pmd_mapped = format!("{:>14}", mapping.shmem_pmd_mapped);
            let file_pmd_mapped = format!("{:>13}", mapping.file_pmd_mapped);
            let shared_hugetlb = format!("{:>14}", mapping.shared_hugetlb);
            let private_hugetlb = format!("{:>15}", mapping.private_hugetlb);
            let swap = format!("{:>4}", mapping.swap);
            let swap_pss = format!("{:>7}", mapping.swap_pss);
            let locked = format!("{:>6}", mapping.locked);
            let thp_eligible = format!("{:>11}", mapping.thp_eligible);
            let pathname = self.format_pathname(&mapping.pathname);

            format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
                addr,
                perms,
                offset,
                device,
                inode,
                size,
                rss,
                pss,
                pss_dirty,
                referenced,
                anonymous,
                ksm,
                lazy_free,
                shmem_pmd_mapped,
                file_pmd_mapped,
                shared_hugetlb,
                private_hugetlb,
                swap,
                swap_pss,
                locked,
                thp_eligible,
                pathname
            )
        }
    }

    /// 格式化详细格式的尾部
    fn format_footer_detailed(&self, totals: &MappingTotals) -> String {
        let mut output = String::new();
        output.push_str(
            "                                         ===== ===== ==== ========= ========== ========= === ======== ============== ============= ============== =============== ==== ======= ====== =========== \n",
        );
        let size = format!("{:>5}", totals.total_size);
        let rss = format!("{:>5}", totals.total_rss);
        let pss = format!("{:>4}", totals.total_pss);
        let pss_dirty = format!("{:>9}", totals.total_pss_dirty);
        let referenced = format!("{:>10}", totals.total_referenced);
        let anonymous = format!("{:>9}", totals.total_anonymous);
        let ksm = format!("{:>3}", totals.total_ksm);
        let lazy_free = format!("{:>8}", totals.total_lazy_free);
        let shmem_pmd_mapped = format!("{:>14}", totals.total_shmem_pmd_mapped);
        let file_pmd_mapped = format!("{:>13}", totals.total_file_pmd_mapped);
        let shared_hugetlb = format!("{:>14}", totals.total_shared_hugetlb);
        let private_hugetlb = format!("{:>15}", totals.total_private_hugetlb);
        let swap = format!("{:>4}", totals.total_swap);
        let swap_pss = format!("{:>7}", totals.total_swap_pss);
        let locked = format!("{:>6}", totals.total_locked);
        let thp_eligible = format!("{:>11}", totals.total_thp_eligible);

        output.push_str(&format!(
            "                                         {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} KB \n",
            size, rss, pss, pss_dirty, referenced, anonymous, ksm, lazy_free, shmem_pmd_mapped, file_pmd_mapped, shared_hugetlb, private_hugetlb, swap, swap_pss, locked, thp_eligible
        ));
        output
    }

    /// 格式化完整格式输出（-XX，不含进程信息行）
    fn format_everything_mappings(&self, _pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();

        // 输出列标题（除非是安静模式）
        if !self.quiet {
            output.push_str(
                "     Address Perm   Offset Device  Inode  Size KernelPageSize MMUPageSize  Rss  Pss Pss_Dirty Shared_Clean Shared_Dirty Private_Clean Private_Dirty Referenced Anonymous KSM LazyFree AnonHugePages ShmemPmdMapped FilePmdMapped Shared_Hugetlb Private_Hugetlb Swap SwapPss Locked THPeligible              VmFlags Mapping\n",
            );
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

    /// 格式化完整格式的单个映射
    fn format_mapping_everything(&self, mapping: &MemoryMapping) -> String {
        let addr = format!("{:>12x}", mapping.address_start);
        let perms = &mapping.perms;
        let offset = format!("{:08x}", mapping.offset);
        let pathname = self.format_pathname(&mapping.pathname);

        if self.quiet {
            // 安静模式：紧凑格式（单个空格分隔）
            // 原生 pmap -XX -q 的列宽格式：
            // Address(12) Perm(4) Offset(8) Device(5) Inode(6) Size(5) KernelPageSize(1) MMUPageSize(1)
            // Rss(4) Pss(4) PssDirty(4) SharedClean(4) SharedDirty(1) PrivateClean(1) PrivateDirty(4)
            // Referenced(4) Anonymous(3) KSM(1) LazyFree(1) AnonHugePages(1) ShmemPmdMapped(1) FilePmdMapped(1)
            // SharedHugetlb(1) PrivateHugetlb(1) Swap(1) SwapPss(1) Locked(1) THPeligible(1) VmFlags Mapping
            let device = &mapping.dev;
            let inode = format!("{:>6}", mapping.inode);
            let size = format!("{:>5}", mapping.size);
            let kernel_page_size = format!("{}", mapping.kernel_page_size);
            let mmu_page_size = format!("{}", mapping.mmu_page_size);
            let rss = format!("{:>4}", mapping.rss);
            let pss = format!("{:>4}", mapping.pss);
            let pss_dirty = format!("{:>4}", mapping.pss_dirty);
            let shared_clean = format!("{:>4}", mapping.shared_clean);
            let shared_dirty = format!("{}", mapping.shared_dirty);
            let private_clean = format!("{}", mapping.private_clean);
            let private_dirty = format!("{:>4}", mapping.private_dirty);
            let referenced = format!("{:>4}", mapping.referenced);
            let anonymous = format!("{:>3}", mapping.anonymous);
            let ksm = format!("{}", mapping.ksm);
            let lazy_free = format!("{}", mapping.lazy_free);
            let anon_huge_pages = format!("{}", 0);
            let shmem_pmd_mapped = format!("{}", mapping.shmem_pmd_mapped);
            let file_pmd_mapped = format!("{}", mapping.file_pmd_mapped);
            let shared_hugetlb = format!("{}", mapping.shared_hugetlb);
            let private_hugetlb = format!("{}", mapping.private_hugetlb);
            let swap = format!("{}", mapping.swap);
            let swap_pss = format!("{}", mapping.swap_pss);
            let locked = format!("{}", mapping.locked);
            let thp_eligible = format!("{}", mapping.thp_eligible);
            // VmFlags 在安静模式下，右对齐到固定宽度
            // 原生 pmap 的 VmFlags 列总宽度为 21 个字符（包括前导空格）
            // 但当 VmFlags 是 "rd wr mr mw me"（不包含 ac）时，宽度是 18
            // 注意：format! 的 {:>N} 会在字符串前面添加空格，所以需要减去 1
            let vm_flags_str = &mapping.vm_flags;
            let vm_flags = if vm_flags_str == "rd wr mr mw me" {
                format!("{:>17}", vm_flags_str)
            } else {
                format!("{:>20}", vm_flags_str)
            };

            format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
                addr, perms, offset, device, inode, size, kernel_page_size, mmu_page_size,
                rss, pss, pss_dirty, shared_clean, shared_dirty, private_clean, private_dirty,
                referenced, anonymous, ksm, lazy_free, anon_huge_pages, shmem_pmd_mapped,
                file_pmd_mapped, shared_hugetlb, private_hugetlb, swap, swap_pss, locked,
                thp_eligible, vm_flags, pathname
            )
        } else {
            // 非安静模式：宽格式（与头部对齐）
            let device = format!("{:>6}", mapping.dev);
            let inode = format!("{:>6}", mapping.inode);
            let size = format!("{:>5}", mapping.size);
            let kernel_page_size = format!("{:>14}", mapping.kernel_page_size);
            let mmu_page_size = format!("{:>11}", mapping.mmu_page_size);
            let rss = format!("{:>4}", mapping.rss);
            let pss = format!("{:>4}", mapping.pss);
            let pss_dirty = format!("{:>9}", mapping.pss_dirty);
            let shared_clean = format!("{:>12}", mapping.shared_clean);
            let shared_dirty = format!("{:>12}", mapping.shared_dirty);
            let private_clean = format!("{:>13}", mapping.private_clean);
            let private_dirty = format!("{:>13}", mapping.private_dirty);
            let referenced = format!("{:>10}", mapping.referenced);
            let anonymous = format!("{:>9}", mapping.anonymous);
            let ksm = format!("{:>3}", mapping.ksm);
            let lazy_free = format!("{:>8}", mapping.lazy_free);
            let anon_huge_pages = format!("{:>13}", 0);
            let shmem_pmd_mapped = format!("{:>14}", mapping.shmem_pmd_mapped);
            let file_pmd_mapped = format!("{:>13}", mapping.file_pmd_mapped);
            let shared_hugetlb = format!("{:>14}", mapping.shared_hugetlb);
            let private_hugetlb = format!("{:>15}", mapping.private_hugetlb);
            let swap = format!("{:>4}", mapping.swap);
            let swap_pss = format!("{:>7}", mapping.swap_pss);
            let locked = format!("{:>6}", mapping.locked);
            let thp_eligible = format!("{:>11}", mapping.thp_eligible);
            let vm_flags = format!("{:>20}", &mapping.vm_flags);

            format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
                addr, perms, offset, device, inode, size, kernel_page_size, mmu_page_size,
                rss, pss, pss_dirty, shared_clean, shared_dirty, private_clean, private_dirty,
                referenced, anonymous, ksm, lazy_free, anon_huge_pages, shmem_pmd_mapped,
                file_pmd_mapped, shared_hugetlb, private_hugetlb, swap, swap_pss, locked,
                thp_eligible, vm_flags, pathname
            )
        }
    }

    /// 格式化完整格式的尾部
    fn format_footer_everything(&self, totals: &MappingTotals) -> String {
        let mut output = String::new();
        output.push_str(
            "                                         ===== ============== =========== ==== ==== ========= ============ ============ ============= ============= ========== ========= === ======== ============= ============== ============= ============== =============== ==== ======= ====== =========== \n",
        );
        let size = format!("{:>5}", totals.total_size);
        let kernel_page_size = format!("{:>14}", totals.total_kernel_page_size);
        let mmu_page_size = format!("{:>11}", totals.total_mmu_page_size);
        let rss = format!("{:>4}", totals.total_rss);
        let pss = format!("{:>4}", totals.total_pss);
        let pss_dirty = format!("{:>9}", totals.total_pss_dirty);
        let shared_clean = format!("{:>12}", totals.total_shared_clean);
        let shared_dirty = format!("{:>12}", totals.total_shared_dirty);
        let private_clean = format!("{:>13}", totals.total_private_clean);
        let private_dirty = format!("{:>13}", totals.total_private_dirty);
        let referenced = format!("{:>10}", totals.total_referenced);
        let anonymous = format!("{:>9}", totals.total_anonymous);
        let ksm = format!("{:>3}", totals.total_ksm);
        let lazy_free = format!("{:>8}", totals.total_lazy_free);
        let anon_huge_pages = format!("{:>13}", 0);
        let shmem_pmd_mapped = format!("{:>14}", totals.total_shmem_pmd_mapped);
        let file_pmd_mapped = format!("{:>13}", totals.total_file_pmd_mapped);
        let shared_hugetlb = format!("{:>14}", totals.total_shared_hugetlb);
        let private_hugetlb = format!("{:>15}", totals.total_private_hugetlb);
        let swap = format!("{:>4}", totals.total_swap);
        let swap_pss = format!("{:>7}", totals.total_swap_pss);
        let locked = format!("{:>6}", totals.total_locked);
        let thp_eligible = format!("{:>11}", totals.total_thp_eligible);

        output.push_str(&format!(
            "                                         {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} KB \n",
            size, kernel_page_size, mmu_page_size, rss, pss, pss_dirty, shared_clean, shared_dirty,
            private_clean, private_dirty, referenced, anonymous, ksm, lazy_free, anon_huge_pages,
            shmem_pmd_mapped, file_pmd_mapped, shared_hugetlb, private_hugetlb, swap, swap_pss, locked, thp_eligible
        ));
        output
    }

    /// 格式化设备格式输出（-d，不含进程信息行）
    fn format_device_mappings(&self, _pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();

        // 输出列标题（除非是安静模式）
        if !self.quiet {
            output.push_str("Address           Kbytes Mode  Offset           Device    Mapping\n");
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

    /// 格式化设备格式的单个映射
    fn format_mapping_device(&self, mapping: &MemoryMapping) -> String {
        let addr = self.format_address(mapping.address_start);
        let size = self.format_size(mapping.size);
        let perms = self.format_perms(&mapping.perms);
        let offset = self.format_offset(mapping.offset);
        let device = self.format_device_number(&mapping.dev);
        let pathname = self.format_pathname_default(&mapping.pathname);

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

    // ==================== 自定义格式输出方法 ====================

    /// 格式化自定义格式输出（不含进程信息行）
    ///
    /// 根据 RC 配置中启用的字段生成自定义输出格式。
    /// Address 始终作为第一列，Mapping 如果启用则作为最后一列。
    fn format_custom_mappings(&self, _pid: i32, mappings: &[MemoryMapping]) -> String {
        let mut output = String::new();

        // 获取 RC 配置
        let rc_config = match &self.rc_config {
            Some(config) => config,
            None => return output, // 没有 RC 配置，返回空输出
        };

        // 输出列标题（除非是安静模式）
        if !self.quiet {
            output.push_str(&self.format_custom_header(rc_config));
        }

        // 输出每个映射
        for mapping in mappings {
            output.push_str(&self.format_mapping_custom(mapping, rc_config));
        }

        // 输出尾部（除非是安静模式，且有可求和的字段）
        if !self.quiet && self.has_summable_fields(rc_config) {
            let totals = self.calculate_totals(mappings);
            output.push_str(&self.format_footer_custom(&totals, rc_config));
        }

        output
    }

    /// 格式化自定义格式的列标题
    fn format_custom_header(&self, rc_config: &RcConfig) -> String {
        let mut header = String::new();

        // Address 始终是第一列（12 字符宽度，右对齐）
        header.push_str("     Address");

        // 按 RC 配置中的字段顺序输出列标题（排除 Mapping，它在最后）
        for field in &rc_config.enabled_fields {
            if *field == RcField::Mapping {
                continue; // Mapping 在最后处理
            }
            header.push(' ');
            header.push_str(&self.format_header_field(field));
        }

        // 如果启用了 Mapping，添加到最后
        if rc_config.enabled_fields.contains(&RcField::Mapping) {
            header.push_str(" Mapping");
        }

        // 原生 pmap 在列标题行末尾有一个空格
        header.push(' ');
        header.push('\n');
        header
    }

    /// 格式化单个字段的列标题
    fn format_header_field(&self, field: &RcField) -> String {
        let width = field.column_width();
        let name = field.header_name();
        // 原生 pmap 的列标题格式：右对齐到列宽
        format!("{:>width$}", name, width = width)
    }

    /// 格式化自定义格式的单个映射
    fn format_mapping_custom(&self, mapping: &MemoryMapping, rc_config: &RcConfig) -> String {
        let mut line = String::new();

        // Address 始终是第一列（12 字符宽度，右对齐）
        line.push_str(&format!("{:>12x}", mapping.address_start));

        // 按 RC 配置中的字段顺序输出值（排除 Mapping，它在最后）
        for field in &rc_config.enabled_fields {
            if *field == RcField::Mapping {
                continue; // Mapping 在最后处理
            }
            line.push(' ');
            line.push_str(&self.format_field_value(mapping, field));
        }

        // 如果启用了 Mapping，添加到最后
        if rc_config.enabled_fields.contains(&RcField::Mapping) {
            let pathname = self.format_pathname(&mapping.pathname);
            if !pathname.is_empty() {
                line.push(' ');
                line.push_str(&pathname);
            }
        }

        line.push('\n');
        line
    }

    /// 格式化单个字段的值
    ///
    /// 根据字段类型格式化映射数据，与原生 pmap 输出格式一致。
    fn format_field_value(&self, mapping: &MemoryMapping, field: &RcField) -> String {
        let width = field.column_width();
        match field {
            // Perm: 4 字符，左对齐（原生 pmap 使用原始 4 字符权限，不是 5 字符格式）
            RcField::Perm => format!("{:<width$}", &mapping.perms, width = width),
            // Offset: 8 字符，右对齐，前导零填充
            RcField::Offset => format!("{:0>width$x}", mapping.offset, width = width),
            // Device: 6 字符，右对齐（原始格式如 "fd:00"）
            RcField::Device => format!("{:>width$}", mapping.dev, width = width),
            // Inode: 6 字符，右对齐
            RcField::Inode => format!("{:>width$}", mapping.inode, width = width),
            // 数值字段：右对齐到列宽
            RcField::Size => format!("{:>width$}", mapping.size, width = width),
            RcField::Rss => format!("{:>width$}", mapping.rss, width = width),
            RcField::Pss => format!("{:>width$}", mapping.pss, width = width),
            RcField::SharedClean => format!("{:>width$}", mapping.shared_clean, width = width),
            RcField::SharedDirty => format!("{:>width$}", mapping.shared_dirty, width = width),
            RcField::PrivateClean => format!("{:>width$}", mapping.private_clean, width = width),
            RcField::PrivateDirty => format!("{:>width$}", mapping.private_dirty, width = width),
            RcField::Referenced => format!("{:>width$}", mapping.referenced, width = width),
            RcField::Anonymous => format!("{:>width$}", mapping.anonymous, width = width),
            RcField::AnonHugePages => format!("{:>width$}", 0u64, width = width), // 暂时使用 0
            RcField::Swap => format!("{:>width$}", mapping.swap, width = width),
            RcField::KernelPageSize => {
                format!("{:>width$}", mapping.kernel_page_size, width = width)
            }
            RcField::MmuPageSize => format!("{:>width$}", mapping.mmu_page_size, width = width),
            RcField::Locked => format!("{:>width$}", mapping.locked, width = width),
            RcField::VmFlags => format!("{:>width$}", mapping.vm_flags, width = width),
            RcField::Mapping => String::new(), // Mapping 单独处理
        }
    }

    /// 格式化自定义格式的统计总计
    ///
    /// 生成分隔线和总计行，与原生 pmap 输出格式一致。
    fn format_footer_custom(&self, totals: &MappingTotals, rc_config: &RcConfig) -> String {
        let mut footer = String::new();

        // 分隔线：Address 列位置留空（12 字符）
        footer.push_str("            ");
        for field in &rc_config.enabled_fields {
            if *field == RcField::Mapping {
                continue;
            }
            let width = field.column_width();
            footer.push(' ');
            // 只为数值字段添加分隔线（=====）
            if self.is_summable_field(field) {
                footer.push_str(&"=".repeat(width));
            } else {
                footer.push_str(&" ".repeat(width));
            }
        }
        footer.push_str(" \n");

        // 总计行：Address 列位置留空（12 字符）
        footer.push_str("            ");
        for field in &rc_config.enabled_fields {
            if *field == RcField::Mapping {
                continue;
            }
            footer.push(' ');
            footer.push_str(&self.format_total_value(totals, field));
        }
        footer.push_str(" KB \n");

        footer
    }

    /// 判断字段是否可以求和（用于生成分隔线和总计）
    ///
    /// 只有数值类型的字段才能求和，非数值字段（如 Perm、Offset、Device、VmFlags）不能求和。
    fn is_summable_field(&self, field: &RcField) -> bool {
        matches!(
            field,
            RcField::Size
                | RcField::Rss
                | RcField::Pss
                | RcField::SharedClean
                | RcField::SharedDirty
                | RcField::PrivateClean
                | RcField::PrivateDirty
                | RcField::Referenced
                | RcField::Anonymous
                | RcField::AnonHugePages
                | RcField::Swap
                | RcField::KernelPageSize
                | RcField::MmuPageSize
                | RcField::Locked
                | RcField::Inode // Inode 在总计行显示映射数量
        )
    }

    /// 判断 RC 配置中是否有可求和的字段
    ///
    /// 如果没有可求和的字段，则不输出尾部（分隔线和总计行）。
    fn has_summable_fields(&self, rc_config: &RcConfig) -> bool {
        rc_config
            .enabled_fields
            .iter()
            .any(|field| self.is_summable_field(field))
    }

    /// 格式化总计值
    fn format_total_value(&self, totals: &MappingTotals, field: &RcField) -> String {
        let width = field.column_width();
        match field {
            // 非数值字段：显示空格
            RcField::Perm => format!("{:width$}", "", width = width),
            RcField::Offset => format!("{:width$}", "", width = width),
            RcField::Device => format!("{:width$}", "", width = width),
            RcField::VmFlags => format!("{:width$}", "", width = width),
            // Inode：显示映射数量
            RcField::Inode => format!("{:>width$}", totals.count, width = width),
            // 数值字段：显示总计
            RcField::Size => format!("{:>width$}", totals.total_size, width = width),
            RcField::Rss => format!("{:>width$}", totals.total_rss, width = width),
            RcField::Pss => format!("{:>width$}", totals.total_pss, width = width),
            RcField::SharedClean => format!("{:>width$}", totals.total_shared_clean, width = width),
            RcField::SharedDirty => format!("{:>width$}", totals.total_shared_dirty, width = width),
            RcField::PrivateClean => {
                format!("{:>width$}", totals.total_private_clean, width = width)
            }
            RcField::PrivateDirty => {
                format!("{:>width$}", totals.total_private_dirty, width = width)
            }
            RcField::Referenced => format!("{:>width$}", totals.total_referenced, width = width),
            RcField::Anonymous => format!("{:>width$}", totals.total_anonymous, width = width),
            RcField::AnonHugePages => format!("{:>width$}", 0u64, width = width),
            RcField::Swap => format!("{:>width$}", totals.total_swap, width = width),
            RcField::KernelPageSize => {
                format!("{:>width$}", totals.total_kernel_page_size, width = width)
            }
            RcField::MmuPageSize => {
                format!("{:>width$}", totals.total_mmu_page_size, width = width)
            }
            RcField::Locked => format!("{:>width$}", totals.total_locked, width = width),
            RcField::Mapping => String::new(),
        }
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
            vm_flags: "rd ex mr mw me".to_string(),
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
        assert_eq!(formatter.format_size_with_k(884), "   884K");
        assert_eq!(formatter.format_size_with_k(4), "     4K");
        assert_eq!(formatter.format_size_with_k(12345), " 12345K");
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
        assert_eq!(formatter.format_perms("r-xp"), "r-x--");
        assert_eq!(formatter.format_perms("rw-p"), "rw---");
        assert_eq!(formatter.format_perms("r--p"), "r----");
        assert_eq!(formatter.format_perms("rwxp"), "rwx--");
        assert_eq!(formatter.format_perms("---p"), "-----");
        assert_eq!(formatter.format_perms("r-xs"), "r-x--");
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
        // format_pathname 用于详细模式，保持原样
        assert_eq!(formatter.format_pathname("/usr/bin/bash"), "bash");
        assert_eq!(
            formatter.format_pathname("/usr/lib/x86_64-linux-gnu/libc.so.6"),
            "libc.so.6"
        );
        assert_eq!(formatter.format_pathname("[heap]"), "[heap]");
        assert_eq!(formatter.format_pathname("[stack]"), "[stack]");
        assert_eq!(formatter.format_pathname(""), "");
    }

    #[test]
    fn test_format_pathname_default_no_show_path() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        // format_pathname_default 用于默认模式，转换特殊名称
        assert_eq!(formatter.format_pathname_default("/usr/bin/bash"), "bash");
        assert_eq!(
            formatter.format_pathname_default("/usr/lib/x86_64-linux-gnu/libc.so.6"),
            "libc.so.6"
        );
        assert_eq!(formatter.format_pathname_default("[heap]"), "  [ anon ]");
        assert_eq!(formatter.format_pathname_default("[stack]"), "  [ stack ]");
        assert_eq!(formatter.format_pathname_default(""), "  [ anon ]");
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
                pss_dirty: 0,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 4,
                private_dirty: 0,
                referenced: 4,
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
        assert!(output.contains("r-x--"));
        assert!(output.contains("bash"));
        assert!(output.contains("total"));
    }

    #[test]
    fn test_format_default_quiet() {
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, true);
        let mappings = vec![create_test_mapping()];

        let output = formatter.format(1234, &mappings);
        // 安静模式仍然包含进程信息行（与原生 pmap 一致）
        assert!(output.contains("1234:"));
        // 但不应该包含尾部
        assert!(!output.contains("total"));
        // 应该包含映射内容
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
            pss_dirty: 0,
            shared_clean: 0,
            shared_dirty: 0,
            private_clean: 884,
            private_dirty: 0,
            referenced: 884,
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
        assert!(output.contains("r-x--"));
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
        // 安静模式仍然包含进程信息行（与原生 pmap 一致）
        assert!(output.contains("1234:"));
        // 但不应该包含列标题和尾部
        assert!(!output.contains("Address"));
        assert!(!output.contains("total kB"));
        // 应该包含映射内容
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
            pss_dirty: 0,
            shared_clean: 0,
            shared_dirty: 10,
            private_clean: 0,
            private_dirty: 70,
            referenced: 80,
            anonymous: 80,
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
        }];

        let output = formatter.format(1234, &mappings);
        // Dirty = private_dirty + shared_dirty = 70 + 10 = 80
        assert!(output.contains("     80"));
        // 扩展模式下 [heap] 被转换为 [ anon ]（与原生 pmap 一致）
        assert!(output.contains("[ anon ]"));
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
        // 安静模式仍然包含进程信息行（与原生 pmap 一致）
        assert!(output.contains("1234:"));
        // 但不应该包含列标题和尾部
        assert!(!output.contains("Address"));
        assert!(!output.contains("KB"));
        // 应该包含映射内容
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
        // 安静模式不应该包含列标题和尾部，但应该包含进程信息行
        assert!(output.contains("1234:"));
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
            pss_dirty: 0,
            shared_clean: 100,
            shared_dirty: 50,
            private_clean: 600,
            private_dirty: 50,
            referenced: 800,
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
        // 安静模式不应该包含列标题和尾部，但应该包含进程信息行
        assert!(output.contains("1234:"));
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
            pss_dirty: 0,
            shared_clean: 0,
            shared_dirty: 0,
            private_clean: 4,
            private_dirty: 0,
            referenced: 4,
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
                pss_dirty: 0,
                shared_clean: 100,
                shared_dirty: 50,
                private_clean: 600,
                private_dirty: 50,
                referenced: 800,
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
                pss_dirty: 0,
                shared_clean: 10,
                shared_dirty: 5,
                private_clean: 20,
                private_dirty: 45,
                referenced: 80,
                anonymous: 80,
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
                pss_dirty: 0,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 0,
                referenced: 50,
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
        // 安静模式仍然包含进程信息行（与原生 pmap 一致）
        assert!(output.contains("1234:"));
        // 但不应该包含尾部
        assert!(!output.contains("total"));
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
