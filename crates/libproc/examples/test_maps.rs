use libproc::maps::read_maps;

fn main() -> std::io::Result<()> {
    let pid = std::process::id() as i32;
    let maps = read_maps(pid)?;

    println!("Found {} memory mappings for PID {}", maps.len(), pid);
    println!("\nFirst 5 mappings:");
    for (i, entry) in maps.iter().take(5).enumerate() {
        println!(
            "{}. {:016x}-{:016x} {} offset:{:08x} dev:{} inode:{} {}",
            i + 1,
            entry.address_start,
            entry.address_end,
            entry.perms,
            entry.offset,
            entry.dev,
            entry.inode,
            if entry.pathname.is_empty() {
                "(anonymous)"
            } else {
                &entry.pathname
            }
        );
    }

    Ok(())
}
