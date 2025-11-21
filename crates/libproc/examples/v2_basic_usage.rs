//! libproc v2 基本使用示例

use libproc::v2::{ProcInfo, items::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== libproc v2 API 示例 ===\n");
    
    // 1. 创建信息源
    let info = ProcInfo::new();
    
    // 2. 获取特定进程（PID 1 - init/systemd）
    println!("--- 获取 PID 1 的信息 ---");
    let process = info.process(1)?;
    
    // 3. 类型安全的字段访问
    let pid = process.get::<Pid>()?;
    let ppid = process.get::<Ppid>()?;
    let comm = process.get::<Comm>()?;
    let state = process.get::<State>()?;
    
    println!("PID: {}", pid);
    println!("PPID: {}", ppid);
    println!("Command: {}", comm);
    println!("State: {}", state);
    
    // 4. 获取更多信息
    if let Ok(cmdline) = process.get::<Cmdline>() {
        println!("Cmdline: {:?}", cmdline);
    }
    
    let utime = process.get::<Utime>()?;
    let stime = process.get::<Stime>()?;
    println!("User time: {} ticks", utime);
    println!("System time: {} ticks", stime);
    
    let euid = process.get::<Euid>()?;
    let egid = process.get::<Egid>()?;
    println!("EUID: {}, EGID: {}", euid, egid);
    
    // 5. 遍历所有进程
    println!("\n--- 列出前 10 个进程 ---");
    for (i, process) in info.processes()?.enumerate().take(10) {
        let pid = process.pid();
        let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
        let state = process.try_get::<State>().unwrap_or('?');
        
        println!("{:2}. PID {:5} - {} [{}]", i + 1, pid, comm, state);
    }
    
    // 6. 缓存管理
    println!("\n--- 缓存信息 ---");
    println!("缓存的进程数: {}", info.cached_count());
    
    // 7. 过滤进程
    println!("\n--- 查找运行中的进程 ---");
    let mut running_count = 0;
    for process in info.processes()? {
        if let Ok('R') = process.get::<State>() {
            running_count += 1;
            if running_count <= 5 {
                let pid = process.pid();
                let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
                println!("  PID {} - {}", pid, comm);
            }
        }
    }
    println!("总共 {} 个运行中的进程", running_count);
    
    Ok(())
}