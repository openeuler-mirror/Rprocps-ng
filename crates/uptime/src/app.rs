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
    cli.container || SystemData::container_env_enabled()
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

    // ========== Mode 枚举测试 ==========

    #[test]
    fn test_mode_equality() {
        assert_eq!(Mode::Default, Mode::Default);
        assert_eq!(Mode::Raw, Mode::Raw);
        assert_eq!(Mode::Since, Mode::Since);
        assert_eq!(Mode::Pretty, Mode::Pretty);
    }

    #[test]
    fn test_mode_inequality() {
        assert_ne!(Mode::Default, Mode::Raw);
        assert_ne!(Mode::Raw, Mode::Since);
        assert_ne!(Mode::Since, Mode::Pretty);
        assert_ne!(Mode::Pretty, Mode::Default);
    }

    #[test]
    fn test_mode_clone() {
        let mode = Mode::Default;
        let cloned = mode.clone();
        assert_eq!(mode, cloned);
    }

    #[test]
    fn test_mode_copy() {
        let mode = Mode::Raw;
        let copied = mode;
        assert_eq!(mode, copied);
    }

    #[test]
    fn test_mode_debug() {
        let mode = Mode::Default;
        let debug_str = format!("{:?}", mode);
        assert!(debug_str.contains("Default"));
    }

    // ========== Mode::from_cli 测试 ==========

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
    fn test_mode_from_cli_raw() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: true,
            since: false,
            version: false,
        };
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

    #[test]
    fn test_mode_from_cli_priority_raw_over_since() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: true,
            since: true,
            version: false,
        };
        // raw 优先级最高
        assert_eq!(Mode::from_cli(&cli), Mode::Raw);
    }

    #[test]
    fn test_mode_from_cli_priority_raw_over_pretty() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: true,
            since: false,
            version: false,
        };
        assert_eq!(Mode::from_cli(&cli), Mode::Raw);
    }

    #[test]
    fn test_mode_from_cli_priority_since_over_pretty() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: false,
            since: true,
            version: false,
        };
        // since 优先级高于 pretty
        assert_eq!(Mode::from_cli(&cli), Mode::Since);
    }

    #[test]
    fn test_mode_from_cli_priority_all_flags() {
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
    fn test_mode_from_cli_with_container_flag() {
        let cli = Cli {
            help: false,
            container: true,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        // container 标志不影响模式选择
        assert_eq!(Mode::from_cli(&cli), Mode::Default);
    }

    #[test]
    fn test_mode_from_cli_with_help_flag() {
        let cli = Cli {
            help: true,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        // help 标志不影响模式选择
        assert_eq!(Mode::from_cli(&cli), Mode::Default);
    }

    #[test]
    fn test_mode_from_cli_with_version_flag() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: true,
        };
        // version 标志不影响模式选择
        assert_eq!(Mode::from_cli(&cli), Mode::Default);
    }

    // ========== should_use_container 测试 ==========

    #[test]
    fn test_should_use_container_false() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        // 如果没有设置环境变量，应该返回 false
        let result = should_use_container(&cli);
        assert!(!result || SystemData::container_env_enabled());
    }

    #[test]
    fn test_should_use_container_true() {
        let cli = Cli {
            help: false,
            container: true,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        // 显式设置 container 标志应该返回 true
        assert!(should_use_container(&cli));
    }

    #[test]
    fn test_should_use_container_with_other_flags() {
        let cli = Cli {
            help: false,
            container: true,
            pretty: true,
            raw: true,
            since: true,
            version: false,
        };
        // container 标志应该独立于其他标志
        assert!(should_use_container(&cli));
    }

    // ========== run 函数集成测试 ==========

    #[test]
    fn test_run_default_mode() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        // 应该能够正常运行而不 panic
        // 注意：这会产生输出，但在测试中是可以接受的
        run(&cli);
    }

    #[test]
    fn test_run_pretty_mode() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: false,
            since: false,
            version: false,
        };
        run(&cli);
    }

    #[test]
    fn test_run_raw_mode() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: true,
            since: false,
            version: false,
        };
        run(&cli);
    }

    #[test]
    fn test_run_since_mode() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: true,
            version: false,
        };
        run(&cli);
    }

    #[test]
    fn test_run_with_container() {
        let cli = Cli {
            help: false,
            container: true,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        run(&cli);
    }

    #[test]
    fn test_run_multiple_times() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        // 应该能够多次运行
        for _ in 0..3 {
            run(&cli);
        }
    }

    #[test]
    fn test_run_all_modes_sequentially() {
        let modes = vec![
            Cli {
                help: false,
                container: false,
                pretty: false,
                raw: false,
                since: false,
                version: false,
            },
            Cli {
                help: false,
                container: false,
                pretty: true,
                raw: false,
                since: false,
                version: false,
            },
            Cli {
                help: false,
                container: false,
                pretty: false,
                raw: true,
                since: false,
                version: false,
            },
            Cli {
                help: false,
                container: false,
                pretty: false,
                raw: false,
                since: true,
                version: false,
            },
        ];

        for cli in modes {
            run(&cli);
        }
    }
}