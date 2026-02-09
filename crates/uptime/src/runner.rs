//! 主运行逻辑模块
//!
//! 协调 Collector 和 Formatter 执行主逻辑。

use crate::collector::Collector;
use crate::config::Config;
use crate::error::Result;
use crate::formatter::Formatter;

/// 运行 uptime 命令
///
/// 协调数据采集和格式化输出。
///
/// # 参数
///
/// * `config` - 运行时配置
///
/// # 返回
///
/// 成功时返回 `Ok(())`，失败时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use uptime::{cli, config, runner};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let cli_args = cli::Cli {
///     help: false,
///     version: false,
///     container: false,
///     pretty: false,
///     raw: false,
///     since: false,
/// };
/// let config = config::Config::from_cli(&cli_args);
/// runner::run(&config)?;
/// # Ok(())
/// # }
/// ```
pub fn run(config: &Config) -> Result<()> {
    // 创建采集器
    let collector = Collector::new(config.container_mode);

    // 采集数据
    let info = collector.collect()?;

    // 创建格式化器
    let formatter = Formatter::new(config.display_mode);

    // 格式化输出
    let output = formatter.format(&info);

    // 打印结果
    println!("{}", output);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DisplayMode;

    #[test]
    fn test_run_standard_mode() {
        let config = Config {
            display_mode: DisplayMode::Standard,
            container_mode: false,
        };
        let result = run(&config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_pretty_mode() {
        let config = Config {
            display_mode: DisplayMode::Pretty,
            container_mode: false,
        };
        let result = run(&config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_since_mode() {
        let config = Config {
            display_mode: DisplayMode::Since,
            container_mode: false,
        };
        let result = run(&config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_raw_mode() {
        let config = Config {
            display_mode: DisplayMode::Raw,
            container_mode: false,
        };
        let result = run(&config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_container_mode() {
        let config = Config {
            display_mode: DisplayMode::Standard,
            container_mode: true,
        };
        let result = run(&config);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_all_modes() {
        let modes = vec![
            DisplayMode::Standard,
            DisplayMode::Pretty,
            DisplayMode::Since,
            DisplayMode::Raw,
        ];

        for mode in modes {
            let config = Config {
                display_mode: mode,
                container_mode: false,
            };
            let result = run(&config);
            assert!(result.is_ok());
        }
    }
}
