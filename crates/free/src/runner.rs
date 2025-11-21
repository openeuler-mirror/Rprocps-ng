//! 执行器模块
//!
//! 负责控制 free 命令的执行流程。

use crate::cli::Cli;
use crate::collector::MemoryCollector;
use crate::formatter::Formatter;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

/// 执行 free 命令
///
/// 根据命令行选项决定执行模式：
/// - 单次执行
/// - 循环执行（带间隔）
/// - 计数执行
pub fn run(cli: &Cli) -> io::Result<()> {
    let collector = MemoryCollector::new();
    let formatter = Formatter::new(cli);
    
    // 根据选项决定执行模式
    match (cli.refresh_interval, cli.count) {
        // 循环模式（带间隔和计数）
        (Some(interval), Some(count)) if interval > 0.0 && count > 0 => {
            run_loop_with_count(&collector, &formatter, cli, interval, count as usize)
        }
        // 循环模式（仅带间隔）
        (Some(interval), None) if interval > 0.0 => {
            run_loop_infinite(&collector, &formatter, cli, interval)
        }
        // 计数模式（无间隔，默认 1 秒）
        (None, Some(count)) if count > 1 => {
            run_loop_with_count(&collector, &formatter, cli, 1.0, count as usize)
        }
        // 单次模式
        _ => run_once(&collector, &formatter, cli),
    }
}

/// 单次执行
fn run_once(
    collector: &MemoryCollector,
    formatter: &Formatter,
    cli: &Cli,
) -> io::Result<()> {
    let info = collector.collect(cli)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    
    if cli.line {
        formatter.format_line(&mut writer, &info)?;
    } else {
        formatter.format_table(&mut writer, &info, cli)?;
    }
    
    Ok(())
}

/// 循环执行（带计数）
fn run_loop_with_count(
    collector: &MemoryCollector,
    formatter: &Formatter,
    cli: &Cli,
    interval: f64,
    count: usize,
) -> io::Result<()> {
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    
    for i in 0..count {
        // 清除缓存以获取最新数据
        collector.clear_cache();
        
        let info = collector.collect(cli)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        
        if cli.line {
            formatter.format_line(&mut writer, &info)?;
        } else {
            formatter.format_table(&mut writer, &info, cli)?;
        }
        
        writer.flush()?;
        
        // 如果不是最后一次，等待间隔并打印空行
        if i + 1 < count {
            if !cli.line {
                writeln!(writer)?;
            }
            thread::sleep(Duration::from_secs_f64(interval));
        }
    }
    
    Ok(())
}

/// 循环执行（无限）
fn run_loop_infinite(
    collector: &MemoryCollector,
    formatter: &Formatter,
    cli: &Cli,
    interval: f64,
) -> io::Result<()> {
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    
    loop {
        // 清除缓存以获取最新数据
        collector.clear_cache();
        
        let info = collector.collect(cli)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        
        if cli.line {
            formatter.format_line(&mut writer, &info)?;
        } else {
            formatter.format_table(&mut writer, &info, cli)?;
        }
        
        writer.flush()?;
        
        if !cli.line {
            writeln!(writer)?;
        }
        
        thread::sleep(Duration::from_secs_f64(interval));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn create_test_cli() -> Cli {
        Cli::parse_from(&["free"])
    }

    #[test]
    fn test_run_once() {
        let cli = create_test_cli();
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);
        
        // 测试单次执行不会 panic
        let result = run_once(&collector, &formatter, &cli);
        assert!(result.is_ok());
    }

    #[test]
    fn test_collector_and_formatter_integration() {
        let cli = create_test_cli();
        let collector = MemoryCollector::new();
        let formatter = Formatter::new(&cli);
        
        // 收集数据
        let info = collector.collect(&cli).unwrap();
        
        // 格式化输出
        let mut output = Vec::new();
        formatter.format_table(&mut output, &info, &cli).unwrap();
        
        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("Mem:"));
        assert!(output_str.contains("Swap:"));
    }
}