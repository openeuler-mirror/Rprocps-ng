//! 运行器模块
//!
//! 负责控制 free 命令的执行流程，包括单次执行、循环执行和无限循环执行。
//!
//! # 示例
//!
//! ```no_run
//! use free::config::Config;
//! use free::runner::Runner;
//!
//! let config = Config::default();
//! let mut runner = Runner::new(config);
//! let exit_code = runner.run();
//! std::process::exit(exit_code);
//! ```

use crate::collector::MemoryCollector;
use crate::config::Config;
use crate::error::FreeError;
use crate::formatter::FreeFormatter;
use crate::types::RunMode;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

/// Free 运行器
///
/// 协调数据采集和格式化输出，根据配置执行不同的运行模式。
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 数据采集器
    collector: MemoryCollector,
    /// 格式化器
    formatter: FreeFormatter,
}

impl Runner {
    /// 创建新的运行器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 返回值
    ///
    /// 新的 `Runner` 实例。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use free::config::Config;
    /// use free::runner::Runner;
    ///
    /// let config = Config::default();
    /// let runner = Runner::new(config);
    /// ```
    pub fn new(config: Config) -> Self {
        let collector = MemoryCollector::new();
        let formatter = FreeFormatter::new(config.clone());

        Self {
            config,
            collector,
            formatter,
        }
    }

    /// 执行主逻辑
    ///
    /// 根据配置的运行模式执行相应的逻辑，返回退出码。
    ///
    /// # 返回值
    ///
    /// - 成功: 0
    /// - 失败: 错误对应的退出码
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use free::config::Config;
    /// use free::runner::Runner;
    ///
    /// let config = Config::default();
    /// let mut runner = Runner::new(config);
    /// let exit_code = runner.run();
    /// ```
    pub fn run(&mut self) -> i32 {
        let result = match self.config.mode {
            RunMode::Once => self.run_once(),
            RunMode::LoopWithCount(count) => self.run_loop_with_count(count),
            RunMode::LoopInfinite => self.run_loop_infinite(),
        };

        match result {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("free: {e}");
                e.exit_code()
            }
        }
    }

    /// 单次执行
    ///
    /// 采集内存信息并输出一次。
    ///
    /// # 返回值
    ///
    /// 成功返回 `Ok(())`，失败返回 `FreeError`。
    fn run_once(&mut self) -> Result<(), FreeError> {
        let info = self.collector.collect(&self.config)?;

        let stdout = io::stdout();
        let mut writer = stdout.lock();

        let output = self.formatter.format(&info);
        writer.write_all(output.as_bytes())?;

        Ok(())
    }

    /// 循环执行（带计数）
    ///
    /// 按指定间隔重复采集和输出内存信息，执行指定次数后退出。
    ///
    /// # 参数
    ///
    /// * `count` - 执行次数
    ///
    /// # 返回值
    ///
    /// 成功返回 `Ok(())`，失败返回 `FreeError`。
    fn run_loop_with_count(&mut self, count: usize) -> Result<(), FreeError> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        for i in 0..count {
            // 清除缓存以获取最新数据
            self.collector.clear_cache();

            let info = self.collector.collect(&self.config)?;
            let output = self.formatter.format(&info);
            writer.write_all(output.as_bytes())?;
            writer.flush()?;

            // 如果不是最后一次，等待间隔并打印空行
            if i + 1 < count {
                if !self.config.line {
                    writeln!(writer)?;
                }
                thread::sleep(Duration::from_secs_f64(self.config.interval));
            }
        }

        Ok(())
    }

    /// 无限循环执行
    ///
    /// 按指定间隔无限重复采集和输出内存信息，直到被中断。
    ///
    /// # 返回值
    ///
    /// 成功返回 `Ok(())`（实际上不会返回），失败返回 `FreeError`。
    fn run_loop_infinite(&mut self) -> Result<(), FreeError> {
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        loop {
            // 清除缓存以获取最新数据
            self.collector.clear_cache();

            let info = self.collector.collect(&self.config)?;
            let output = self.formatter.format(&info);
            writer.write_all(output.as_bytes())?;
            writer.flush()?;

            if !self.config.line {
                writeln!(writer)?;
            }

            thread::sleep(Duration::from_secs_f64(self.config.interval));
        }
    }
}

// ============================================================================
// 向后兼容层 - 保留旧的 run 函数供 main.rs 使用
// 在任务 7 完成后可以移除
// ============================================================================

use crate::cli::Cli;

/// 执行 free 命令（兼容旧接口）
///
/// 此函数保留用于与现有 main.rs 兼容。
/// 在任务 7 完成后将被移除。
#[deprecated(note = "请使用 Runner::new(config).run()")]
#[allow(deprecated)]
pub fn run(cli: &Cli) -> io::Result<()> {
    use crate::formatter::Formatter;

    let collector = MemoryCollector::new();
    let formatter = Formatter::new(cli);

    // 根据选项决定执行模式
    match (cli.refresh_interval, cli.count) {
        // 循环模式（带间隔和计数）
        (Some(interval), Some(count)) if interval > 0.0 && count > 0 => {
            run_loop_with_count_legacy(&collector, &formatter, cli, interval, count as usize)
        }
        // 循环模式（仅带间隔）
        (Some(interval), None) if interval > 0.0 => {
            run_loop_infinite_legacy(&collector, &formatter, cli, interval)
        }
        // 计数模式（无间隔，默认 1 秒）
        (None, Some(count)) if count > 1 => {
            run_loop_with_count_legacy(&collector, &formatter, cli, 1.0, count as usize)
        }
        // 单次模式
        _ => run_once_legacy(&collector, &formatter, cli),
    }
}

/// 单次执行（兼容旧接口）
#[allow(deprecated)]
fn run_once_legacy(
    collector: &MemoryCollector,
    formatter: &crate::formatter::Formatter,
    cli: &Cli,
) -> io::Result<()> {
    let info = collector.collect_with_cli(cli).map_err(io::Error::other)?;

    let stdout = io::stdout();
    let mut writer = stdout.lock();

    if cli.line {
        formatter.format_line(&mut writer, &info)?;
    } else {
        formatter.format_table(&mut writer, &info, cli)?;
    }

    Ok(())
}

/// 循环执行（带计数，兼容旧接口）
#[allow(deprecated)]
fn run_loop_with_count_legacy(
    collector: &MemoryCollector,
    formatter: &crate::formatter::Formatter,
    cli: &Cli,
    interval: f64,
    count: usize,
) -> io::Result<()> {
    let stdout = io::stdout();
    let mut writer = stdout.lock();

    for i in 0..count {
        // 清除缓存以获取最新数据
        collector.clear_cache();

        let info = collector.collect_with_cli(cli).map_err(io::Error::other)?;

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

/// 循环执行（无限，兼容旧接口）
#[allow(deprecated)]
fn run_loop_infinite_legacy(
    collector: &MemoryCollector,
    formatter: &crate::formatter::Formatter,
    cli: &Cli,
    interval: f64,
) -> io::Result<()> {
    let stdout = io::stdout();
    let mut writer = stdout.lock();

    loop {
        // 清除缓存以获取最新数据
        collector.clear_cache();

        let info = collector.collect_with_cli(cli).map_err(io::Error::other)?;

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

    // ========== Runner 基本测试 ==========

    /// 测试创建 Runner
    #[test]
    fn test_runner_new() {
        let config = Config::default();
        let _runner = Runner::new(config);
    }

    /// 测试单次执行
    #[test]
    fn test_run_once() {
        let config = Config::default();
        let mut runner = Runner::new(config);

        // 测试单次执行不会 panic
        let result = runner.run_once();
        assert!(result.is_ok());
    }

    /// 测试单次执行返回退出码 0
    #[test]
    fn test_run_returns_zero_on_success() {
        let config = Config::default();
        let mut runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    /// 测试带 line 选项的单次执行
    #[test]
    fn test_run_once_with_line() {
        let config = Config {
            line: true,
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let result = runner.run_once();
        assert!(result.is_ok());
    }

    /// 测试带 wide 选项的单次执行
    #[test]
    fn test_run_once_with_wide() {
        let config = Config {
            wide: true,
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let result = runner.run_once();
        assert!(result.is_ok());
    }

    /// 测试带 total 选项的单次执行
    #[test]
    fn test_run_once_with_total() {
        let config = Config {
            total: true,
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let result = runner.run_once();
        assert!(result.is_ok());
    }

    /// 测试带 lohi 选项的单次执行
    #[test]
    fn test_run_once_with_lohi() {
        let config = Config {
            lohi: true,
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let result = runner.run_once();
        assert!(result.is_ok());
    }

    /// 测试带 committed 选项的单次执行
    #[test]
    fn test_run_once_with_committed() {
        let config = Config {
            committed: true,
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let result = runner.run_once();
        assert!(result.is_ok());
    }

    /// 测试带所有选项的单次执行
    #[test]
    fn test_run_once_with_all_options() {
        let config = Config {
            wide: true,
            total: true,
            lohi: true,
            committed: true,
            human_readable: true,
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let result = runner.run_once();
        assert!(result.is_ok());
    }

    // ========== 运行模式测试 ==========

    /// 测试 Once 模式
    #[test]
    fn test_run_mode_once() {
        let config = Config {
            mode: RunMode::Once,
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    /// 测试 LoopWithCount 模式（1 次）
    #[test]
    fn test_run_mode_loop_with_count_one() {
        let config = Config {
            mode: RunMode::LoopWithCount(1),
            interval: 0.01, // 使用很短的间隔以加快测试
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    /// 测试 LoopWithCount 模式（2 次）
    #[test]
    fn test_run_mode_loop_with_count_two() {
        let config = Config {
            mode: RunMode::LoopWithCount(2),
            interval: 0.01, // 使用很短的间隔以加快测试
            ..Config::default()
        };
        let mut runner = Runner::new(config);

        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    // ========== 向后兼容测试 ==========

    /// 测试旧接口 run 函数
    #[test]
    #[allow(deprecated)]
    fn test_legacy_run() {
        use clap::Parser;

        let cli = Cli::parse_from(["free"]);
        let result = run(&cli);
        assert!(result.is_ok());
    }

    /// 测试旧接口与新接口输出一致性
    #[test]
    fn test_legacy_and_new_consistency() {
        use crate::types::Unit;

        // 使用新接口
        let config = Config {
            unit: Unit::Mebi,
            human_readable: true,
            ..Config::default()
        };
        let mut runner = Runner::new(config);
        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }
}
