//! 差异检测模式示例
//!
//! 本示例展示如何使用 watch 库的差异检测功能。
//!
//! 运行方式：
//! ```bash
//! cargo run --example diff_mode
//! ```

use watch::types::{Config, DiffMode, ExitCondition};
use watch::runner::WatchRunner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Watch 差异检测模式示例 ===\n");
    
    // 示例 1: 临时高亮模式
    println!("示例 1: 临时高亮模式 (Temporary)");
    println!("说明：变化的内容会被高亮显示，但只在下一次更新前可见");
    println!();
    
    let mut config1 = Config::new();
    config1.command = vec!["date".to_string(), "+%S".to_string()];  // 显示秒数
    config1.interval = 1.0;
    config1.diff_mode = Some(DiffMode::Temporary);
    config1.exit_condition = ExitCondition::OnNoChange(5);  // 5 次无变化后退出
    
    println!("配置:");
    println!("  命令: {}", config1.command.join(" "));
    println!("  差异模式: Temporary（临时高亮）");
    println!("  退出条件: 连续 5 次无变化");
    println!();
    
    // 示例 2: 永久高亮模式
    println!("示例 2: 永久高亮模式 (Permanent)");
    println!("说明：变化的内容会持续高亮，直到内容再次改变");
    println!();
    
    let mut config2 = Config::new();
    config2.command = vec!["echo".to_string(), "$RANDOM".to_string()];  // 显示随机数
    config2.interval = 2.0;
    config2.diff_mode = Some(DiffMode::Permanent);
    config2.exit_condition = ExitCondition::OnNoChange(3);  // 3 次无变化后退出
    
    println!("配置:");
    println!("  命令: {}", config2.command.join(" "));
    println!("  差异模式: Permanent（永久高亮）");
    println!("  退出条件: 连续 3 次无变化");
    println!();
    
    // 示例 3: 检测到变化时退出
    println!("示例 3: 检测到变化时退出");
    println!("说明：一旦检测到输出变化，立即退出");
    println!();
    
    let mut config3 = Config::new();
    config3.command = vec!["date".to_string()];
    config3.interval = 1.0;
    config3.diff_mode = Some(DiffMode::Temporary);
    config3.exit_condition = ExitCondition::OnChange;  // 检测到变化时退出
    
    println!("配置:");
    println!("  命令: {}", config3.command.join(" "));
    println!("  差异模式: Temporary");
    println!("  退出条件: 检测到变化时退出");
    println!();
    
    // 选择要运行的示例
    println!("请选择要运行的示例 (1/2/3):");
    println!("  1 - 临时高亮模式");
    println!("  2 - 永久高亮模式");
    println!("  3 - 检测到变化时退出");
    println!();
    println!("默认运行示例 1...");
    println!();
    
    // 这里默认运行示例 1
    let config = config1;
    
    // 验证配置
    if let Err(e) = config.validate() {
        eprintln!("配置错误: {}", e);
        return Err(e.into());
    }
    
    // 创建并运行
    let mut runner = WatchRunner::new(config)?;
    
    println!("开始运行 watch...");
    println!("提示：按 Ctrl+C 或 'q' 键退出");
    println!("---");
    println!();
    
    let exit_code = runner.run().await?;
    
    println!();
    println!("Watch 已退出，退出码: {}", exit_code);
    
    Ok(())
}