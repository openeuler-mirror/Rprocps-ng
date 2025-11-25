//! libproc v2 性能基准测试
//!
//! 运行方式: cargo bench --bench v2_benchmarks

use libproc::v2::{ProcInfo, items::*};
use std::time::Instant;

/// 基准测试：创建ProcInfo实例
fn bench_create_proc_info() -> std::time::Duration {
    let start = Instant::now();
    let _info = ProcInfo::new();
    start.elapsed()
}

/// 基准测试：获取单个进程信息
fn bench_get_single_process() -> std::time::Duration {
    let info = ProcInfo::new();
    let start = Instant::now();
    let _ = info.process(1);
    start.elapsed()
}

/// 基准测试：获取进程的基本字段
fn bench_get_basic_fields() -> std::time::Duration {
    let info = ProcInfo::new();
    let process = info.process(1).unwrap();
    
    let start = Instant::now();
    let _ = process.get::<Pid>();
    let _ = process.get::<Ppid>();
    let _ = process.get::<Comm>();
    let _ = process.get::<State>();
    start.elapsed()
}

/// 基准测试：获取进程的所有字段类型
fn bench_get_all_field_types() -> std::time::Duration {
    let info = ProcInfo::new();
    let process = info.process(1).unwrap();
    
    let start = Instant::now();
    // 基本信息
    let _ = process.try_get::<Pid>();
    let _ = process.try_get::<Ppid>();
    let _ = process.try_get::<Comm>();
    let _ = process.try_get::<Cmdline>();
    let _ = process.try_get::<State>();
    
    // 时间
    let _ = process.try_get::<Utime>();
    let _ = process.try_get::<Stime>();
    
    // 内存
    let _ = process.try_get::<VsizeBytes>();
    let _ = process.try_get::<RssBytes>();
    
    // I/O
    let _ = process.try_get::<ReadBytes>();
    let _ = process.try_get::<WriteBytes>();
    
    // 网络
    let _ = process.try_get::<TcpConnections>();
    let _ = process.try_get::<UnixSockets>();
    
    // 线程
    let _ = process.try_get::<ThreadCount>();
    let _ = process.try_get::<ThreadIds>();
    
    start.elapsed()
}

/// 基准测试：遍历所有进程
fn bench_iterate_all_processes() -> (std::time::Duration, usize) {
    let info = ProcInfo::new();
    
    let start = Instant::now();
    let processes: Vec<_> = info.processes().unwrap().collect();
    let elapsed = start.elapsed();
    
    (elapsed, processes.len())
}

/// 基准测试：遍历所有进程并获取基本信息
fn bench_iterate_with_basic_info() -> (std::time::Duration, usize) {
    let info = ProcInfo::new();
    
    let start = Instant::now();
    let count = info.processes().unwrap()
        .filter_map(|p| {
            let _pid = p.pid();
            let _comm = p.try_get::<Comm>();
            let _state = p.try_get::<State>();
            Some(())
        })
        .count();
    let elapsed = start.elapsed();
    
    (elapsed, count)
}

/// 基准测试：缓存效果测试
fn bench_cache_effectiveness() -> (std::time::Duration, std::time::Duration) {
    let info = ProcInfo::new();
    
    // 第一次访问（冷缓存）
    let start1 = Instant::now();
    let process1 = info.process(1).unwrap();
    let _ = process1.get::<Comm>();
    let first_access = start1.elapsed();
    
    // 第二次访问（热缓存）
    let start2 = Instant::now();
    let process2 = info.process(1).unwrap();
    let _ = process2.get::<Comm>();
    let second_access = start2.elapsed();
    
    (first_access, second_access)
}

/// 基准测试：Process克隆性能
fn bench_process_clone() -> std::time::Duration {
    let info = ProcInfo::new();
    let process = info.process(1).unwrap();
    
    let start = Instant::now();
    for _ in 0..1000 {
        let _cloned = process.clone();
    }
    start.elapsed()
}

/// 运行所有基准测试
fn main() {
    println!("=== libproc v2 Performance Benchmarks ===\n");
    
    // 预热
    let _ = ProcInfo::new();
    
    // 1. 创建ProcInfo
    let mut times = Vec::new();
    for _ in 0..100 {
        times.push(bench_create_proc_info());
    }
    let avg = times.iter().sum::<std::time::Duration>() / times.len() as u32;
    println!("1. Create ProcInfo:");
    println!("   Average: {:?}", avg);
    println!("   Min: {:?}", times.iter().min().unwrap());
    println!("   Max: {:?}", times.iter().max().unwrap());
    println!();
    
    // 2. 获取单个进程
    let mut times = Vec::new();
    for _ in 0..100 {
        times.push(bench_get_single_process());
    }
    let avg = times.iter().sum::<std::time::Duration>() / times.len() as u32;
    println!("2. Get Single Process (PID 1):");
    println!("   Average: {:?}", avg);
    println!("   Min: {:?}", times.iter().min().unwrap());
    println!("   Max: {:?}", times.iter().max().unwrap());
    println!();
    
    // 3. 获取基本字段
    let mut times = Vec::new();
    for _ in 0..1000 {
        times.push(bench_get_basic_fields());
    }
    let avg = times.iter().sum::<std::time::Duration>() / times.len() as u32;
    println!("3. Get Basic Fields (4 fields):");
    println!("   Average: {:?}", avg);
    println!("   Min: {:?}", times.iter().min().unwrap());
    println!("   Max: {:?}", times.iter().max().unwrap());
    println!();
    
    // 4. 获取所有字段类型
    let mut times = Vec::new();
    for _ in 0..100 {
        times.push(bench_get_all_field_types());
    }
    let avg = times.iter().sum::<std::time::Duration>() / times.len() as u32;
    println!("4. Get All Field Types (15 fields):");
    println!("   Average: {:?}", avg);
    println!("   Min: {:?}", times.iter().min().unwrap());
    println!("   Max: {:?}", times.iter().max().unwrap());
    println!();
    
    // 5. 遍历所有进程
    let (elapsed, count) = bench_iterate_all_processes();
    println!("5. Iterate All Processes:");
    println!("   Time: {:?}", elapsed);
    println!("   Count: {} processes", count);
    println!("   Per process: {:?}", elapsed / count as u32);
    println!();
    
    // 6. 遍历并获取基本信息
    let (elapsed, count) = bench_iterate_with_basic_info();
    println!("6. Iterate with Basic Info:");
    println!("   Time: {:?}", elapsed);
    println!("   Count: {} processes", count);
    println!("   Per process: {:?}", elapsed / count as u32);
    println!();
    
    // 7. 缓存效果
    let (first, second) = bench_cache_effectiveness();
    println!("7. Cache Effectiveness:");
    println!("   First access (cold):  {:?}", first);
    println!("   Second access (hot):  {:?}", second);
    println!("   Speedup: {:.2}x", first.as_nanos() as f64 / second.as_nanos() as f64);
    println!();
    
    // 8. Process克隆
    let elapsed = bench_process_clone();
    println!("8. Process Clone (1000 times):");
    println!("   Total: {:?}", elapsed);
    println!("   Per clone: {:?}", elapsed / 1000);
    println!();
    
    println!("=== Benchmark Complete ===");
}