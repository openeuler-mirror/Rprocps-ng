/// 应用主逻辑模块
/// 负责协调各个模块完成 uptime 命令的功能

use crate::{cli::Cli, data::SystemData, output, time};

/// 输出模式
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 默认模式：显示完整信息
    Default,
    /// 原始数据模式（--raw）
    Raw,
    /// 启动时间模式（--since）
    Since,
    /// 友好格式模式（--pretty）
    Pretty,
}

impl Mode {
    /// 根据命令行参数确定输出模式
    /// 优先级: raw > since > pretty > default
    pub fn from_cli(cli: &Cli) -> Self {
        if cli.raw {
            Mode::Raw
        } else if cli.since {
            Mode::Since
        } else if cli.pretty {
            Mode::Pretty
        } else {
            Mode::Default
        }
    }
}

/// 判断是否应该使用容器运行时间
fn should_use_container(cli: &Cli) -> bool {
    cli.container || libproc::container_env_enabled()
}

/// 运行 uptime 应用
pub fn run(cli: &Cli) {
    let mode = Mode::from_cli(cli);
    let use_container = should_use_container(cli);
    
    match mode {
        Mode::Since => run_since_mode(use_container),
        Mode::Raw => run_raw_mode(),
        Mode::Pretty => run_pretty_mode(use_container),
        Mode::Default => run_default_mode(use_container),
    }
}

/// 执行 --since 模式
fn run_since_mode(use_container: bool) {
    if use_container {
        let container_uptime = SystemData::get_container_uptime().unwrap_or(0.0);
        let epoch = time::now_epoch();
        let since_epoch = (epoch as f64 - container_uptime).max(0.0) as u64;
        println!("{}", output::format_since(since_epoch));
    } else {
        let boot_time = SystemData::get_boot_time();
        println!("{}", output::format_since(boot_time));
    }
}

/// 执行 --raw 模式
fn run_raw_mode() {
    let sys_data = SystemData::fetch();
    let epoch = time::now_epoch();
    let (av1, av5, av15) = sys_data.load_avg;
    
    println!(
        "{}",
        output::format_raw(
            epoch,
            sys_data.uptime_secs,
            sys_data.users,
            av1,
            av5,
            av15
        )
    );
}

/// 执行 --pretty 模式
fn run_pretty_mode(use_container: bool) {
    let sys_uptime = SystemData::get_system_uptime();
    let uptime = SystemData::get_uptime(use_container, sys_uptime);
    println!("{}", output::format_pretty(uptime));
}

/// 执行默认模式
fn run_default_mode(use_container: bool) {
    let sys_data = SystemData::fetch();
    let uptime = SystemData::get_uptime(use_container, sys_data.uptime_secs);
    let (av1, av5, av15) = sys_data.load_avg;
    
    println!(
        "{}",
        output::format_default(uptime, sys_data.users, av1, av5, av15)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode_from_cli_default() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        assert_eq!(Mode::from_cli(&cli), Mode::Default);
    }

    #[test]
    fn test_mode_from_cli_priority() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: true,
            since: true,
            version: false,
        };
        // raw 优先级最高
        assert_eq!(Mode::from_cli(&cli), Mode::Raw);
    }

    #[test]
    fn test_mode_from_cli_since() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: true,
            version: false,
        };
        assert_eq!(Mode::from_cli(&cli), Mode::Since);
    }

    #[test]
    fn test_mode_from_cli_pretty() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: false,
            since: false,
            version: false,
        };
        assert_eq!(Mode::from_cli(&cli), Mode::Pretty);
    }
}