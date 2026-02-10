//! 运行器模块
//!
//! 负责协调数据采集和输出格式化

use crate::collector::VmStatCollector;
use crate::config::Config;
use crate::error::VmstatError;
use crate::formatter::VmstatFormatter;
use crate::types::OutputMode;
use crate::Result;
use std::thread;
use std::time::Duration;

/// Vmstat 运行器
///
/// 协调数据采集、格式化和输出
pub struct Runner {
    /// 配置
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

    /// 运行 vmstat
    ///
    /// 根据配置的模式执行相应的操作，返回退出码
    pub fn run(&mut self) -> i32 {
        let result = match self.config.mode {
            OutputMode::Default => self.run_default(),
            OutputMode::Forks => self.run_forks(),
            OutputMode::MemoryStats => self.run_system_stats(),
            OutputMode::DiskStats => self.run_disk_stats(),
            OutputMode::DiskSummary => self.run_disk_summary(),
            OutputMode::PartitionStats => self.run_partition_stats(),
            OutputMode::SlabInfo => self.run_slab_info(),
        };

        match result {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("vmstat: {}", e);
                e.exit_code()
            }
        }
    }

    /// 运行默认模式
    fn run_default(&mut self) -> Result<()> {
        if self.config.interval.is_some() {
            // 持续输出模式
            self.continuous_output(|runner| {
                let stats = runner.collector.collect()?;
                let output = runner
                    .formatter
                    .format_vmstats(&stats, runner.config.active);
                println!("{}", output);
                Ok(())
            })
        } else {
            // 单次输出 - 也需要显示标题
            let header = self.formatter.format_header();
            println!("{}", header);
            let stats = self.collector.collect()?;
            let output = self.formatter.format_vmstats(&stats, self.config.active);
            println!("{}", output);
            Ok(())
        }
    }

    /// 运行 fork 统计模式
    fn run_forks(&mut self) -> Result<()> {
        let forks = self.collector.read_forks()?;
        let output = self.formatter.format_forks(forks);
        println!("{}", output);
        Ok(())
    }

    /// 运行系统统计模式
    fn run_system_stats(&mut self) -> Result<()> {
        let stats = self.collector.collect_system_stats()?;
        let output = self.formatter.format_system_stats(&stats);
        print!("{}", output);
        Ok(())
    }

    /// 运行磁盘统计模式
    fn run_disk_stats(&mut self) -> Result<()> {
        if self.config.interval.is_some() {
            // 持续输出模式
            self.continuous_output(|runner| {
                let stats = runner.collector.collect_disk_stats()?;
                let output = runner.formatter.format_disk_stats(&stats);
                print!("{}", output);
                Ok(())
            })
        } else {
            // 单次输出
            let stats = self.collector.collect_disk_stats()?;
            let header = self.formatter.format_header();
            println!("{}", header);
            let output = self.formatter.format_disk_stats(&stats);
            print!("{}", output);
            Ok(())
        }
    }

    /// 运行磁盘摘要模式
    fn run_disk_summary(&mut self) -> Result<()> {
        let stats = self.collector.collect_disk_stats()?;
        let output = self.formatter.format_disk_summary(&stats);
        print!("{}", output);
        Ok(())
    }

    /// 运行分区统计模式
    fn run_partition_stats(&mut self) -> Result<()> {
        let device = self
            .config
            .partition
            .as_ref()
            .ok_or_else(|| VmstatError::InvalidArgument("未指定分区".to_string()))?
            .clone();

        if self.config.interval.is_some() {
            // 持续输出模式
            self.continuous_output(|runner| {
                let stats = runner.collector.collect_partition_stats(&device)?;
                let output = runner.formatter.format_partition_stats(&stats);
                print!("{}", output);
                Ok(())
            })
        } else {
            // 单次输出
            let stats = self.collector.collect_partition_stats(&device)?;
            let header = self.formatter.format_header();
            println!("{}", header);
            let output = self.formatter.format_partition_stats(&stats);
            print!("{}", output);
            Ok(())
        }
    }

    /// 运行 slab 信息模式
    fn run_slab_info(&mut self) -> Result<()> {
        if self.config.interval.is_some() {
            // 持续输出模式
            self.continuous_output(|runner| {
                let slabs = runner.collector.collect_slab_info()?;
                let header = runner.formatter.format_header();
                println!("{}", header);
                let output = runner.formatter.format_slab_info(&slabs);
                print!("{}", output);
                Ok(())
            })
        } else {
            // 单次输出
            let slabs = self.collector.collect_slab_info()?;
            let header = self.formatter.format_header();
            println!("{}", header);
            let output = self.formatter.format_slab_info(&slabs);
            print!("{}", output);
            Ok(())
        }
    }

    /// 持续输出辅助方法
    ///
    /// 处理 delay 和 count 参数，循环调用输出函数
    fn continuous_output<F>(&mut self, mut output_fn: F) -> Result<()>
    where
        F: FnMut(&mut Self) -> Result<()>,
    {
        let interval = self
            .config
            .interval
            .ok_or_else(|| VmstatError::InvalidArgument("未指定延迟".to_string()))?;

        let count = self.config.count;

        // 输出标题（如果不是 one_header 模式或第一次输出）
        let mut iteration = 0u64;
        let mut header_printed = false;

        loop {
            // 打印标题
            if !header_printed || !self.config.one_header {
                let header = self.formatter.format_header();
                if !header.is_empty() {
                    println!("{}", header);
                }
                header_printed = true;
            }

            // 跳过第一行输出（如果设置了 no_first）
            if iteration == 0 && self.config.no_first {
                // 仍然需要采集数据以初始化 collector
                let _ = self.collector.collect()?;
            } else {
                // 调用输出函数
                output_fn(self)?;
            }

            iteration += 1;

            // 检查是否达到指定次数
            if let Some(max_count) = count {
                if iteration >= max_count {
                    break;
                }
            }

            // 等待指定的时间间隔
            thread::sleep(Duration::from_secs_f64(interval));
        }

        Ok(())
    }
}
