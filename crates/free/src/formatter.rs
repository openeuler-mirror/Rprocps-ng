//! 输出格式化模块
//!
//! 负责将内存信息格式化为用户可读的输出。

use crate::cli::Cli;
use crate::models::*;
use crate::units::UnitConverter;
use std::io::{self, Write};

/// 输出格式化器
///
/// 负责将 MemoryInfo 格式化为表格或单行输出。
pub struct Formatter {
    converter: UnitConverter,
}

impl Formatter {
    /// 从命令行参数创建格式化器
    pub fn new(cli: &Cli) -> Self {
        Self {
            converter: UnitConverter::from_cli(cli),
        }
    }

    /// 格式化表格输出
    ///
    /// 输出标准的 free 命令表格格式。
    pub fn format_table<W: Write>(
        &self,
        writer: &mut W,
        info: &MemoryInfo,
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
    ///
    /// 输出紧凑的单行格式（--line 选项）。
    pub fn format_line<W: Write>(
        &self,
        writer: &mut W,
        info: &MemoryInfo,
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
        stats: &MemoryStats,
        wide: Option<&WideStats>,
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
        lowhigh: &LowHighStats,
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
        stats: &MemoryStats,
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
        commit: &CommitStats,
    ) -> io::Result<()> {
        let limit = self.converter.convert(commit.limit);
        let committed = self.converter.convert(commit.committed);
        let free = self.converter.convert(commit.free);
        
        writeln!(
            writer,
            "Comm:   {limit:>12}{committed:>12}{free:>12}"
        )
    }

    /// 打印 Total 行
    fn print_total_row<W: Write>(
        &self,
        writer: &mut W,
        stats: &MemoryStats,
    ) -> io::Result<()> {
        let total = self.converter.convert(
            stats.total.saturating_add(stats.swap_total)
        );
        let used = self.converter.convert(
            stats.used.saturating_add(stats.swap_used)
        );
        let free = self.converter.convert(
            stats.free.saturating_add(stats.swap_free)
        );
        
        writeln!(
            writer,
            "Total:  {total:>12}{used:>12}{free:>12}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    // 创建测试用的 Cli
    fn create_test_cli() -> Cli {
        Cli::parse_from(&["free"])
    }

    // 创建测试用的 MemoryInfo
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

    #[test]
    fn test_formatter_new() {
        let cli = create_test_cli();
        let formatter = Formatter::new(&cli);
        // 只是确保可以创建
        assert!(true);
    }

    #[test]
    fn test_format_table_basic() {
        let cli = create_test_cli();
        let formatter = Formatter::new(&cli);
        let info = create_test_memory_info();
        
        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();
        
        let output_str = String::from_utf8(output).unwrap();
        
        // 检查输出包含关键元素
        assert!(output_str.contains("total"));
        assert!(output_str.contains("used"));
        assert!(output_str.contains("free"));
        assert!(output_str.contains("Mem:"));
        assert!(output_str.contains("Swap:"));
    }

    #[test]
    fn test_format_line() {
        let cli = create_test_cli();
        let formatter = Formatter::new(&cli);
        let info = create_test_memory_info();
        
        let mut output = Vec::new();
        formatter.format_line(&mut output, &info).unwrap();
        
        let output_str = String::from_utf8(output).unwrap();
        
        // 检查单行输出格式
        assert!(output_str.contains("SwapUse"));
        assert!(output_str.contains("CachUse"));
        assert!(output_str.contains("MemUse"));
        assert!(output_str.contains("MemFree"));
    }

    #[test]
    fn test_print_header_normal() {
        let cli = create_test_cli();
        let formatter = Formatter::new(&cli);
        
        let mut output = Vec::new();
        formatter.print_header(&mut output, false).unwrap();
        
        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("buff/cache"));
        assert!(!output_str.contains("buffers"));
    }

    #[test]
    fn test_print_header_wide() {
        let cli = create_test_cli();
        let formatter = Formatter::new(&cli);
        
        let mut output = Vec::new();
        formatter.print_header(&mut output, true).unwrap();
        
        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("buffers"));
        assert!(output_str.contains("cache"));
    }

    #[test]
    fn test_format_with_lowhigh() {
        let cli = create_test_cli();
        let formatter = Formatter::new(&cli);
        
        let lowhigh = LowHighStats {
            low_total: 12_000_000,
            low_used: 6_000_000,
            low_free: 6_000_000,
            high_total: 4_000_000,
            high_used: 2_000_000,
            high_free: 2_000_000,
        };
        
        let info = create_test_memory_info().with_lowhigh(lowhigh);
        
        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();
        
        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Low:"));
        assert!(output_str.contains("High:"));
    }

    #[test]
    fn test_format_with_commit() {
        let cli = create_test_cli();
        let formatter = Formatter::new(&cli);
        
        let commit = CommitStats {
            limit: 20_000_000,
            committed: 12_000_000,
            free: 8_000_000,
        };
        
        let info = create_test_memory_info().with_commit(commit);
        
        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();
        
        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Comm:"));
    }
}