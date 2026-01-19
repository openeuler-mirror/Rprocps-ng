//! 演示配置序列化功能
//!
//! 运行方式：
//! ```bash
//! cargo run --example show_config
//! ```

use watch::config::ConfigBuilder;
use watch::types::{ColorMode, DiffMode, ExitCondition};

fn main() {
    println!("=== 示例 1: 基本配置 ===\n");
    let config1 = ConfigBuilder::new()
        .command(vec!["date".to_string()])
        .build()
        .unwrap();
    println!("{}\n", config1);

    println!("=== 示例 2: 自定义间隔和精确模式 ===\n");
    let config2 = ConfigBuilder::new()
        .interval(1.5)
        .precise(true)
        .command(vec!["echo".to_string(), "hello".to_string()])
        .build()
        .unwrap();
    println!("{}\n", config2);

    println!("=== 示例 3: 完整配置 ===\n");
    let config3 = ConfigBuilder::new()
        .interval(0.5)
        .precise(true)
        .show_title(false)
        .wrap(false)
        .use_exec(true)
        .color_mode(ColorMode::Always)
        .diff_mode(Some(DiffMode::Permanent))
        .exit_condition(ExitCondition::OnError)
        .beep_on_error(true)
        .rerun_on_resize(false)
        .command(vec!["ls".to_string(), "-la".to_string()])
        .build()
        .unwrap();
    println!("{}\n", config3);

    println!("=== 示例 4: 退出条件配置 ===\n");
    let config4 = ConfigBuilder::new()
        .exit_condition(ExitCondition::OnNoChange(5))
        .command(vec!["uptime".to_string()])
        .build()
        .unwrap();
    println!("{}\n", config4);
}
