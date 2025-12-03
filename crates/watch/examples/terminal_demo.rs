//! 演示终端控制功能
//!
//! 运行方式：
//! ```bash
//! cargo run --example terminal_demo
//! ```

use std::io::{self, Write};
use std::thread;
use std::time::Duration;
use watch::terminal::Terminal;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Terminal 控制演示 ===\n");
    
    // 创建终端控制器
    println!("1. 创建终端控制器...");
    let mut term = Terminal::new()?;
    println!("   ✓ 终端控制器创建成功");
    println!("   - 备用屏幕模式: {}", term.is_in_alternate_screen());
    println!("   - 原始模式: {}", term.is_in_raw_mode());
    
    thread::sleep(Duration::from_secs(1));
    
    // 进入备用屏幕
    println!("\n2. 进入备用屏幕模式...");
    term.enter_alternate_screen()?;
    println!("   ✓ 已进入备用屏幕");
    println!("   - 备用屏幕模式: {}", term.is_in_alternate_screen());
    
    thread::sleep(Duration::from_secs(2));
    
    // 在备用屏幕中显示内容
    print!("\n   这是备用屏幕中的内容！\n");
    print!("   你现在看到的是独立的屏幕缓冲区\n");
    print!("\n   2秒后将离开备用屏幕...\n");
    io::stdout().flush()?;
    
    thread::sleep(Duration::from_secs(2));
    
    // 离开备用屏幕
    println!("\n3. 离开备用屏幕模式...");
    term.leave_alternate_screen()?;
    println!("   ✓ 已离开备用屏幕");
    println!("   - 备用屏幕模式: {}", term.is_in_alternate_screen());
    
    // 测试原始模式（可能在某些环境中失败）
    println!("\n4. 测试原始模式...");
    match term.enable_raw_mode() {
        Ok(_) => {
            println!("   ✓ 原始模式已启用");
            println!("   - 原始模式: {}", term.is_in_raw_mode());
            
            thread::sleep(Duration::from_millis(500));
            
            term.disable_raw_mode()?;
            println!("   ✓ 原始模式已禁用");
            println!("   - 原始模式: {}", term.is_in_raw_mode());
        }
        Err(e) => {
            println!("   ⚠ 无法启用原始模式（可能不在 TTY 环境中）");
            println!("   错误: {}", e);
        }
    }
    
    println!("\n5. 测试幂等性...");
    term.enter_alternate_screen()?;
    term.enter_alternate_screen()?; // 重复调用
    println!("   ✓ 重复进入备用屏幕（幂等）");
    
    term.leave_alternate_screen()?;
    term.leave_alternate_screen()?; // 重复调用
    println!("   ✓ 重复离开备用屏幕（幂等）");
    
    println!("\n=== 演示完成 ===");
    println!("Terminal 将在 Drop 时自动清理资源");
    
    Ok(())
}