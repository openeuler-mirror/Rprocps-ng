//! 输出格式化模块
//!
//! 负责将内存信息格式化为用户可读的输出。
//!
//! # 功能
//!
//! - 支持表格输出格式（默认）
//! - 支持单行输出格式（--line 选项）
//! - 支持所有二进制单位（Bytes, KiB, MiB, GiB, TiB, PiB）
//! - 支持所有十进制单位（KB, MB, GB, TB, PB）
//! - 支持人类可读格式（--human 选项）
//! - 支持 SI 模式（--si 选项）
//!
//! # 示例
//!
//! ```no_run
//! use free::config::Config;
//! use free::formatter::FreeFormatter;
//! use free::types::{MemoryInfo, MemoryStats};
//!
//! let config = Config::default();
//! let formatter = FreeFormatter::new(config);
//! let info = MemoryInfo::new(MemoryStats::default());
//! let output = formatter.format(&info);
//! println!("{}", output);
//! ```

use crate::cli::Cli;
use crate::config::Config;
use crate::models;
use crate::types::{CommitStats, LowHighStats, MemoryInfo, MemoryStats, Unit, WideStats};
use crate::units::UnitConverter;
use std::io::{self, Write};

/// Free 输出格式化器
///
/// 负责将 [`MemoryInfo`] 格式化为表格或单行输出。
#[derive(Debug)]
pub struct FreeFormatter {
    /// 运行时配置
    config: Config,
}

impl FreeFormatter {
    /// 创建新的格式化器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 返回值
    ///
    /// 新的 `FreeFormatter` 实例。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 格式化输出
    ///
    /// 根据配置选择表格或单行输出格式。
    ///
    /// # 参数
    ///
    /// * `info` - 内存信息
    ///
    /// # 返回值
    ///
    /// 格式化后的字符串。
    pub fn format(&self, info: &MemoryInfo) -> String {
        if self.config.line {
            self.format_line(info)
        } else {
            self.format_table(info)
        }
    }

    /// 格式化表格输出
    ///
    /// 输出标准的 free 命令表格格式。
    ///
    /// # 参数
    ///
    /// * `info` - 内存信息
    ///
    /// # 返回值
    ///
    /// 格式化后的表格字符串。
    pub fn format_table(&self, info: &MemoryInfo) -> String {
        let mut output = String::new();

        // 打印表头
        output.push_str(&self.format_header(info.wide.is_some()));

        // 打印内存行
        output.push_str(&self.format_memory_row(&info.memory, info.wide.as_ref()));

        // 打印 Low/High 行（如果有）
        if let Some(ref lowhigh) = info.lowhigh {
            output.push_str(&self.format_lowhigh_rows(lowhigh));
        }

        // 打印 Swap 行
        output.push_str(&self.format_swap_row(&info.memory));

        // 打印 Commit 行（如果有）
        if let Some(ref commit) = info.commit {
            output.push_str(&self.format_commit_row(commit));
        }

        // 打印 Total 行（如果需要）
        if self.config.total {
            output.push_str(&self.format_total_row(&info.memory));
        }

        output
    }

    /// 格式化单行输出
    ///
    /// 输出紧凑的单行格式（--line 选项）。
    ///
    /// # 参数
    ///
    /// * `info` - 内存信息
    ///
    /// # 返回值
    ///
    /// 格式化后的单行字符串。
    pub fn format_line(&self, info: &MemoryInfo) -> String {
        let stats = &info.memory;

        let swap_use = self.convert(stats.swap_used);
        let cach_use = self.convert(stats.buff_cache);
        let mem_use = self.convert(stats.used);
        let mem_free = self.convert(stats.free);

        format!(
            "SwapUse {swap_use:>11} CachUse {cach_use:>11}  MemUse {mem_use:>11} MemFree {mem_free:>11}\n"
        )
    }

    /// 格式化表头
    ///
    /// # 参数
    ///
    /// * `wide` - 是否使用宽格式
    ///
    /// # 返回值
    ///
    /// 表头字符串。
    fn format_header(&self, wide: bool) -> String {
        if wide {
            "               total        used        free      shared     buffers       cache   available\n"
                .to_string()
        } else {
            "               total        used        free      shared  buff/cache   available\n"
                .to_string()
        }
    }

    /// 格式化内存行
    ///
    /// # 参数
    ///
    /// * `stats` - 内存统计
    /// * `wide` - Wide 模式统计（可选）
    ///
    /// # 返回值
    ///
    /// 内存行字符串。
    fn format_memory_row(&self, stats: &MemoryStats, wide: Option<&WideStats>) -> String {
        let total = self.convert(stats.total);
        let used = self.convert(stats.used);
        let free = self.convert(stats.free);
        let shared = self.convert(stats.shared);
        let available = self.convert(stats.available);

        if let Some(w) = wide {
            let buffers = self.convert(w.buffers);
            let cache = self.convert(w.cache);
            format!(
                "Mem:    {total:>12}{used:>12}{free:>12}{shared:>12}{buffers:>12}{cache:>12}{available:>12}\n"
            )
        } else {
            let buff_cache = self.convert(stats.buff_cache);
            format!(
                "Mem:    {total:>12}{used:>12}{free:>12}{shared:>12}{buff_cache:>12}{available:>12}\n"
            )
        }
    }

    /// 格式化 Low/High 内存行
    ///
    /// # 参数
    ///
    /// * `lowhigh` - Low/High 内存统计
    ///
    /// # 返回值
    ///
    /// Low 和 High 行字符串。
    fn format_lowhigh_rows(&self, lowhigh: &LowHighStats) -> String {
        let low_total = self.convert(lowhigh.low_total);
        let low_used = self.convert(lowhigh.low_used);
        let low_free = self.convert(lowhigh.low_free);

        let high_total = self.convert(lowhigh.high_total);
        let high_used = self.convert(lowhigh.high_used);
        let high_free = self.convert(lowhigh.high_free);

        format!(
            "Low:    {low_total:>12}{low_used:>12}{low_free:>12}\n\
             High:   {high_total:>12}{high_used:>12}{high_free:>12}\n"
        )
    }

    /// 格式化 Swap 行
    ///
    /// # 参数
    ///
    /// * `stats` - 内存统计
    ///
    /// # 返回值
    ///
    /// Swap 行字符串。
    fn format_swap_row(&self, stats: &MemoryStats) -> String {
        let swap_total = self.convert(stats.swap_total);
        let swap_used = self.convert(stats.swap_used);
        let swap_free = self.convert(stats.swap_free);

        format!("Swap:   {swap_total:>12}{swap_used:>12}{swap_free:>12}\n")
    }

    /// 格式化 Commit 行
    ///
    /// # 参数
    ///
    /// * `commit` - 提交内存统计
    ///
    /// # 返回值
    ///
    /// Commit 行字符串。
    fn format_commit_row(&self, commit: &CommitStats) -> String {
        let limit = self.convert(commit.limit);
        let committed = self.convert(commit.committed);
        let free = self.convert(commit.free);

        format!("Comm:   {limit:>12}{committed:>12}{free:>12}\n")
    }

    /// 格式化 Total 行
    ///
    /// # 参数
    ///
    /// * `stats` - 内存统计
    ///
    /// # 返回值
    ///
    /// Total 行字符串。
    fn format_total_row(&self, stats: &MemoryStats) -> String {
        let total = self.convert(stats.total.saturating_add(stats.swap_total));
        let used = self.convert(stats.used.saturating_add(stats.swap_used));
        let free = self.convert(stats.free.saturating_add(stats.swap_free));

        format!("Total:  {total:>12}{used:>12}{free:>12}\n")
    }

    /// 转换单位
    ///
    /// 将 KiB 单位的值转换为目标单位的字符串表示。
    ///
    /// # 参数
    ///
    /// * `value_kib` - 以 KiB 为单位的内存值
    ///
    /// # 返回值
    ///
    /// 转换后的字符串。
    pub fn convert(&self, value_kib: u64) -> String {
        if self.config.human_readable {
            self.humanize(value_kib)
        } else {
            self.scale(value_kib).to_string()
        }
    }

    /// 缩放值到指定单位
    ///
    /// # 参数
    ///
    /// * `value_kib` - 以 KiB 为单位的内存值
    ///
    /// # 返回值
    ///
    /// 转换后的整数值。
    fn scale(&self, value_kib: u64) -> u64 {
        match self.config.unit {
            Unit::Bytes => value_kib.saturating_mul(1024),
            Unit::Kibi => value_kib,
            Unit::Mebi => value_kib / 1024,
            Unit::Gibi => value_kib / (1024 * 1024),
            Unit::Tebi => value_kib / (1024 * 1024 * 1024),
            Unit::Pebi => value_kib / (1024_u64 * 1024 * 1024 * 1024),
            Unit::Kilo => value_kib.saturating_mul(1024) / 1000,
            Unit::Mega => value_kib.saturating_mul(1024) / 1_000_000,
            Unit::Giga => value_kib.saturating_mul(1024) / 1_000_000_000,
            Unit::Tera => value_kib.saturating_mul(1024) / 1_000_000_000_000,
            Unit::Peta => value_kib.saturating_mul(1024) / 1_000_000_000_000_000,
        }
    }

    /// 转换为人类可读格式
    ///
    /// 自动选择合适的单位，并格式化为易读的字符串。
    ///
    /// # 参数
    ///
    /// * `value_kib` - 以 KiB 为单位的内存值
    ///
    /// # 返回值
    ///
    /// 带单位后缀的字符串。
    pub fn humanize(&self, value_kib: u64) -> String {
        if value_kib == 0 {
            return "0B".to_string();
        }

        let bytes = value_kib.saturating_mul(1024);

        if self.config.si {
            self.humanize_si(bytes as f64)
        } else {
            self.humanize_binary(bytes as f64)
        }
    }

    /// SI 单位人类可读格式
    ///
    /// 使用 1000 进制转换，后缀为 K, M, G, T, P。
    fn humanize_si(&self, bytes: f64) -> String {
        const K: f64 = 1_000.0;
        const M: f64 = 1_000_000.0;
        const G: f64 = 1_000_000_000.0;
        const T: f64 = 1_000_000_000_000.0;
        const P: f64 = 1_000_000_000_000_000.0;

        if bytes >= P {
            Self::format_human_value(bytes / P, "P")
        } else if bytes >= T {
            Self::format_human_value(bytes / T, "T")
        } else if bytes >= G {
            Self::format_human_value(bytes / G, "G")
        } else if bytes >= M {
            Self::format_human_value(bytes / M, "M")
        } else {
            Self::format_human_value(bytes / K, "K")
        }
    }

    /// 二进制单位人类可读格式
    ///
    /// 使用 1024 进制转换，后缀为 Ki, Mi, Gi, Ti, Pi。
    fn humanize_binary(&self, bytes: f64) -> String {
        const K: f64 = 1024.0;
        const M: f64 = 1024.0 * 1024.0;
        const G: f64 = 1024.0 * 1024.0 * 1024.0;
        const T: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;
        const P: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0;

        if bytes >= P {
            Self::format_human_value(bytes / P, "Pi")
        } else if bytes >= T {
            Self::format_human_value(bytes / T, "Ti")
        } else if bytes >= G {
            Self::format_human_value(bytes / G, "Gi")
        } else if bytes >= M {
            Self::format_human_value(bytes / M, "Mi")
        } else {
            Self::format_human_value(bytes / K, "Ki")
        }
    }

    /// 格式化人类可读值
    ///
    /// 根据值的大小决定显示格式：
    /// - 值小于 10：显示一位小数
    /// - 值大于等于 10：显示整数
    fn format_human_value(value: f64, suffix: &str) -> String {
        if value < 10.0 {
            format!("{:.1}{}", (value * 10.0).round() / 10.0, suffix)
        } else {
            format!("{:.0}{}", value.floor(), suffix)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== 辅助函数 ==========

    /// 创建默认配置
    fn create_default_config() -> Config {
        Config::default()
    }

    /// 创建指定单位的配置
    fn create_config_with_unit(unit: Unit) -> Config {
        Config {
            unit,
            ..Config::default()
        }
    }

    /// 创建人类可读格式配置
    fn create_human_config(si: bool) -> Config {
        Config {
            human_readable: true,
            si,
            ..Config::default()
        }
    }

    /// 创建测试用的 MemoryInfo
    fn create_test_memory_info() -> MemoryInfo {
        let memory = MemoryStats {
            total: 16_000_000,
            used: 8_000_000,
            free: 4_000_000,
            shared: 100_000,
            buff_cache: 4_000_000,
            available: 8_000_000,
            swap_total: 8_000_000,
            swap_used: 2_000_000,
            swap_free: 6_000_000,
        };

        MemoryInfo::new(memory)
    }

    // ========== FreeFormatter 基本测试 ==========

    /// 测试创建格式化器
    #[test]
    fn test_formatter_new() {
        let config = create_default_config();
        let _formatter = FreeFormatter::new(config);
    }

    /// 测试 format 方法选择表格输出
    #[test]
    fn test_format_selects_table() {
        let config = create_default_config();
        let formatter = FreeFormatter::new(config);
        let info = create_test_memory_info();

        let output = formatter.format(&info);
        assert!(output.contains("Mem:"));
        assert!(output.contains("Swap:"));
    }

    /// 测试 format 方法选择单行输出
    #[test]
    fn test_format_selects_line() {
        let config = Config {
            line: true,
            ..Config::default()
        };
        let formatter = FreeFormatter::new(config);
        let info = create_test_memory_info();

        let output = formatter.format(&info);
        assert!(output.contains("SwapUse"));
        assert!(output.contains("MemFree"));
    }

    // ========== 表格输出测试 ==========

    /// 测试基本表格输出
    #[test]
    fn test_format_table_basic() {
        let config = create_default_config();
        let formatter = FreeFormatter::new(config);
        let info = create_test_memory_info();

        let output = formatter.format_table(&info);

        assert!(output.contains("total"));
        assert!(output.contains("used"));
        assert!(output.contains("free"));
        assert!(output.contains("Mem:"));
        assert!(output.contains("Swap:"));
    }

    /// 测试表头（普通模式）
    #[test]
    fn test_format_header_normal() {
        let config = create_default_config();
        let formatter = FreeFormatter::new(config);

        let header = formatter.format_header(false);
        assert!(header.contains("buff/cache"));
        assert!(!header.contains("buffers"));
    }

    /// 测试表头（宽模式）
    #[test]
    fn test_format_header_wide() {
        let config = create_default_config();
        let formatter = FreeFormatter::new(config);

        let header = formatter.format_header(true);
        assert!(header.contains("buffers"));
        assert!(header.contains("cache"));
        assert!(!header.contains("buff/cache"));
    }

    /// 测试带 Low/High 的表格输出
    #[test]
    fn test_format_table_with_lowhigh() {
        let config = create_default_config();
        let formatter = FreeFormatter::new(config);

        let lowhigh = LowHighStats {
            low_total: 12_000_000,
            low_used: 6_000_000,
            low_free: 6_000_000,
            high_total: 4_000_000,
            high_used: 2_000_000,
            high_free: 2_000_000,
        };

        let info = create_test_memory_info().with_lowhigh(lowhigh);
        let output = formatter.format_table(&info);

        assert!(output.contains("Low:"));
        assert!(output.contains("High:"));
    }

    /// 测试带 Commit 的表格输出
    #[test]
    fn test_format_table_with_commit() {
        let config = create_default_config();
        let formatter = FreeFormatter::new(config);

        let commit = CommitStats {
            limit: 20_000_000,
            committed: 12_000_000,
            free: 8_000_000,
        };

        let info = create_test_memory_info().with_commit(commit);
        let output = formatter.format_table(&info);

        assert!(output.contains("Comm:"));
    }

    /// 测试带 Total 的表格输出
    #[test]
    fn test_format_table_with_total() {
        let config = Config {
            total: true,
            ..Config::default()
        };
        let formatter = FreeFormatter::new(config);
        let info = create_test_memory_info();

        let output = formatter.format_table(&info);
        assert!(output.contains("Total:"));
    }

    /// 测试带 Wide 的表格输出
    #[test]
    fn test_format_table_with_wide() {
        let config = Config {
            wide: true,
            ..Config::default()
        };
        let formatter = FreeFormatter::new(config);

        let wide = WideStats {
            buffers: 500_000,
            cache: 3_500_000,
        };

        let info = create_test_memory_info().with_wide(wide);
        let output = formatter.format_table(&info);

        assert!(output.contains("buffers"));
        assert!(output.contains("cache"));
    }

    // ========== 单行输出测试 ==========

    /// 测试单行输出格式
    #[test]
    fn test_format_line() {
        let config = create_default_config();
        let formatter = FreeFormatter::new(config);
        let info = create_test_memory_info();

        let output = formatter.format_line(&info);

        assert!(output.contains("SwapUse"));
        assert!(output.contains("CachUse"));
        assert!(output.contains("MemUse"));
        assert!(output.contains("MemFree"));
    }

    // ========== 二进制单位转换测试 ==========

    /// 测试 Bytes 单位转换
    #[test]
    fn test_convert_bytes() {
        let config = create_config_with_unit(Unit::Bytes);
        let formatter = FreeFormatter::new(config);

        // 1 KiB = 1024 bytes
        assert_eq!(formatter.convert(1), "1024");
        // 1024 KiB = 1048576 bytes
        assert_eq!(formatter.convert(1024), "1048576");
    }

    /// 测试 Kibi (KiB) 单位转换
    #[test]
    fn test_convert_kibi() {
        let config = create_config_with_unit(Unit::Kibi);
        let formatter = FreeFormatter::new(config);

        // KiB 保持不变
        assert_eq!(formatter.convert(1), "1");
        assert_eq!(formatter.convert(1024), "1024");
        assert_eq!(formatter.convert(2048), "2048");
    }

    /// 测试 Mebi (MiB) 单位转换
    #[test]
    fn test_convert_mebi() {
        let config = create_config_with_unit(Unit::Mebi);
        let formatter = FreeFormatter::new(config);

        // 1024 KiB = 1 MiB
        assert_eq!(formatter.convert(1024), "1");
        assert_eq!(formatter.convert(2048), "2");
        assert_eq!(formatter.convert(512), "0"); // 向下取整
    }

    /// 测试 Gibi (GiB) 单位转换
    #[test]
    fn test_convert_gibi() {
        let config = create_config_with_unit(Unit::Gibi);
        let formatter = FreeFormatter::new(config);

        // 1024 * 1024 KiB = 1 GiB
        assert_eq!(formatter.convert(1024 * 1024), "1");
        assert_eq!(formatter.convert(2 * 1024 * 1024), "2");
    }

    /// 测试 Tebi (TiB) 单位转换
    #[test]
    fn test_convert_tebi() {
        let config = create_config_with_unit(Unit::Tebi);
        let formatter = FreeFormatter::new(config);

        // 1024^3 KiB = 1 TiB
        assert_eq!(formatter.convert(1024 * 1024 * 1024), "1");
    }

    /// 测试 Pebi (PiB) 单位转换
    #[test]
    fn test_convert_pebi() {
        let config = create_config_with_unit(Unit::Pebi);
        let formatter = FreeFormatter::new(config);

        // 1024^4 KiB = 1 PiB
        let one_pib_in_kib = 1024_u64 * 1024 * 1024 * 1024;
        assert_eq!(formatter.convert(one_pib_in_kib), "1");
        assert_eq!(formatter.convert(2 * one_pib_in_kib), "2");
    }

    // ========== 十进制单位转换测试 ==========

    /// 测试 Kilo (KB) 单位转换
    #[test]
    fn test_convert_kilo() {
        let config = create_config_with_unit(Unit::Kilo);
        let formatter = FreeFormatter::new(config);

        // 1 KiB = 1024 bytes = 1.024 KB ≈ 1 KB
        assert_eq!(formatter.convert(1), "1");
        // 1000 KiB = 1024000 bytes = 1024 KB
        assert_eq!(formatter.convert(1000), "1024");
    }

    /// 测试 Mega (MB) 单位转换
    #[test]
    fn test_convert_mega() {
        let config = create_config_with_unit(Unit::Mega);
        let formatter = FreeFormatter::new(config);

        // 1000 KiB = 1024000 bytes ≈ 1 MB
        assert_eq!(formatter.convert(1000), "1");
        // 10000 KiB = 10240000 bytes ≈ 10 MB
        assert_eq!(formatter.convert(10000), "10");
    }

    /// 测试 Giga (GB) 单位转换
    #[test]
    fn test_convert_giga() {
        let config = create_config_with_unit(Unit::Giga);
        let formatter = FreeFormatter::new(config);

        // 1000000 KiB = 1024000000 bytes ≈ 1 GB
        assert_eq!(formatter.convert(1_000_000), "1");
    }

    /// 测试 Tera (TB) 单位转换
    #[test]
    fn test_convert_tera() {
        let config = create_config_with_unit(Unit::Tera);
        let formatter = FreeFormatter::new(config);

        // 1000000000 KiB ≈ 1 TB
        assert_eq!(formatter.convert(1_000_000_000), "1");
    }

    /// 测试 Peta (PB) 单位转换
    #[test]
    fn test_convert_peta() {
        let config = create_config_with_unit(Unit::Peta);
        let formatter = FreeFormatter::new(config);

        // 1000000000000 KiB ≈ 1 PB
        assert_eq!(formatter.convert(1_000_000_000_000), "1");
    }

    // ========== 人类可读格式测试（二进制） ==========

    /// 测试二进制人类可读格式 - 小值
    #[test]
    fn test_humanize_binary_small() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        // 1 KiB = 1024 bytes
        assert_eq!(formatter.humanize(1), "1.0Ki");
    }

    /// 测试二进制人类可读格式 - MiB 级别
    #[test]
    fn test_humanize_binary_mebi() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        // 1024 KiB = 1 MiB
        assert_eq!(formatter.humanize(1024), "1.0Mi");
    }

    /// 测试二进制人类可读格式 - GiB 级别
    #[test]
    fn test_humanize_binary_gibi() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        // 1024 * 1024 KiB = 1 GiB
        assert_eq!(formatter.humanize(1024 * 1024), "1.0Gi");
    }

    /// 测试二进制人类可读格式 - TiB 级别
    #[test]
    fn test_humanize_binary_tebi() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        // 1024^3 KiB = 1 TiB
        assert_eq!(formatter.humanize(1024 * 1024 * 1024), "1.0Ti");
    }

    /// 测试二进制人类可读格式 - PiB 级别
    #[test]
    fn test_humanize_binary_pebi() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        // 1024^4 KiB = 1 PiB
        let one_pib_in_kib = 1024_u64 * 1024 * 1024 * 1024;
        assert_eq!(formatter.humanize(one_pib_in_kib), "1.0Pi");
    }

    // ========== 人类可读格式测试（SI） ==========

    /// 测试 SI 人类可读格式 - MB 级别
    #[test]
    fn test_humanize_si_mega() {
        let config = create_human_config(true);
        let formatter = FreeFormatter::new(config);

        // 1000 KiB ≈ 1.024 MB
        let result = formatter.humanize(1000);
        assert!(result.starts_with("1.0") && result.ends_with("M"));
    }

    /// 测试 SI 人类可读格式 - GB 级别
    #[test]
    fn test_humanize_si_giga() {
        let config = create_human_config(true);
        let formatter = FreeFormatter::new(config);

        // 1000000 KiB ≈ 1.024 GB
        let result = formatter.humanize(1_000_000);
        assert!(result.starts_with("1.0") && result.ends_with("G"));
    }

    /// 测试 SI 人类可读格式 - TB 级别
    #[test]
    fn test_humanize_si_tera() {
        let config = create_human_config(true);
        let formatter = FreeFormatter::new(config);

        // 1000000000 KiB ≈ 1.024 TB
        let result = formatter.humanize(1_000_000_000);
        assert!(result.starts_with("1.0") && result.ends_with("T"));
    }

    // ========== 小数规则测试 ==========

    /// 测试值小于 10 时显示一位小数
    #[test]
    fn test_humanize_decimal_less_than_10() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        // 1.5 MiB = 1536 KiB
        let result = formatter.humanize(1536);
        assert_eq!(result, "1.5Mi");
    }

    /// 测试值大于等于 10 时显示整数
    #[test]
    fn test_humanize_integer_greater_than_10() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        // 15 MiB = 15360 KiB
        let result = formatter.humanize(15360);
        assert_eq!(result, "15Mi");
    }

    // ========== 边界值测试 ==========

    /// 测试零值（人类可读）
    #[test]
    fn test_humanize_zero() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        assert_eq!(formatter.humanize(0), "0B");
    }

    /// 测试零值转换（非人类可读）
    #[test]
    fn test_convert_zero() {
        let config = create_config_with_unit(Unit::Mebi);
        let formatter = FreeFormatter::new(config);

        assert_eq!(formatter.convert(0), "0");
    }

    /// 测试大值（接近 u64::MAX）
    #[test]
    fn test_large_value() {
        let config = create_human_config(false);
        let formatter = FreeFormatter::new(config);

        // 使用一个大值但不会溢出的值
        let large_value = u64::MAX / 2 / 1024;
        let result = formatter.humanize(large_value);
        // 应该使用 Pi 或 Ti 单位
        assert!(result.ends_with("Pi") || result.ends_with("Ti"));
    }

    /// 测试溢出保护
    #[test]
    fn test_overflow_protection() {
        let config = create_config_with_unit(Unit::Bytes);
        let formatter = FreeFormatter::new(config);

        // 使用 saturating_mul 应该防止溢出
        let result = formatter.scale(u64::MAX);
        assert_eq!(result, u64::MAX); // saturating_mul 返回 MAX
    }

    // ========== Total 行计算测试 ==========

    /// 测试 Total 行计算正确性
    #[test]
    fn test_total_row_calculation() {
        let config = Config {
            total: true,
            ..Config::default()
        };
        let formatter = FreeFormatter::new(config);

        let memory = MemoryStats {
            total: 16_000_000,
            used: 8_000_000,
            free: 4_000_000,
            shared: 100_000,
            buff_cache: 4_000_000,
            available: 8_000_000,
            swap_total: 8_000_000,
            swap_used: 2_000_000,
            swap_free: 6_000_000,
        };

        let info = MemoryInfo::new(memory);
        let output = formatter.format_table(&info);

        // Total 行应该包含 memory + swap 的总和
        // total = 16_000_000 + 8_000_000 = 24_000_000
        // used = 8_000_000 + 2_000_000 = 10_000_000
        // free = 4_000_000 + 6_000_000 = 10_000_000
        assert!(output.contains("Total:"));
        assert!(output.contains("24000000"));
        assert!(output.contains("10000000"));
    }
}

// ============================================================================
// 向后兼容层 - 保留旧的 Formatter 结构体供 runner.rs 使用
// 在任务 6 完成后可以移除
// ============================================================================

/// 旧版输出格式化器（向后兼容）
///
/// 此结构体保留用于与现有 runner.rs 兼容。
/// 在任务 6 完成后将被移除。
#[deprecated(note = "请使用 FreeFormatter")]
pub struct Formatter {
    converter: UnitConverter,
}

#[allow(deprecated)]
impl Formatter {
    /// 从命令行参数创建格式化器
    pub fn new(cli: &Cli) -> Self {
        Self {
            converter: UnitConverter::from_cli(cli),
        }
    }

    /// 格式化表格输出
    pub fn format_table<W: Write>(
        &self,
        writer: &mut W,
        info: &models::MemoryInfo,
        cli: &Cli,
    ) -> io::Result<()> {
        // 打印表头
        self.print_header(writer, info.wide.is_some())?;

        // 打印内存行
        self.print_memory_row(writer, &info.memory, info.wide.as_ref())?;

        // 打印 Low/High 行（如果有）
        if let Some(ref lowhigh) = info.lowhigh {
            self.print_lowhigh_rows(writer, lowhigh)?;
        }

        // 打印 Swap 行
        self.print_swap_row(writer, &info.memory)?;

        // 打印 Commit 行（如果有）
        if let Some(ref commit) = info.commit {
            self.print_commit_row(writer, commit)?;
        }

        // 打印 Total 行（如果需要）
        if cli.total {
            self.print_total_row(writer, &info.memory)?;
        }

        Ok(())
    }

    /// 格式化单行输出
    pub fn format_line<W: Write>(
        &self,
        writer: &mut W,
        info: &models::MemoryInfo,
    ) -> io::Result<()> {
        let stats = &info.memory;

        let swap_use = self.converter.convert(stats.swap_used);
        let cach_use = self.converter.convert(stats.buff_cache);
        let mem_use = self.converter.convert(stats.used);
        let mem_free = self.converter.convert(stats.free);

        writeln!(
            writer,
            "SwapUse {swap_use:>11} CachUse {cach_use:>11}  MemUse {mem_use:>11} MemFree {mem_free:>11}"
        )
    }

    /// 打印表头
    fn print_header<W: Write>(&self, writer: &mut W, wide: bool) -> io::Result<()> {
        if wide {
            writeln!(
                writer,
                "               total        used        free      shared     buffers       cache   available"
            )
        } else {
            writeln!(
                writer,
                "               total        used        free      shared  buff/cache   available"
            )
        }
    }

    /// 打印内存行
    fn print_memory_row<W: Write>(
        &self,
        writer: &mut W,
        stats: &models::MemoryStats,
        wide: Option<&models::WideStats>,
    ) -> io::Result<()> {
        let total = self.converter.convert(stats.total);
        let used = self.converter.convert(stats.used);
        let free = self.converter.convert(stats.free);
        let shared = self.converter.convert(stats.shared);
        let available = self.converter.convert(stats.available);

        if let Some(w) = wide {
            let buffers = self.converter.convert(w.buffers);
            let cache = self.converter.convert(w.cache);
            writeln!(
                writer,
                "Mem:    {total:>12}{used:>12}{free:>12}{shared:>12}{buffers:>12}{cache:>12}{available:>12}"
            )
        } else {
            let buff_cache = self.converter.convert(stats.buff_cache);
            writeln!(
                writer,
                "Mem:    {total:>12}{used:>12}{free:>12}{shared:>12}{buff_cache:>12}{available:>12}"
            )
        }
    }

    /// 打印 Low/High 内存行
    fn print_lowhigh_rows<W: Write>(
        &self,
        writer: &mut W,
        lowhigh: &models::LowHighStats,
    ) -> io::Result<()> {
        let low_total = self.converter.convert(lowhigh.low_total);
        let low_used = self.converter.convert(lowhigh.low_used);
        let low_free = self.converter.convert(lowhigh.low_free);

        writeln!(
            writer,
            "Low:    {low_total:>12}{low_used:>12}{low_free:>12}"
        )?;

        let high_total = self.converter.convert(lowhigh.high_total);
        let high_used = self.converter.convert(lowhigh.high_used);
        let high_free = self.converter.convert(lowhigh.high_free);

        writeln!(
            writer,
            "High:   {high_total:>12}{high_used:>12}{high_free:>12}"
        )
    }

    /// 打印 Swap 行
    fn print_swap_row<W: Write>(
        &self,
        writer: &mut W,
        stats: &models::MemoryStats,
    ) -> io::Result<()> {
        let swap_total = self.converter.convert(stats.swap_total);
        let swap_used = self.converter.convert(stats.swap_used);
        let swap_free = self.converter.convert(stats.swap_free);

        writeln!(
            writer,
            "Swap:   {swap_total:>12}{swap_used:>12}{swap_free:>12}"
        )
    }

    /// 打印 Commit 行
    fn print_commit_row<W: Write>(
        &self,
        writer: &mut W,
        commit: &models::CommitStats,
    ) -> io::Result<()> {
        let limit = self.converter.convert(commit.limit);
        let committed = self.converter.convert(commit.committed);
        let free = self.converter.convert(commit.free);

        writeln!(writer, "Comm:   {limit:>12}{committed:>12}{free:>12}")
    }

    /// 打印 Total 行
    fn print_total_row<W: Write>(
        &self,
        writer: &mut W,
        stats: &models::MemoryStats,
    ) -> io::Result<()> {
        let total = self
            .converter
            .convert(stats.total.saturating_add(stats.swap_total));
        let used = self
            .converter
            .convert(stats.used.saturating_add(stats.swap_used));
        let free = self
            .converter
            .convert(stats.free.saturating_add(stats.swap_free));

        writeln!(writer, "Total:  {total:>12}{used:>12}{free:>12}")
    }
}
