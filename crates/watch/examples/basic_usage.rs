//! 基本用法示例
//!
//! 本示例展示如何使用 watch 库的基本功能。
//!
//! 运行方式：
//! ```bash
//! cargo run --example basic_usage
//! ```

use watch::types::Config;
use watch::runner::WatchRunner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Watch 基本用法示例 ===\n");
    
    // 1. 创建配置
    let mut config = Config::new();
    config.command = vec!["date".to_string()];
    config.interval = 1.0;  // 每秒执行一次
    
    println!("配置信息:");
    println!("  命令: {}", config.command.join(" "));
    println!("  间隔: {} 秒", config.interval);
    println!("  显示标题: {}", config.show_title);
    println!("  自动换行: {}", config.wrap);
    println!();
    
    // 2. 验证配置
    if let Err(e) = config.validate() {
        eprintln!("配置错误: {}", e);
        return Err(e.into());
    }
    
    println!("配置验证通过！");
    println!();
    
    // 3. 创建运行器
    println!("创建 WatchRunner...");
    let mut runner = WatchRunner::new(config)?;
    println!("WatchRunner 创建成功！");
    println!();
    
    // 4. 运行（注意：这会进入无限循环，按 Ctrl+C 退出）
    println!("开始运行 watch...");
    println!("提示：按 Ctrl+C 或 'q' 键退出");
    println!("---");
    println!();
    
    let exit_code = runner.run().await?;
    
    println!();
    println!("Watch 已退出，退出码: {}", exit_code);
    
    Ok(())
}