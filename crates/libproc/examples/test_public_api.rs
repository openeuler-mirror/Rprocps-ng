//! 测试 libproc 公共 API 的可访问性

use libproc::{read_maps, read_smaps, MapEntry, SmapsEntry};

fn main() -> std::io::Result<()> {
    let pid = std::process::id() as i32;
    
    println!("Testing libproc public API for PID {}\n", pid);
    
    // 测试 read_maps 函数
    println!("1. Testing read_maps()...");
    let maps: Vec<MapEntry> = read_maps(pid)?;
    println!("   ✓ Successfully read {} memory mappings", maps.len());
    
    if let Some(first) = maps.first() {
        println!("   First mapping: {:016x}-{:016x} {}",
            first.address_start,
            first.address_end,
            first.perms);
    }
    
    // 测试 read_smaps 函数
    println!("\n2. Testing read_smaps()...");
    let smaps: Vec<SmapsEntry> = read_smaps(pid)?;
    println!("   ✓ Successfully read {} smaps entries", smaps.len());
    
    if let Some(first) = smaps.first() {
        println!("   First entry: {:016x}-{:016x}, Size: {} KB, RSS: {} KB",
            first.map.address_start,
            first.map.address_end,
            first.size,
            first.rss);
    }
    
    // 测试类型可访问性
    println!("\n3. Testing type accessibility...");
    let _map_entry: MapEntry = maps[0].clone();
    let _smaps_entry: SmapsEntry = smaps[0].clone();
    println!("   ✓ MapEntry and SmapsEntry types are accessible");
    
    println!("\n✅ All public API tests passed!");
    
    Ok(())
}
