//! 退出条件示例
//!
//! 本示例展示 watch 库支持的各种退出条件。
//!
//! 运行方式：
//! ```bash
//! cargo run --example exit_conditions
//! ```

use watch::types::{Config, ExitCondition};
use watch::runner::WatchRunner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Watch 退出条件示例 ===\n");
    
    // 示例 1: 用户中断（默认）
    println!("示例 1: 用户中断 (UserInterrupt)");
    println!("说明：只有用户按 Ctrl+C 或 'q' 键时才退出");
    println!();
    
    let mut config1 = Config::new();
    config1.command = vec!["date".to_string()];
    config1.interval = 1.0;
    config1.exit_condition = ExitCondition::UserInterrupt;
    
    println!("配置:");
    println!("  命令: {}", config1.command.join(" "));
    println!("  退出条件: UserInterrupt");
    println!();
    
    // 示例 2: 命令错误时退出
    println!("示例 2: 命令错误时退出 (OnError)");
    println!("说明：当命令返回非零退出码时自动退出");
    println!();
    
    let mut config2 = Config::new();
    config2.command = vec!["sh".to_string(), "-c".to_string(), 
                          "if [ $(date +%S) -gt 30 ]; then exit 1; fi; date".to_string()];
    config2.interval = 1.0;
    config2.exit_condition = ExitCondition::OnError;
    config2.beep_on_error = true;  // 错误时蜂鸣
    
    println!("配置:");
    println!("  命令: 当秒数 > 30 时返回错误");
    println!("  退出条件: OnError");
    println!("  错误蜂鸣: 是");
    println!();
    
    // 示例 3: 输出变化时退出
    println!("示例 3: 输出变化时退出 (OnChange)");
    println!("说明：一旦检测到输出变化，立即退出");
    println!();
    
    let mut config3 = Config::new();
    config3.command = vec!["date".to_string(), "+%S".to_string()];
    config3.interval = 1.0;
    config3.exit_condition = ExitCondition::OnChange;
    
    println!("配置:");
    println!("  命令: {}", config3.command.join(" "));
    println!("  退出条件: OnChange");
    println!();
    
    // 示例 4: 连续无变化时退出
    println!("示例 4: 连续无变化时退出 (OnNoChange)");
    println!("说明：连续 N 次输出无变化时自动退出");
    println!();
    
    let mut config4 = Config::new();
    config4.command = vec!["echo".to_string(), "stable output".to_string()];
    config4.interval = 1.0;
    config4.exit_condition = ExitCondition::OnNoChange(3);  // 连续 3 次无变化
    
    println!("配置:");
    println!("  命令: {}", config4.command.join(" "));
    println!("  退出条件: OnNoChange(3) - 连续 3 次无变化");
    println!();
    
    // 选择要运行的示例
    println!("请选择要运行的示例 (1/2/3/4):");
    println!("  1 - 用户中断（需要手动退出）");
    println!("  2 - 命令错误时退出");
    println!("  3 - 输出变化时退出");
    println!("  4 - 连续无变化时退出");
    println!();
    println!("默认运行示例 4（最快完成）...");
    println!();
    
    // 这里默认运行示例 4（最快完成）
    let config = config4;
    
    // 验证配置
    if let Err(e) = config.validate() {
        eprintln!("配置错误: {}", e);
        return Err(e.into());
    }
    
    // 创建并运行
    let mut runner = WatchRunner::new(config)?;
    
    println!("开始运行 watch...");
    println!("提示：观察退出条件如何工作");
    println!("---");
    println!();
    
    let exit_code = runner.run().await?;
    
    println!();
    println!("Watch 已退出，退出码: {}", exit_code);
    println!();
    
    // 解释退出码
    match exit_code {
        0 => println!("退出码 0: 正常退出"),
        1 => println!("退出码 1: 命令执行失败"),
        2 => println!("退出码 2: 检测到输出变化"),
        _ => println!("退出码 {}: 其他原因", exit_code),
    }
    
    Ok(())
}