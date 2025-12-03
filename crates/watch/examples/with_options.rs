//! 带选项的用法示例
//!
//! 本示例展示如何使用 watch 库的各种配置选项。
//!
//! 运行方式：
//! ```bash
//! cargo run --example with_options
//! ```

use watch::types::{Config, ColorMode, DiffMode, ExitCondition};
use watch::runner::WatchRunner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Watch 带选项用法示例 ===\n");
    
    // 创建配置并设置各种选项
    let mut config = Config::new();
    
    // 基本选项
    config.command = vec!["echo".to_string(), "Hello, Watch!".to_string()];
    config.interval = 2.0;  // 每 2 秒执行一次
    config.precise = true;  // 使用精确间隔模式
    
    // 显示选项
    config.show_title = true;   // 显示标题栏
    config.wrap = false;        // 禁用自动换行
    config.color_mode = ColorMode::Always;  // 总是显示颜色
    
    // 差异检测选项
    config.diff_mode = Some(DiffMode::Permanent);  // 永久高亮差异
    
    // 退出条件选项
    config.exit_condition = ExitCondition::OnNoChange(3);  // 连续 3 次无变化时退出
    
    // 其他选项
    config.beep_on_error = true;   // 命令失败时蜂鸣
    config.rerun_on_resize = true; // 终端大小改变时重新运行
    config.use_exec = false;       // 通过 shell 执行命令
    
    println!("配置选项:");
    println!("  命令: {}", config.command.join(" "));
    println!("  间隔: {} 秒", config.interval);
    println!("  精确模式: {}", config.precise);
    println!("  显示标题: {}", config.show_title);
    println!("  自动换行: {}", config.wrap);
    println!("  颜色模式: {:?}", config.color_mode);
    println!("  差异模式: {:?}", config.diff_mode);
    println!("  退出条件: {:?}", config.exit_condition);
    println!("  错误蜂鸣: {}", config.beep_on_error);
    println!("  大小重运行: {}", config.rerun_on_resize);
    println!("  使用 exec: {}", config.use_exec);
    println!();
    
    // 验证配置
    if let Err(e) = config.validate() {
        eprintln!("配置错误: {}", e);
        return Err(e.into());
    }
    
    println!("配置验证通过！");
    println!();
    
    // 创建并运行
    println!("创建 WatchRunner...");
    let mut runner = WatchRunner::new(config)?;
    println!("WatchRunner 创建成功！");
    println!();
    
    println!("开始运行 watch...");
    println!("提示：");
    println!("  - 按 Ctrl+C 或 'q' 键退出");
    println!("  - 连续 3 次输出无变化时自动退出");
    println!("---");
    println!();
    
    let exit_code = runner.run().await?;
    
    println!();
    println!("Watch 已退出，退出码: {}", exit_code);
    
    Ok(())
}