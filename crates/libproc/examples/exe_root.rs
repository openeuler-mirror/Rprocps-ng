//! libproc v2 - Exe 和 Root Item 使用示例

use libproc::{items::*, ProcInfo};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Exe 和 Root Item 示例 ===\n");

    let info = ProcInfo::new();

    // 获取 PID 1 (init/systemd)
    println!("--- PID 1 (init/systemd) ---");
    let process = info.process(1)?;

    let pid = process.get::<Pid>()?;
    let comm = process.get::<Comm>()?;

    println!("PID: {}", pid);
    println!("Command: {}", comm);

    // 获取可执行文件路径
    if let Ok(exe) = process.get::<Exe>() {
        println!("Executable: {}", exe);
    } else {
        println!("Executable: <无法读取>");
    }

    // 获取根目录
    if let Ok(root) = process.get::<Root>() {
        println!("Root: {}", root);
    } else {
        println!("Root: <无法读取>");
    }

    // 遍历前 10 个进程，显示它们的可执行文件路径
    println!("\n--- 前 10 个进程的可执行文件 ---");
    for (i, process) in info.processes()?.enumerate().take(10) {
        let pid = process.pid();
        let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
        let exe = process
            .try_get::<Exe>()
            .unwrap_or_else(|| "<无法读取>".to_string());

        println!("{:2}. PID {:5} - {:20} -> {}", i + 1, pid, comm, exe);
    }

    // 查找所有 bash 进程及其可执行文件路径
    println!("\n--- 所有 bash 进程 ---");
    let mut bash_count = 0;
    for process in info.processes()? {
        if let Some(comm) = process.try_get::<Comm>() {
            if comm == "bash" {
                bash_count += 1;
                let pid = process.pid();
                let exe = process
                    .try_get::<Exe>()
                    .unwrap_or_else(|| "<无法读取>".to_string());
                println!("  PID {} - {}", pid, exe);
            }
        }
    }

    if bash_count == 0 {
        println!("  未找到 bash 进程");
    } else {
        println!("\n总共找到 {} 个 bash 进程", bash_count);
    }

    Ok(())
}
