//! 演示如何使用 libproc v2 API 查询进程网络连接信息

use libproc::{items::*, ProcInfo};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== libproc v2 Network Statistics Example ===\n");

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

            // 读取网络统计信息
            println!("Network Statistics:");
            println!(
                "  TCP connections:     {:>6}",
                process.try_get::<TcpConnections>().unwrap_or(0)
            );
            println!(
                "  TCP6 connections:    {:>6}",
                process.try_get::<Tcp6Connections>().unwrap_or(0)
            );
            println!(
                "  UDP sockets:         {:>6}",
                process.try_get::<UdpSockets>().unwrap_or(0)
            );
            println!(
                "  UDP6 sockets:        {:>6}",
                process.try_get::<Udp6Sockets>().unwrap_or(0)
            );
            println!(
                "  Unix sockets:        {:>6}",
                process.try_get::<UnixSockets>().unwrap_or(0)
            );
            println!();
        }
        Err(e) => {
            eprintln!("Error reading current process: {}", e);
        }
    }

    // 显示所有进程的网络活动（前10个）
    println!("\nTop 10 Processes by Network Activity:");
    println!(
        "{:<8} {:<20} {:>8} {:>8} {:>8}",
        "PID", "Command", "TCP", "UDP", "Unix"
    );
    println!("{}", "-".repeat(60));

    let mut processes: Vec<_> = info
        .processes()?
        .filter_map(|p| {
            let pid = p.pid();
            let comm = p.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
            let tcp = p.try_get::<TcpConnections>().unwrap_or(0);
            let tcp6 = p.try_get::<Tcp6Connections>().unwrap_or(0);
            let udp = p.try_get::<UdpSockets>().unwrap_or(0);
            let udp6 = p.try_get::<Udp6Sockets>().unwrap_or(0);
            let unix = p.try_get::<UnixSockets>().unwrap_or(0);

            let total = tcp + tcp6 + udp + udp6 + unix;
            if total > 0 {
                Some((pid, comm, tcp + tcp6, udp + udp6, unix, total))
            } else {
                None
            }
        })
        .collect();

    // 按总连接数排序
    processes.sort_by(|a, b| b.5.cmp(&a.5));

    for (pid, comm, tcp, udp, unix, _) in processes.iter().take(10) {
        println!(
            "{:<8} {:<20} {:>8} {:>8} {:>8}",
            pid,
            if comm.len() > 20 { &comm[..20] } else { comm },
            tcp,
            udp,
            unix
        );
    }

    println!("\nCache statistics:");
    println!("  Cached processes: {}", info.cached_count());

    Ok(())
}
