//! 演示如何使用 libproc v2 API 查询进程 I/O 统计信息

use libproc::{items::*, ProcInfo};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== libproc v2 I/O Statistics Example ===\n");

    // 创建 ProcInfo 实例
    let info = ProcInfo::new();

    // 获取当前进程
    let current_pid = std::process::id() as i32;
    println!("Current process PID: {}\n", current_pid);

    match info.process(current_pid) {
        Ok(process) => {
            println!(
                "Process: {}",
                process
                    .try_get::<Comm>()
                    .unwrap_or_else(|| "unknown".to_string())
            );
            println!();

            // 读取 I/O 统计信息
            println!("I/O Statistics:");
            println!(
                "  Read bytes (actual):     {:>12} bytes",
                process.try_get::<ReadBytes>().unwrap_or(0)
            );
            println!(
                "  Write bytes (actual):    {:>12} bytes",
                process.try_get::<WriteBytes>().unwrap_or(0)
            );
            println!(
                "  Read chars (with cache): {:>12} bytes",
                process.try_get::<RChar>().unwrap_or(0)
            );
            println!(
                "  Write chars (with cache):{:>12} bytes",
                process.try_get::<WChar>().unwrap_or(0)
            );
            println!(
                "  Read syscalls:           {:>12}",
                process.try_get::<SyscR>().unwrap_or(0)
            );
            println!(
                "  Write syscalls:          {:>12}",
                process.try_get::<SyscW>().unwrap_or(0)
            );
            println!(
                "  Cancelled write bytes:   {:>12} bytes",
                process.try_get::<CancelledWriteBytes>().unwrap_or(0)
            );
            println!();
        }
        Err(e) => {
            eprintln!("Error reading current process: {}", e);
        }
    }

    // 显示所有进程的 I/O 统计（前10个）
    println!("\nTop 10 Processes by I/O Activity:");
    println!(
        "{:<8} {:<20} {:>15} {:>15}",
        "PID", "Command", "Read (bytes)", "Write (bytes)"
    );
    println!("{}", "-".repeat(70));

    let mut processes: Vec<_> = info
        .processes()?
        .filter_map(|p| {
            let pid = p.pid();
            let comm = p.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
            let read = p.try_get::<ReadBytes>().unwrap_or(0);
            let write = p.try_get::<WriteBytes>().unwrap_or(0);
            Some((pid, comm, read, write))
        })
        .collect();

    // 按总 I/O 排序
    processes.sort_by(|a, b| (b.2 + b.3).cmp(&(a.2 + a.3)));

    for (pid, comm, read, write) in processes.iter().take(10) {
        println!("{:<8} {:<20} {:>15} {:>15}", pid, comm, read, write);
    }

    println!("\nCache statistics:");
    println!("  Cached processes: {}", info.cached_count());

    Ok(())
}
