use libproc::maps::read_smaps;

fn main() -> std::io::Result<()> {
    let pid = std::process::id() as i32;
    let smaps = read_smaps(pid)?;

    println!("Found {} smaps entries for PID {}", smaps.len(), pid);

    // 计算总计
    let mut total_size = 0u64;
    let mut total_rss = 0u64;
    let mut total_pss = 0u64;

    for entry in &smaps {
        total_size += entry.size;
        total_rss += entry.rss;
        total_pss += entry.pss;
    }

    println!("\nMemory Summary:");
    println!(
        "  Total Size:       {} KB ({:.2} MB)",
        total_size,
        total_size as f64 / 1024.0
    );
    println!(
        "  Total RSS:        {} KB ({:.2} MB)",
        total_rss,
        total_rss as f64 / 1024.0
    );
    println!(
        "  Total PSS:        {} KB ({:.2} MB)",
        total_pss,
        total_pss as f64 / 1024.0
    );

    println!("\nFirst 3 mappings with details:");
    for (i, entry) in smaps.iter().take(3).enumerate() {
        println!(
            "\n{}. {:016x}-{:016x} {} {}",
            i + 1,
            entry.map.address_start,
            entry.map.address_end,
            entry.map.perms,
            if entry.map.pathname.is_empty() {
                "(anonymous)"
            } else {
                &entry.map.pathname
            }
        );
        println!("   Size:          {} KB", entry.size);
        println!("   RSS:           {} KB", entry.rss);
        println!("   PSS:           {} KB", entry.pss);
        println!("   Private_Clean: {} KB", entry.private_clean);
        println!("   Private_Dirty: {} KB", entry.private_dirty);
        println!("   Shared_Clean:  {} KB", entry.shared_clean);
        println!("   Shared_Dirty:  {} KB", entry.shared_dirty);
    }

    Ok(())
}
