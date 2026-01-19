//! 演示终端输出写入功能
//!
//! 运行方式：
//! ```bash
//! cargo run --example terminal_write_demo
//! ```

use std::thread;
use std::time::Duration;
use watch::terminal::Terminal;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut term = Terminal::new()?;

    println!("=== 终端输出写入演示 ===\n");

    // 演示 1: 基本写入
    println!("1. 基本写入（write）");
    term.write("Hello")?;
    term.write(", ")?;
    term.write("World")?;
    term.write("!")?;
    term.flush()?;
    println!("\n   ✓ 使用 write() 写入多个片段");

    thread::sleep(Duration::from_secs(1));

    // 演示 2: 行写入
    println!("\n2. 行写入（write_line）");
    term.write_line("这是第一行")?;
    term.write_line("这是第二行")?;
    term.write_line("这是第三行")?;
    term.flush()?;
    println!("   ✓ 使用 write_line() 写入多行");

    thread::sleep(Duration::from_secs(1));

    // 演示 3: 在备用屏幕中定位写入
    println!("\n3. 定位写入（write_at）");
    println!("   进入备用屏幕...");

    term.enter_alternate_screen()?;
    term.clear()?;
    term.hide_cursor()?;

    // 在不同位置写入内容
    term.write_at(0, 0, "┌─────────────────────────────┐")?;
    term.write_at(0, 1, "│  定位写入演示               │")?;
    term.write_at(0, 2, "├─────────────────────────────┤")?;
    term.write_at(0, 3, "│                             │")?;
    term.write_at(2, 3, "位置 (2, 3)")?;
    term.write_at(0, 4, "│                             │")?;
    term.write_at(2, 4, "位置 (2, 4)")?;
    term.write_at(0, 5, "│                             │")?;
    term.write_at(2, 5, "位置 (2, 5)")?;
    term.write_at(0, 6, "└─────────────────────────────┘")?;

    term.write_at(0, 8, "按任意键继续...")?;
    term.flush()?;

    thread::sleep(Duration::from_secs(3));

    // 演示 4: 动态内容更新
    term.clear()?;
    term.write_at(0, 0, "动态内容更新演示")?;
    term.write_at(0, 1, "─────────────────")?;
    term.flush()?;

    for i in 1..=10 {
        term.write_at(0, 3, &format!("计数器: {:2}", i))?;
        term.write_at(
            0,
            4,
            &format!(
                "进度: [{}{}]",
                "█".repeat(i as usize),
                "░".repeat((10 - i) as usize)
            ),
        )?;
        term.flush()?;
        thread::sleep(Duration::from_millis(200));
    }

    term.write_at(0, 6, "✓ 完成!")?;
    term.flush()?;

    thread::sleep(Duration::from_secs(2));

    // 演示 5: 特殊字符和 Unicode
    term.clear()?;
    term.write_at(0, 0, "特殊字符和 Unicode 支持")?;
    term.write_at(0, 1, "─────────────────────────")?;
    term.write_at(0, 3, "中文: 你好世界")?;
    term.write_at(0, 4, "Emoji: 🚀 🎉 ✨ 💻")?;
    term.write_at(0, 5, "符号: ┌─┐ │ └─┘")?;
    term.write_at(0, 6, "箭头: ← → ↑ ↓")?;
    term.flush()?;

    thread::sleep(Duration::from_secs(2));

    // 清理
    term.show_cursor()?;
    term.leave_alternate_screen()?;

    println!("   ✓ 定位写入演示完成");

    println!("\n=== 演示完成 ===");

    Ok(())
}
