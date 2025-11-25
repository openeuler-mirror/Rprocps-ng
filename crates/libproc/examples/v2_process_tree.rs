//! 进程树构建和遍历示例
//!
//! 演示如何使用 libproc v2 API 构建和遍历进程树

use libproc::v2::{ProcInfo, tree::ProcessTree};
use libproc::v2::items::Comm;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== libproc v2 Process Tree Example ===\n");
    
    // 创建进程信息源
    let info = ProcInfo::new();
    
    // 构建进程树
    println!("Building process tree...");
    let tree = ProcessTree::build(&info)?;
    
    // 获取树的统计信息
    let stats = tree.stats();
    println!("\nProcess Tree Statistics:");
    println!("  Total processes:  {}", stats.total_processes);
    println!("  Max depth:        {}", stats.max_depth);
    println!("  Leaf processes:   {}", stats.leaf_count);
    println!("  Root PID:         {}", stats.root_pid);
    
    // 显示init进程的直接子进程
    println!("\n--- Init Process (PID 1) Children ---");
    let init_children = tree.children(1);
    println!("Init has {} direct children:", init_children.len());
    
    for (i, &child_pid) in init_children.iter().take(10).enumerate() {
        if let Ok(process) = info.process(child_pid) {
            let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
            println!("  {}. PID {:6} - {}", i + 1, child_pid, comm);
        }
    }
    
    if init_children.len() > 10 {
        println!("  ... and {} more", init_children.len() - 10);
    }
    
    // 查找当前进程的祖先
    let current_pid = std::process::id() as i32;
    println!("\n--- Current Process Ancestry ---");
    println!("Current PID: {}", current_pid);
    
    let ancestors = tree.ancestors(current_pid);
    println!("Ancestors ({} levels):", ancestors.len());
    
    for (i, &ancestor_pid) in ancestors.iter().enumerate() {
        if let Ok(process) = info.process(ancestor_pid) {
            let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
            println!("  Level {}: PID {:6} - {}", i + 1, ancestor_pid, comm);
        }
    }
    
    // 显示进程树的一部分（前3层）
    println!("\n--- Process Tree (First 3 Levels) ---");
    let mut count = 0;
    tree.level_order_traverse(|node, level| {
        if level <= 2 && count < 30 {
            let indent = "  ".repeat(level);
            if let Ok(process) = info.process(node.pid) {
                let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
                let child_info = if node.child_count() > 0 {
                    format!(" ({} children)", node.child_count())
                } else {
                    String::new()
                };
                println!("{}├─ PID {:6} - {}{}", indent, node.pid, comm, child_info);
                count += 1;
            }
        }
    });
    
    // 查找特定进程的信息
    println!("\n--- Process Relationships ---");
    
    // 查找systemd相关进程
    let mut systemd_pids = Vec::new();
    for process in info.processes()? {
        if let Some(comm) = process.try_get::<Comm>() {
            if comm.contains("systemd") {
                systemd_pids.push(process.pid());
                if systemd_pids.len() >= 3 {
                    break;
                }
            }
        }
    }
    
    for &pid in &systemd_pids {
        if let Ok(process) = info.process(pid) {
            let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
            println!("\nProcess: {} (PID {})", comm, pid);
            
            // 子进程
            let children = tree.children(pid);
            println!("  Children: {}", children.len());
            
            // 兄弟进程
            let siblings = tree.siblings(pid);
            println!("  Siblings: {}", siblings.len());
            
            // 后代进程
            let descendants = tree.descendants(pid);
            println!("  Descendants: {}", descendants.len());
            
            // 节点深度
            if let Some(node) = tree.find(pid) {
                println!("  Subtree depth: {}", node.depth());
            }
        }
    }
    
    // 遍历统计
    println!("\n--- Traversal Statistics ---");
    
    let mut process_by_level: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    tree.level_order_traverse(|_node, level| {
        *process_by_level.entry(level).or_insert(0) += 1;
    });
    
    println!("Processes by tree level:");
    let mut levels: Vec<_> = process_by_level.iter().collect();
    levels.sort_by_key(|(level, _)| *level);
    
    for (level, count) in levels.iter().take(10) {
        println!("  Level {}: {} processes", level, count);
    }
    
    // 缓存统计
    println!("\n--- Cache Statistics ---");
    println!("Cached processes: {}", info.cached_count());
    
    Ok(())
}