//! 演示MemoryInfo的AI-Ready序列化功能
//!
//! 运行方式:
//! ```bash
//! cargo run --package libproc --example memory_info_demo
//! ```

use libproc::meminfo::read_meminfo;
use libproc::schema::DataSchema;

fn main() {
    println!("=== MemoryInfo AI-Ready Demo ===\n");
    
    // 读取内存信息
    let meminfo = match read_meminfo() {
        Ok(info) => info,
        Err(e) => {
            eprintln!("Error reading meminfo: {}", e);
            return;
        }
    };
    
    // 转换为AI-Ready格式
    let ai_ready = meminfo.to_ai_ready();
    
    // 显示Schema信息
    println!("Schema Name: {}", libproc::meminfo::MemoryInfo::schema_name());
    println!("Schema Version: {}", libproc::meminfo::MemoryInfo::schema_version());
    println!();
    
    // 显示内存信息
    println!("Memory Information (in bytes):");
    println!("  Total:     {} bytes ({:.2} GB)", ai_ready.total_bytes, ai_ready.total_bytes as f64 / 1024.0 / 1024.0 / 1024.0);
    println!("  Used:      {} bytes ({:.2} GB)", ai_ready.used_bytes, ai_ready.used_bytes as f64 / 1024.0 / 1024.0 / 1024.0);
    println!("  Free:      {} bytes ({:.2} GB)", ai_ready.free_bytes, ai_ready.free_bytes as f64 / 1024.0 / 1024.0 / 1024.0);
    println!("  Available: {} bytes ({:.2} GB)", ai_ready.available_bytes, ai_ready.available_bytes as f64 / 1024.0 / 1024.0 / 1024.0);
    println!("  Buffers:   {} bytes ({:.2} MB)", ai_ready.buffers_bytes, ai_ready.buffers_bytes as f64 / 1024.0 / 1024.0);
    println!("  Cached:    {} bytes ({:.2} MB)", ai_ready.cached_bytes, ai_ready.cached_bytes as f64 / 1024.0 / 1024.0);
    println!();
    
    println!("Swap Information (in bytes):");
    println!("  Total: {} bytes ({:.2} GB)", ai_ready.swap_total_bytes, ai_ready.swap_total_bytes as f64 / 1024.0 / 1024.0 / 1024.0);
    println!("  Used:  {} bytes ({:.2} GB)", ai_ready.swap_used_bytes, ai_ready.swap_used_bytes as f64 / 1024.0 / 1024.0 / 1024.0);
    println!("  Free:  {} bytes ({:.2} GB)", ai_ready.swap_free_bytes, ai_ready.swap_free_bytes as f64 / 1024.0 / 1024.0 / 1024.0);
    println!();
    
    // JSON序列化
    println!("JSON Serialization:");
    match serde_json::to_string_pretty(&ai_ready) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("Error serializing to JSON: {}", e),
    }
    println!();
    
    // 显示Schema定义 (仅显示前几个字段)
    println!("Schema Definition (sample):");
    let schema = libproc::meminfo::MemoryInfo::schema_definition();
    println!("  Name: {}", schema["name"]);
    println!("  Version: {}", schema["version"]);
    println!("  Fields: {} defined", schema["fields"].as_object().unwrap().len());
}
