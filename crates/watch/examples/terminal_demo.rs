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
    println!("\n   这是备用屏幕中的内容！");
    println!("   你现在看到的是独立的屏幕缓冲区");
    println!("\n   2秒后将离开备用屏幕...");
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
    
    println!("\n5. 测试屏幕操作...");
    term.enter_alternate_screen()?;
    
    // 清屏
    term.clear()?;
    println!("   ✓ 清除屏幕");
    
    // 移动光标
    term.move_cursor(5, 5)?;
    print!("在位置 (5, 5) 的文本");
    io::stdout().flush()?;
    println!("\n   ✓ 移动光标到 (5, 5)");
    
    thread::sleep(Duration::from_secs(1));
    
    // 隐藏光标
    term.hide_cursor()?;
    println!("   ✓ 隐藏光标");
    
    thread::sleep(Duration::from_secs(1));
    
    // 显示光标
    term.show_cursor()?;
    println!("   ✓ 显示光标");
    
    // 刷新输出
    term.flush()?;
    println!("   ✓ 刷新输出缓冲区");
    
    thread::sleep(Duration::from_secs(1));
    
    term.leave_alternate_screen()?;
    
    println!("\n6. 测试幂等性...");
    term.enter_alternate_screen()?;
    term.enter_alternate_screen()?; // 重复调用
    println!("   ✓ 重复进入备用屏幕（幂等）");
    
    term.leave_alternate_screen()?;
    term.leave_alternate_screen()?; // 重复调用
    println!("   ✓ 重复离开备用屏幕（幂等）");
    
    println!("\n7. 测试终端尺寸获取...");
    match term.size() {
        Ok((width, height)) => {
            println!("   ✓ 终端尺寸: {}x{}", width, height);
            
            match term.width() {
                Ok(w) => println!("   ✓ 终端宽度: {}", w),
                Err(e) => println!("   ⚠ 无法获取宽度: {}", e),
            }
            
            match term.height() {
                Ok(h) => println!("   ✓ 终端高度: {}", h),
                Err(e) => println!("   ⚠ 无法获取高度: {}", e),
            }
        }
        Err(e) => {
            println!("   ⚠ 无法获取终端尺寸（可能不在 TTY 环境中）");
            println!("   错误: {}", e);
        }
    }
    
    println!("\n8. 测试组合操作...");
    term.enter_alternate_screen()?;
    term.clear()?;
    term.hide_cursor()?;
    term.move_cursor(10, 10)?;
    print!("组合操作测试");
    term.flush()?;
    println!("\n   ✓ 组合操作成功");
    
    thread::sleep(Duration::from_secs(1));
    
    term.show_cursor()?;
    term.leave_alternate_screen()?;
    
    println!("\n=== 演示完成 ===");
    println!("Terminal 将在 Drop 时自动清理资源");
    
    Ok(())
}