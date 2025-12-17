//! 运行时配置模块
//!
//! 定义 free 命令的运行时配置，从命令行参数构建。
//!
//! # 示例
//!
//! ```no_run
//! use clap::Parser;
//! use free::cli::Cli;
//! use free::config::Config;
//!
//! let cli = Cli::parse();
//! let config = Config::from_cli(&cli).unwrap();
//! ```

use crate::cli::Cli;
use crate::error::FreeError;
use crate::types::{RunMode, Unit};

/// 运行时配置
///
/// 包含 free 命令执行所需的所有配置选项。
/// 从命令行参数 [`Cli`] 构建。
#[derive(Debug, Clone)]
pub struct Config {
    /// 运行模式
    pub mode: RunMode,
    /// 刷新间隔（秒）
    pub interval: f64,
    /// 单位
    pub unit: Unit,
    /// 是否使用人类可读格式
    pub human_readable: bool,
    /// 是否使用 SI 单位
    pub si: bool,
    /// 是否使用宽格式
    pub wide: bool,
    /// 是否显示总计行
    pub total: bool,
    /// 是否显示 Low/High 内存
    pub lohi: bool,
    /// 是否显示提交内存
    pub committed: bool,
    /// 是否使用单行输出
    pub line: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: RunMode::Once,
            interval: 1.0,
            unit: Unit::default(),
            human_readable: false,
            si: false,
            wide: false,
            total: false,
            lohi: false,
            committed: false,
            line: false,
        }
    }
}

impl Config {
    /// 从命令行参数构建配置
    ///
    /// # 参数
    ///
    /// * `cli` - 解析后的命令行参数
    ///
    /// # 返回值
    ///
    /// 成功返回 `Config`，失败返回 `FreeError`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use clap::Parser;
    /// use free::cli::Cli;
    /// use free::config::Config;
    ///
    /// let cli = Cli::parse_from(["free", "-m", "-h"]);
    /// let config = Config::from_cli(&cli).unwrap();
    /// assert!(config.human_readable);
    /// ```
    pub fn from_cli(cli: &Cli) -> Result<Self, FreeError> {
        // 确定运行模式
        let mode = Self::determine_run_mode(cli);

        // 确定刷新间隔
        let interval = cli.refresh_interval.unwrap_or(1.0).max(0.0);

        // 确定单位
        let unit = Self::determine_unit(cli);

        Ok(Self {
            mode,
            interval,
            unit,
            human_readable: cli.human_readable,
            si: cli.si,
            wide: cli.wide,
            total: cli.total,
            lohi: cli.lohi,
            committed: cli.committed,
            line: cli.line,
        })
    }

    /// 确定运行模式
    ///
    /// 根据 -s/--seconds 和 -c/--count 选项确定运行模式。
    fn determine_run_mode(cli: &Cli) -> RunMode {
        let interval = cli.refresh_interval.unwrap_or(0.0);
        let count = cli.count.unwrap_or(0);

        match (interval > 0.0, count > 0) {
            // 有间隔和计数
            (true, true) => RunMode::LoopWithCount(count as usize),
            // 仅有间隔，无限循环
            (true, false) => RunMode::LoopInfinite,
            // 仅有计数（大于 1），使用默认间隔 1 秒
            (false, true) if count > 1 => RunMode::LoopWithCount(count as usize),
            // 其他情况，单次执行
            _ => RunMode::Once,
        }
    }

    /// 确定单位
    ///
    /// 根据命令行选项确定使用的单位。
    /// 单位选项通过 ArgGroup 互斥，因此最多只有一个为 true。
    fn determine_unit(cli: &Cli) -> Unit {
        if cli.bytes {
            Unit::Bytes
        } else if cli.kibi {
            Unit::Kibi
        } else if cli.mebi {
            Unit::Mebi
        } else if cli.gibi {
            Unit::Gibi
        } else if cli.tebi {
            Unit::Tebi
        } else if cli.pebi {
            Unit::Pebi
        } else if cli.kilo {
            Unit::Kilo
        } else if cli.mega {
            Unit::Mega
        } else if cli.giga {
            Unit::Giga
        } else if cli.tera {
            Unit::Tera
        } else if cli.peta {
            Unit::Peta
        } else {
            // 默认使用 KiB
            Unit::Kibi
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    // ========== Config::default 测试 ==========

    /// 测试 Config 默认值
    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.mode, RunMode::Once);
        assert_eq!(config.interval, 1.0);
        assert_eq!(config.unit, Unit::Kibi);
        assert!(!config.human_readable);
        assert!(!config.si);
        assert!(!config.wide);
        assert!(!config.total);
        assert!(!config.lohi);
        assert!(!config.committed);
        assert!(!config.line);
    }

    // ========== Config::from_cli 测试 ==========

    /// 测试从默认 CLI 构建配置
    #[test]
    fn test_config_from_default_cli() {
        let cli = Cli::try_parse_from(["free"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.mode, RunMode::Once);
        assert_eq!(config.unit, Unit::Kibi);
        assert!(!config.human_readable);
        assert!(!config.si);
        assert!(!config.wide);
        assert!(!config.total);
        assert!(!config.lohi);
        assert!(!config.committed);
        assert!(!config.line);
    }

    /// 测试二进制单位选项
    #[test]
    fn test_config_binary_units() {
        // bytes
        let cli = Cli::try_parse_from(["free", "-b"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Bytes);

        // kibi
        let cli = Cli::try_parse_from(["free", "-k"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Kibi);

        // mebi
        let cli = Cli::try_parse_from(["free", "-m"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Mebi);

        // gibi
        let cli = Cli::try_parse_from(["free", "-g"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Gibi);

        // tebi
        let cli = Cli::try_parse_from(["free", "--tebi"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Tebi);

        // pebi
        let cli = Cli::try_parse_from(["free", "--pebi"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Pebi);
    }

    /// 测试十进制单位选项
    #[test]
    fn test_config_decimal_units() {
        // kilo
        let cli = Cli::try_parse_from(["free", "--kilo"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Kilo);

        // mega
        let cli = Cli::try_parse_from(["free", "--mega"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Mega);

        // giga
        let cli = Cli::try_parse_from(["free", "--giga"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Giga);

        // tera
        let cli = Cli::try_parse_from(["free", "--tera"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Tera);

        // peta
        let cli = Cli::try_parse_from(["free", "--peta"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.unit, Unit::Peta);
    }

    /// 测试其他选项
    #[test]
    fn test_config_other_options() {
        // human_readable
        let cli = Cli::try_parse_from(["free", "-h"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.human_readable);

        // si
        let cli = Cli::try_parse_from(["free", "--si"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.si);

        // wide
        let cli = Cli::try_parse_from(["free", "-w"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.wide);

        // total
        let cli = Cli::try_parse_from(["free", "-t"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.total);

        // lohi
        let cli = Cli::try_parse_from(["free", "-l"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.lohi);

        // committed
        let cli = Cli::try_parse_from(["free", "-v"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.committed);

        // line
        let cli = Cli::try_parse_from(["free", "-L"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.line);
    }

    // ========== 运行模式测试 ==========

    /// 测试单次执行模式
    #[test]
    fn test_run_mode_once() {
        let cli = Cli::try_parse_from(["free"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Once);
    }

    /// 测试带间隔的无限循环模式
    #[test]
    fn test_run_mode_loop_infinite() {
        let cli = Cli::try_parse_from(["free", "-s", "2"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::LoopInfinite);
        assert_eq!(config.interval, 2.0);
    }

    /// 测试带间隔和计数的循环模式
    #[test]
    fn test_run_mode_loop_with_count() {
        let cli = Cli::try_parse_from(["free", "-s", "2", "-c", "5"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::LoopWithCount(5));
        assert_eq!(config.interval, 2.0);
    }

    /// 测试仅有计数的循环模式
    #[test]
    fn test_run_mode_count_only() {
        let cli = Cli::try_parse_from(["free", "-c", "3"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::LoopWithCount(3));
        assert_eq!(config.interval, 1.0); // 默认间隔
    }

    /// 测试计数为 1 时为单次执行
    #[test]
    fn test_run_mode_count_one() {
        let cli = Cli::try_parse_from(["free", "-c", "1"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Once);
    }

    /// 测试负数间隔被忽略
    #[test]
    fn test_negative_interval_ignored() {
        let cli = Cli::try_parse_from(["free", "-s", "-1"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Once);
        assert_eq!(config.interval, 0.0); // 负数被转换为 0
    }

    /// 测试零间隔被忽略
    #[test]
    fn test_zero_interval_ignored() {
        let cli = Cli::try_parse_from(["free", "-s", "0"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Once);
    }

    /// 测试负数计数被忽略
    #[test]
    fn test_negative_count_ignored() {
        let cli = Cli::try_parse_from(["free", "-c", "-5"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Once);
    }

    /// 测试零计数被忽略
    #[test]
    fn test_zero_count_ignored() {
        let cli = Cli::try_parse_from(["free", "-c", "0"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Once);
    }

    // ========== 组合选项测试 ==========

    /// 测试组合选项
    #[test]
    fn test_combined_options() {
        let cli = Cli::try_parse_from(["free", "-m", "-h", "-w", "-t", "-l", "-v"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert_eq!(config.unit, Unit::Mebi);
        assert!(config.human_readable);
        assert!(config.wide);
        assert!(config.total);
        assert!(config.lohi);
        assert!(config.committed);
    }

    /// 测试 SI 模式与人类可读格式组合
    #[test]
    fn test_si_with_human() {
        let cli = Cli::try_parse_from(["free", "-h", "--si"]).unwrap();
        let config = Config::from_cli(&cli).unwrap();

        assert!(config.human_readable);
        assert!(config.si);
    }
}
