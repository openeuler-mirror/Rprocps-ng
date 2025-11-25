//! 进程监控示例
//!
//! 演示如何使用 libproc v2 API 监控进程变化

use libproc::v2::{ProcInfo, ProcessEvent, ProcessMonitor, MonitorStats};
use libproc::v2::items::Comm;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== libproc v2 Process Monitor Example ===\n");
    
    // 创建进程信息源
    let info = ProcInfo::new();
    
    println!("Starting process monitor...");
    println!("Monitoring interval: 1 second");
    println!("Press Ctrl+C to stop\n");
    
    // 创建监控器并添加事件回调
    let mut monitor = ProcessMonitor::new(info.clone())
        .with_interval(Duration::from_secs(1))
        .on_event(|event| {
            match event {
                ProcessEvent::Created(pid) => {
                    println!("[+] Process created: PID {}", pid);
                }
                ProcessEvent::Exited(pid) => {
                    println!("[-] Process exited: PID {}", pid);
                }
                ProcessEvent::StateChanged(pid, old_state, new_state) => {
                    println!("[~] Process {} state changed: {} -> {}", pid, old_state, new_state);
                }
            }
        });
    
    // 统计信息
    let mut stats = MonitorStats::new();
    let start_time = std::time::Instant::now();
    
    // 运行监控循环（10次迭代作为演示）
    println!("--- Monitoring for 10 seconds ---\n");
    
    let all_events = monitor.run_for(10)?;
    
    // 更新统计信息
    for events in &all_events {
        stats.update(events);
    }
    stats.duration = start_time.elapsed();
    
    // 显示统计信息
    println!("\n--- Monitoring Statistics ---");
    println!("Duration: {:.2}s", stats.duration.as_secs_f64());
    println!("Snapshots: {}", stats.snapshot_count);
    println!("Total events: {}", stats.total_events);
    println!("  Created: {}", stats.created_count);
    println!("  Exited: {}", stats.exited_count);
    println!("  State changed: {}", stats.state_changed_count);
    println!("Event rate: {:.2} events/sec", stats.event_rate());
    
    // 显示当前快照信息
    if let Some(snapshot) = monitor.snapshot() {
        println!("\n--- Current Snapshot ---");
        println!("Total processes: {}", snapshot.process_count());
        
        let state_counts = snapshot.state_counts();
        println!("Processes by state:");
        let mut states: Vec<_> = state_counts.iter().collect();
        states.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
        
        for (state, count) in states {
            let state_name = match state {
                'R' => "Running",
                'S' => "Sleeping",
                'D' => "Disk sleep",
                'Z' => "Zombie",
                'T' => "Stopped",
                't' => "Tracing stop",
                'X' => "Dead",
                'I' => "Idle",
                _ => "Unknown",
            };
            println!("  {}: {} ({})", state, count, state_name);
        }
    }
    
    // 演示：监控特定进程
    println!("\n--- Monitoring Specific Processes ---");
    println!("Looking for bash processes...\n");
    
    let mut bash_pids = Vec::new();
    for process in info.processes()? {
        if let Some(comm) = process.try_get::<Comm>() {
            if comm == "bash" {
                bash_pids.push(process.pid());
            }
        }
    }
    
    if !bash_pids.is_empty() {
        println!("Found {} bash processes:", bash_pids.len());
        for &pid in &bash_pids {
            println!("  PID {}", pid);
        }
        
        // 创建新的监控器，只关注这些进程
        println!("\nMonitoring bash processes for 5 seconds...");
        
        let mut bash_monitor = ProcessMonitor::new(info.clone())
            .with_interval(Duration::from_secs(1))
            .on_event(move |event| {
                match event {
                    ProcessEvent::Created(pid) if bash_pids.contains(pid) => {
                        println!("[+] Bash process created: PID {}", pid);
                    }
                    ProcessEvent::Exited(pid) if bash_pids.contains(pid) => {
                        println!("[-] Bash process exited: PID {}", pid);
                    }
                    ProcessEvent::StateChanged(pid, old, new) if bash_pids.contains(pid) => {
                        println!("[~] Bash process {} state: {} -> {}", pid, old, new);
                    }
                    _ => {}
                }
            });
        
        let _ = bash_monitor.run_for(5)?;
    } else {
        println!("No bash processes found");
    }
    
    // 演示：实时事件流
    println!("\n--- Real-time Event Stream (5 seconds) ---");
    println!("Creating/exiting processes will be detected...\n");
    
    let mut realtime_monitor = ProcessMonitor::new(info)
        .with_interval(Duration::from_millis(500));
    
    let mut event_count = 0;
    let max_events = 10;
    
    for _ in 0..max_events {
        let events = realtime_monitor.poll()?;
        
        for event in events {
            event_count += 1;
            
            match event {
                ProcessEvent::Created(pid) => {
                    println!("[{}] New process: PID {}", event_count, pid);
                }
                ProcessEvent::Exited(pid) => {
                    println!("[{}] Process exited: PID {}", event_count, pid);
                }
                ProcessEvent::StateChanged(pid, old, new) => {
                    println!("[{}] State change: PID {} ({} -> {})", event_count, pid, old, new);
                }
            }
        }
        
        std::thread::sleep(Duration::from_millis(500));
    }
    
    println!("\n--- Monitoring Complete ---");
    println!("Total events detected: {}", event_count);
    
    Ok(())
}