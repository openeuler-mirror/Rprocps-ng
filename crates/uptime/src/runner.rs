//! 执行控制器模块
//! 
//! 负责根据配置选择执行模式，协调数据收集和格式化

use crate::config::{Config, OutputMode};
use crate::collector::SystemCollector;
use crate::formatter;

/// 执行 uptime 命令
/// 
/// 根据配置的输出模式，收集系统数据并格式化输出
pub fn run(config: &Config) {
    match config.output_mode {
        OutputMode::Default => run_default(config),
        OutputMode::Pretty => run_pretty(config),
        OutputMode::Since => run_since(config),
        OutputMode::Raw => run_raw(config),
    }
}

/// 执行默认模式
/// 
/// 输出格式: " HH:MM:SS up X days, HH:MM, N users, load average: X.XX, X.XX, X.XX"
fn run_default(config: &Config) {
    let data = collect_data(config);
    let output = formatter::format_default(&data);
    println!("{}", output);
}

/// 执行友好格式模式
/// 
/// 输出格式: "up X days, Y hours, Z minutes"
fn run_pretty(config: &Config) {
    let data = collect_data(config);
    let output = formatter::format_pretty(&data);
    println!("{}", output);
}

/// 执行启动时间模式
/// 
/// 输出格式: "YYYY-MM-DD HH:MM:SS"
fn run_since(config: &Config) {
    let data = collect_data(config);
    let output = formatter::format_since(&data);
    println!("{}", output);
}

/// 执行原始数据模式
/// 
/// 输出格式: "epoch uptime users load1 load5 load15"
fn run_raw(config: &Config) {
    let data = collect_data(config);
    let output = formatter::format_raw(&data);
    println!("{}", output);
}

/// 收集系统数据
/// 
/// 根据配置决定是否使用容器模式，并处理错误
fn collect_data(config: &Config) -> crate::collector::SystemData {
    let use_container = config.container_mode || SystemCollector::detect_container();
    let collector = SystemCollector::new(use_container);
    
    collector.collect().unwrap_or_else(|e| {
        eprintln!("uptime: error collecting system data: {}", e);
        std::process::exit(1);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;

    // ========== 辅助函数 ==========
    
    fn create_test_config(mode: OutputMode, container: bool) -> Config {
        Config {
            output_mode: mode,
            container_mode: container,
            help: false,
            version: false,
        }
    }

    // ========== run 函数测试 ==========

    #[test]
    fn test_run_default_mode() {
        let config = create_test_config(OutputMode::Default, false);
        // 这个测试会产生输出，但不应该 panic
        run(&config);
    }

    #[test]
    fn test_run_pretty_mode() {
        let config = create_test_config(OutputMode::Pretty, false);
        run(&config);
    }

    #[test]
    fn test_run_since_mode() {
        let config = create_test_config(OutputMode::Since, false);
        run(&config);
    }

    #[test]
    fn test_run_raw_mode() {
        let config = create_test_config(OutputMode::Raw, false);
        run(&config);
    }

    #[test]
    fn test_run_with_container_mode() {
        let config = create_test_config(OutputMode::Default, true);
        run(&config);
    }

    #[test]
    fn test_run_all_modes_sequentially() {
        let modes = vec![
            OutputMode::Default,
            OutputMode::Pretty,
            OutputMode::Since,
            OutputMode::Raw,
        ];
        
        for mode in modes {
            let config = create_test_config(mode, false);
            run(&config);
        }
    }

    #[test]
    fn test_run_multiple_times() {
        let config = create_test_config(OutputMode::Default, false);
        // 多次运行应该都能成功
        run(&config);
        run(&config);
        run(&config);
    }

    // ========== collect_data 测试 ==========

    #[test]
    fn test_collect_data_without_container() {
        let config = create_test_config(OutputMode::Default, false);
        let data = collect_data(&config);
        
        // 验证数据有效性
        assert!(data.uptime_secs >= 0.0);
        assert!(data.boot_time > 0);
        assert!(data.current_time > 0);
    }

    #[test]
    fn test_collect_data_with_container() {
        let config = create_test_config(OutputMode::Default, true);
        let data = collect_data(&config);
        
        // 即使在容器模式下也应该能收集到数据（可能降级到系统模式）
        assert!(data.uptime_secs >= 0.0);
    }

    #[test]
    fn test_collect_data_consistency() {
        let config = create_test_config(OutputMode::Default, false);
        let data1 = collect_data(&config);
        
        // 短暂延迟
        std::thread::sleep(std::time::Duration::from_millis(10));
        
        let data2 = collect_data(&config);
        
        // 运行时间应该增加或保持不变
        assert!(data2.uptime_secs >= data1.uptime_secs);
        
        // 启动时间应该相同
        assert_eq!(data1.boot_time, data2.boot_time);
    }

    // ========== 模式特定测试 ==========

    #[test]
    fn test_run_default_produces_output() {
        // 这个测试验证默认模式会产生输出
        // 实际输出会打印到 stdout，这里只验证不会 panic
        let config = create_test_config(OutputMode::Default, false);
        run_default(&config);
    }

    #[test]
    fn test_run_pretty_produces_output() {
        let config = create_test_config(OutputMode::Pretty, false);
        run_pretty(&config);
    }

    #[test]
    fn test_run_since_produces_output() {
        let config = create_test_config(OutputMode::Since, false);
        run_since(&config);
    }

    #[test]
    fn test_run_raw_produces_output() {
        let config = create_test_config(OutputMode::Raw, false);
        run_raw(&config);
    }

    // ========== 集成测试 ==========

    #[test]
    fn test_run_with_all_config_combinations() {
        let modes = vec![
            OutputMode::Default,
            OutputMode::Pretty,
            OutputMode::Since,
            OutputMode::Raw,
        ];
        
        let container_modes = vec![false, true];
        
        for mode in &modes {
            for &container in &container_modes {
                let config = create_test_config(*mode, container);
                run(&config);
            }
        }
    }

    #[test]
    fn test_config_from_cli_integration() {
        // 测试从 CLI 创建配置并运行
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: false,
            since: false,
            version: false,
        };
        
        let config = Config::from_cli(&cli);
        assert_eq!(config.output_mode, OutputMode::Pretty);
        
        // 运行应该成功
        run(&config);
    }

    #[test]
    fn test_container_detection_integration() {
        // 测试容器检测与数据收集的集成
        let config = create_test_config(OutputMode::Default, false);
        let data = collect_data(&config);
        
        // 数据应该有效，无论是否在容器中
        assert!(data.uptime_secs >= 0.0);
        assert!(data.boot_time > 0);
        assert!(data.load_avg.one_min >= 0.0);
        assert!(data.load_avg.five_min >= 0.0);
        assert!(data.load_avg.fifteen_min >= 0.0);
    }
}