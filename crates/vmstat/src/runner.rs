//! 运行器模块
//!
//! 负责控制 vmstat 命令的执行流程

use crate::collector::VmStatCollector;
use crate::config::Config;
use crate::formatter::VmstatFormatter;
use crate::types::OutputMode;
use crate::Result;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

/// Vmstat 运行器
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 数据采集器
    collector: VmStatCollector,
    /// 输出格式化器
    formatter: VmstatFormatter,
}

impl Runner {
    /// 创建新的运行器
    pub fn new(config: Config) -> Self {
        let formatter = VmstatFormatter::new(
            config.mode,
            config.wide,
            config.timestamp,
            config.active,
            config.unit,
        );
        
        Self {
            config,
            collector: VmStatCollector::new(),
            formatter,
        }
    }

    /// 执行主逻辑
    ///
    /// 返回退出码：0 表示成功，非 0 表示失败
    pub fn run(&mut self) -> i32 {
        let result = match self.config.mode {
            OutputMode::Default => self.run_default_mode(),
            OutputMode::MemoryStats => self.run_memory_stats(),
            OutputMode::DiskStats => self.run_disk_stats(),
            OutputMode::DiskSummary => self.run_disk_summary(),
            OutputMode::PartitionStats => self.run_partition_stats(),
            OutputMode::SlabInfo => self.run_slab_info(),
            OutputMode::Forks => self.run_forks(),
        };

        match result {
            Ok(_) => 0,
            Err(e) => {
                eprintln!("vmstat: {}", e);
                e.exit_code()
            }
        }
    }

    /// 运行默认模式
    fn run_default_mode(&mut self) -> Result<()> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        // 根据配置决定执行模式
        match (self.config.interval, self.config.count) {
            // 循环模式（带间隔和计数）
            (Some(interval), Some(count)) => {
                self.run_loop_with_count(&mut writer, interval, count)?;
            }
            // 循环模式（仅带间隔）
            (Some(interval), None) => {
                self.run_loop_infinite(&mut writer, interval)?;
            }
            // 单次模式
            _ => {
                self.run_once(&mut writer, true)?;
            }
        }

        Ok(())
    }

    /// 单次输出
    fn run_once<W: Write>(&mut self, writer: &mut W, show_header: bool) -> Result<()> {
        // 打印标题
        if show_header {
            let header = self.formatter.format_header();
            if !header.is_empty() {
                writeln!(writer, "{}", header)?;
            }
        }

        // 采集数据
        let stats = self.collector.collect()?;

        // 格式化输出
        let output = self.formatter.format_vmstats(&stats, self.config.active);
        writeln!(writer, "{}", output)?;

        writer.flush()?;
        Ok(())
    }

    /// 循环输出（带计数）
    fn run_loop_with_count<W: Write>(
        &mut self,
        writer: &mut W,
        interval: f64,
        count: u64,
    ) -> Result<()> {
        // 如果设置了 no_first，需要先采集一次但不输出（用于初始化）
        if self.config.no_first {
            let _ = self.collector.collect()?;
            thread::sleep(Duration::from_secs_f64(interval));
            self.collector.clear_cache();
        }

        for i in 0..count {
            // 默认只在第一次显示标题，除非设置了 one_header 为 false
            let show_header = i == 0;
            
            self.run_once(writer, show_header)?;

            // 如果不是最后一次，等待间隔
            if i + 1 < count {
                thread::sleep(Duration::from_secs_f64(interval));
                // 清除缓存以获取最新数据
                self.collector.clear_cache();
            }
        }

        Ok(())
    }

    /// 循环输出（无限）
    fn run_loop_infinite<W: Write>(&mut self, writer: &mut W, interval: f64) -> Result<()> {
        // 如果设置了 no_first，需要先采集一次但不输出（用于初始化）
        if self.config.no_first {
            let _ = self.collector.collect()?;
            thread::sleep(Duration::from_secs_f64(interval));
            self.collector.clear_cache();
        }

        let mut first = true;

        loop {
            // 默认只在第一次显示标题
            let show_header = first;
            first = false;

            self.run_once(writer, show_header)?;

            thread::sleep(Duration::from_secs_f64(interval));
            // 清除缓存以获取最新数据
            self.collector.clear_cache();
        }
    }

    /// 运行内存统计模式
    fn run_memory_stats(&self) -> Result<()> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        // 采集完整的系统统计信息
        let stats = self.collector.collect_system_stats()?;

        // 格式化输出
        let output = self.formatter.format_system_stats(&stats);
        write!(writer, "{}", output)?;

        writer.flush()?;
        Ok(())
    }

    /// 运行磁盘统计模式
    fn run_disk_stats(&self) -> Result<()> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        // 打印标题
        let header = self.formatter.format_header();
        writeln!(writer, "{}", header)?;

        // 采集磁盘统计
        let stats = self.collector.collect_disk_stats()?;

        // 格式化输出
        let output = self.formatter.format_disk_stats(&stats);
        write!(writer, "{}", output)?;

        writer.flush()?;
        Ok(())
    }

    /// 运行磁盘统计摘要模式
    fn run_disk_summary(&self) -> Result<()> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        // 采集所有磁盘统计（包括分区）
        let all_stats = self.collector.collect_all_disk_stats()?;

        // 分离主设备和分区
        let mut disks = 0;
        let mut partitions = 0;
        
        for stat in &all_stats {
            // 判断是否为分区
            let device = &stat.device;
            if device.starts_with("dm-") || device.starts_with("sr") {
                disks += 1;
            } else if device.chars().last().map_or(false, |c| c.is_ascii_digit()) {
                partitions += 1;
            } else {
                disks += 1;
            }
        }

        // 计算总计
        let mut total_reads = 0u64;
        let mut total_reads_merged = 0u64;
        let mut total_sectors_read = 0u64;
        let mut total_read_time = 0u64;
        let mut total_writes = 0u64;
        let mut total_writes_merged = 0u64;
        let mut total_sectors_written = 0u64;
        let mut total_write_time = 0u64;
        let mut total_io_in_progress = 0u64;
        let mut total_io_time = 0u64;
        let mut total_io_time_weighted = 0u64;

        for disk in &all_stats {
            total_reads += disk.reads;
            total_reads_merged += disk.reads_merged;
            total_sectors_read += disk.sectors_read;
            total_read_time += disk.read_time;
            total_writes += disk.writes;
            total_writes_merged += disk.writes_merged;
            total_sectors_written += disk.sectors_written;
            total_write_time += disk.write_time;
            total_io_in_progress += disk.io_in_progress;
            total_io_time += disk.io_time;
            total_io_time_weighted += disk.io_time_weighted;
        }

        // 输出格式与原生 vmstat -D 一致
        writeln!(writer, "{:>13} disks", disks)?;
        writeln!(writer, "{:>13} partitions", partitions)?;
        writeln!(writer, "{:>13} total reads", total_reads)?;
        writeln!(writer, "{:>13} merged reads", total_reads_merged)?;
        writeln!(writer, "{:>13} read sectors", total_sectors_read)?;
        writeln!(writer, "{:>13} milli reading", total_read_time)?;
        writeln!(writer, "{:>13} writes", total_writes)?;
        writeln!(writer, "{:>13} merged writes", total_writes_merged)?;
        writeln!(writer, "{:>13} written sectors", total_sectors_written)?;
        writeln!(writer, "{:>13} milli writing", total_write_time)?;
        writeln!(writer, "{:>13} inprogress IO", total_io_in_progress)?;
        writeln!(writer, "{:>13} milli spent IO", total_io_time / 1000)?;
        writeln!(writer, "{:>13} milli weighted IO", total_io_time_weighted / 1000)?;

        writer.flush()?;
        Ok(())
    }

    /// 运行分区统计模式
    fn run_partition_stats(&self) -> Result<()> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        // 打印标题
        let header = self.formatter.format_header();
        writeln!(writer, "{}", header)?;

        // 采集磁盘统计
        let stats = self.collector.collect_disk_stats()?;

        // 过滤指定分区
        let partition_name = self.config.partition.as_ref().unwrap();
        let partition_stats: Vec<_> = stats
            .iter()
            .filter(|d| d.device.contains(partition_name))
            .collect();

        if partition_stats.is_empty() {
            eprintln!("vmstat: 未找到分区 {}", partition_name);
            return Ok(());
        }

        // 输出分区统计
        for disk in partition_stats {
            writeln!(
                writer,
                "{:<15} {:>10} {:>13} {:>10} {:>18}",
                disk.device,
                disk.reads,
                disk.sectors_read,
                disk.writes,
                disk.sectors_written,
            )?;
        }

        writer.flush()?;
        Ok(())
    }

    /// 运行 Slab 信息模式
    fn run_slab_info(&self) -> Result<()> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        // 打印标题
        let header = self.formatter.format_header();
        writeln!(writer, "{}", header)?;

        // 采集 slab 信息
        let slabs = self.collector.collect_slab_info()?;

        // 格式化输出
        let output = self.formatter.format_slab_info(&slabs);
        write!(writer, "{}", output)?;

        writer.flush()?;
        Ok(())
    }

    /// 运行 forks 模式
    fn run_forks(&self) -> Result<()> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        // 读取 fork 统计
        let forks = self.collector.read_forks()?;

        // 格式化输出
        let output = self.formatter.format_forks(forks);
        writeln!(writer, "{}", output)?;

        writer.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;
    use clap::Parser;

    fn create_test_config() -> Config {
        let cli = Cli::parse_from(&["vmstat"]);
        Config::from_cli(&cli).unwrap()
    }

    #[test]
    fn test_runner_new() {
        let config = create_test_config();
        let _runner = Runner::new(config);
    }

    #[test]
    fn test_run_once() {
        let config = create_test_config();
        let mut runner = Runner::new(config);

        let mut output = Vec::new();
        let result = runner.run_once(&mut output, true);
        assert!(result.is_ok());

        let output_str = String::from_utf8(output).unwrap();
        // 应该包含标题和数据
        assert!(!output_str.is_empty());
    }

    #[test]
    fn test_run_memory_stats() {
        let cli = Cli::parse_from(&["vmstat", "-s"]);
        let config = Config::from_cli(&cli).unwrap();
        let runner = Runner::new(config);

        let result = runner.run_memory_stats();
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_disk_stats() {
        let cli = Cli::parse_from(&["vmstat", "-d"]);
        let config = Config::from_cli(&cli).unwrap();
        let runner = Runner::new(config);

        let result = runner.run_disk_stats();
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_disk_summary() {
        let cli = Cli::parse_from(&["vmstat", "-D"]);
        let config = Config::from_cli(&cli).unwrap();
        let runner = Runner::new(config);

        let result = runner.run_disk_summary();
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_with_delay() {
        let cli = Cli::parse_from(&["vmstat", "1", "2"]);
        let config = Config::from_cli(&cli).unwrap();
        let mut runner = Runner::new(config);

        // 测试不会 panic（但不实际运行循环）
        let mut output = Vec::new();
        let result = runner.run_once(&mut output, true);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_with_active() {
        let cli = Cli::parse_from(&["vmstat", "-a"]);
        let config = Config::from_cli(&cli).unwrap();
        let mut runner = Runner::new(config);

        let mut output = Vec::new();
        let result = runner.run_once(&mut output, true);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_with_wide() {
        let cli = Cli::parse_from(&["vmstat", "-w"]);
        let config = Config::from_cli(&cli).unwrap();
        let mut runner = Runner::new(config);

        let mut output = Vec::new();
        let result = runner.run_once(&mut output, true);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_with_timestamp() {
        let cli = Cli::parse_from(&["vmstat", "-t"]);
        let config = Config::from_cli(&cli).unwrap();
        let mut runner = Runner::new(config);

        let mut output = Vec::new();
        let result = runner.run_once(&mut output, true);
        assert!(result.is_ok());

        let output_str = String::from_utf8(output).unwrap();
        // 应该包含时间戳
        assert!(output_str.contains("-") || output_str.contains(":"));
    }
}