use crate::cli::Cli;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputMode {
    Default,
    Raw,
    Since,
    Pretty,
}

/// 根据命令行参数决定输出模式
/// 优先级: raw > since > pretty > default
fn determine_output_mode(cli: &Cli) -> OutputMode {
    if cli.raw {
        OutputMode::Raw
    } else if cli.since {
        OutputMode::Since
    } else if cli.pretty {
        OutputMode::Pretty
    } else {
        OutputMode::Default
    }
}

/// 判断是否应该使用容器运行时间
fn should_use_container(cli: &Cli) -> bool {
    cli.container || libproc::container_env_enabled()
}

/// 获取系统数据
struct SystemData {
    uptime_secs: f64,
    users: u32,
    load_avg: (f64, f64, f64),
}

impl SystemData {
    fn fetch() -> Self {
        let uptime_secs = libproc::read_uptime()
            .map(|u| u.uptime_secs)
            .unwrap_or(0.0);
        
        let users = libproc::users().unwrap_or_default();
        
        let load_avg = libproc::read_loadavg()
            .map(|l| (l.av1, l.av5, l.av15))
            .unwrap_or((0.0, 0.0, 0.0));
        
        Self {
            uptime_secs,
            users,
            load_avg,
        }
    }
}

/// 处理 --since 模式输出
fn handle_since_mode(use_container: bool) {
    if use_container {
        let container_uptime = libproc::read_container_uptime().unwrap_or(0.0);
        let epoch = crate::time::now_epoch();
        let since_epoch = (epoch as f64 - container_uptime).max(0.0) as u64;
        println!("{}", crate::format::format_since(since_epoch));
    } else {
        let btime = libproc::read_btime().unwrap_or_default();
        println!("{}", crate::format::format_since(btime));
    }
}

/// 处理 --raw 模式输出
fn handle_raw_mode(sys_data: &SystemData) {
    let epoch = crate::time::now_epoch();
    let (av1, av5, av15) = sys_data.load_avg;
    println!(
        "{}",
        crate::format::format_raw(
            epoch,
            sys_data.uptime_secs,
            sys_data.users,
            av1,
            av5,
            av15
        )
    );
}

/// 处理 --pretty 模式输出
fn handle_pretty_mode(uptime_secs: f64) {
    println!("{}", crate::format::format_pretty(uptime_secs));
}

/// 处理默认模式输出
fn handle_default_mode(uptime_secs: f64, sys_data: &SystemData) {
    let (av1, av5, av15) = sys_data.load_avg;
    println!(
        "{}",
        crate::format::format_line(uptime_secs, sys_data.users, av1, av5, av15)
    );
}

/// 获取实际使用的运行时间（系统或容器）
fn get_uptime(use_container: bool, sys_uptime: f64) -> f64 {
    if use_container {
        libproc::read_container_uptime().unwrap_or(sys_uptime)
    } else {
        sys_uptime
    }
}

pub fn run(cli: &Cli) {
    let mode = determine_output_mode(cli);
    let use_container = should_use_container(cli);
    
    // --since 模式不需要其他系统数据
    if mode == OutputMode::Since {
        handle_since_mode(use_container);
        return;
    }
    
    // 获取系统数据
    let sys_data = SystemData::fetch();
    
    // --raw 模式使用系统运行时间
    if mode == OutputMode::Raw {
        handle_raw_mode(&sys_data);
        return;
    }
    
    // 其他模式根据配置选择运行时间
    let uptime_secs = get_uptime(use_container, sys_data.uptime_secs);
    
    match mode {
        OutputMode::Pretty => handle_pretty_mode(uptime_secs),
        OutputMode::Default => handle_default_mode(uptime_secs, &sys_data),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_determine_output_mode() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: false,
            raw: false,
            since: false,
            version: false,
        };
        assert_eq!(determine_output_mode(&cli), OutputMode::Default);
    }

    #[test]
    fn test_determine_output_mode_priority() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: true,
            since: true,
            version: false,
        };
        // raw 优先级最高
        assert_eq!(determine_output_mode(&cli), OutputMode::Raw);
    }
}
