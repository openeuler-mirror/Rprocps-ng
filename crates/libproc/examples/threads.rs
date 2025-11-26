//! 演示如何使用 libproc v2 API 查询进程线程信息

use libproc::{items::*, ProcInfo};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== libproc v2 Thread Information Example ===\n");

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

            // 读取线程信息
            println!("Thread Information:");
            let thread_count = process.try_get::<ThreadCount>().unwrap_or(0);
            println!("  Thread count:        {}", thread_count);
            println!(
                "  Main thread ID:      {}",
                process.try_get::<MainThreadId>().unwrap_or(current_pid)
            );

            if let Some(thread_ids) = process.try_get::<ThreadIds>() {
                println!("  Thread IDs:          {:?}", thread_ids);
            }
            println!();
        }
        Err(e) => {
            eprintln!("Error reading current process: {}", e);
        }
    }

    // 显示所有多线程进程（前15个）
    println!("\nTop 15 Multi-threaded Processes:");
    println!(
        "{:<8} {:<25} {:>10} {:>10}",
        "PID", "Command", "Threads", "Main TID"
    );
    println!("{}", "-".repeat(60));

    let mut processes: Vec<_> = info
        .processes()?
        .filter_map(|p| {
            let pid = p.pid();
            let comm = p.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
            let thread_count = p.try_get::<ThreadCount>().unwrap_or(1);
            let main_tid = p.try_get::<MainThreadId>().unwrap_or(pid);

            // 只显示多线程进程
            if thread_count > 1 {
                Some((pid, comm, thread_count, main_tid))
            } else {
                None
            }
        })
        .collect();

    // 按线程数排序
    processes.sort_by(|a, b| b.2.cmp(&a.2));

    for (pid, comm, thread_count, main_tid) in processes.iter().take(15) {
        let display_comm = if comm.len() > 25 { &comm[..25] } else { comm };
        println!(
            "{:<8} {:<25} {:>10} {:>10}",
            pid, display_comm, thread_count, main_tid
        );
    }

    // 统计信息
    println!("\nStatistics:");
    let all_processes: Vec<_> = info.processes()?.collect();
    let total_processes = all_processes.len();
    let multi_threaded = all_processes
        .iter()
        .filter(|p| p.try_get::<ThreadCount>().unwrap_or(1) > 1)
        .count();
    let total_threads: usize = all_processes
        .iter()
        .map(|p| p.try_get::<ThreadCount>().unwrap_or(1))
        .sum();

    println!("  Total processes:     {}", total_processes);
    println!(
        "  Multi-threaded:      {} ({:.1}%)",
        multi_threaded,
        (multi_threaded as f64 / total_processes as f64) * 100.0
    );
    println!("  Total threads:       {}", total_threads);
    println!(
        "  Avg threads/process: {:.2}",
        total_threads as f64 / total_processes as f64
    );

    println!("\nCache statistics:");
    println!("  Cached processes: {}", info.cached_count());

    Ok(())
}
