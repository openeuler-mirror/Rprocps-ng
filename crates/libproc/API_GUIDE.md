# libproc v2 API 使用指南

## 目录
- [快速开始](#快速开始)
- [核心概念](#核心概念)
- [API参考](#api参考)
- [使用示例](#使用示例)
- [错误处理](#错误处理)
- [性能优化](#性能优化)
- [迁移指南](#迁移指南)

## 快速开始

### 添加依赖

```toml
[dependencies]
libproc = "0.1"
```

### 基本用法

```rust
use libproc::v2::{ProcInfo, items::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 创建进程信息源
    let info = ProcInfo::new();
    
    // 获取单个进程
    let process = info.process(1)?;
    
    // 类型安全地访问字段
    let pid: i32 = process.get::<Pid>()?;
    let comm: String = process.get::<Comm>()?;
    
    println!("PID: {}, Command: {}", pid, comm);
    
    Ok(())
}
```

## 核心概念

### 1. ProcInfo - 进程信息源

`ProcInfo` 是进程信息的入口点，负责：
- 管理进程数据的生命周期
- 提供线程安全的缓存
- 创建 `Process` 句柄

```rust
let info = ProcInfo::new();
```

### 2. Process - 进程句柄

`Process` 是轻量级的进程访问接口：
- 使用 `Arc` 共享数据，克隆成本低
- 提供类型安全的字段访问
- 实现了常用的 trait (Debug, Display, PartialEq, Hash)

```rust
let process = info.process(1234)?;
let cloned = process.clone(); // 仅增加引用计数
```

### 3. Item - 字段标识符

`Item` 是零大小类型（ZST），用于类型安全的字段访问：
- 编译时类型检查
- 无运行时开销
- 自动推导返回类型

```rust
let pid: i32 = process.get::<Pid>()?;      // 返回 i32
let comm: String = process.get::<Comm>()?; // 返回 String
```

### 4. 懒加载和缓存

数据采用懒加载策略：
- 仅在首次访问时读取文件
- 读取后自动缓存
- 避免重复的文件I/O

```rust
let stat = data.stat()?;  // 第一次：读取文件
let stat = data.stat()?;  // 第二次：使用缓存
```

## API参考

### ProcInfo

#### 创建实例

```rust
pub fn new() -> Self
```

创建新的 `ProcInfo` 实例。

#### 获取单个进程

```rust
pub fn process(&self, pid: i32) -> Result<Process>
```

获取指定 PID 的进程句柄。如果进程不存在或无法访问，返回错误。

#### 遍历所有进程

```rust
pub fn processes(&self) -> Result<ProcessIterator>
```

返回所有可访问进程的迭代器。

#### 缓存管理

```rust
pub fn clear_cache(&self)                    // 清除所有缓存
pub fn remove_from_cache(&self, pid: i32)    // 移除特定进程的缓存
pub fn cached_count(&self) -> usize          // 获取缓存的进程数
```

### Process

#### 获取进程ID

```rust
pub fn pid(&self) -> i32
```

获取进程ID，这是唯一总是可用的字段。

#### 获取字段

```rust
pub fn get<I: Item>(&self) -> Result<I::Value>
```

类型安全地获取进程字段。如果字段不可用，返回错误。

```rust
pub fn try_get<I: Item>(&self) -> Option<I::Value>
```

尝试获取字段，失败时返回 `None`。

### 可用的 Item 类型

#### 基本信息 (13个)
- `Pid` - 进程ID (i32)
- `Ppid` - 父进程ID (i32)
- `Comm` - 命令名 (String)
- `Cmdline` - 命令行参数 (Vec<String>)
- `State` - 进程状态 (char)
- `Session` - 会话ID (i32)
- `TtyNr` - 终端号 (i32)
- `Tpgid` - 终端进程组ID (i32)
- `Flags` - 进程标志 (u32)
- `Priority` - 优先级 (i64)
- `Nice` - Nice值 (i64)
- `NumThreads` - 线程数 (i64)
- `Wchan` - 等待通道 (u64)

#### 时间相关 (5个)
- `Utime` - 用户态CPU时间 (u64)
- `Stime` - 内核态CPU时间 (u64)
- `Cutime` - 子进程用户态CPU时间 (i64)
- `Cstime` - 子进程内核态CPU时间 (i64)
- `Starttime` - 进程启动时间 (u64)

#### 用户和组 (8个)
- `Euid`, `Ruid`, `Suid`, `Fuid` - 用户ID (u32)
- `Egid`, `Rgid`, `Sgid`, `Fgid` - 组ID (u32)

#### 内存 (2个)
- `VsizeBytes` - 虚拟内存大小 (u64)
- `RssBytes` - 常驻内存大小 (u64)

#### I/O统计 (7个)
- `ReadBytes` - 实际读取字节数 (u64)
- `WriteBytes` - 实际写入字节数 (u64)
- `RChar` - 读取系统调用字节数 (u64)
- `WChar` - 写入系统调用字节数 (u64)
- `SyscR` - 读取系统调用次数 (u64)
- `SyscW` - 写入系统调用次数 (u64)
- `CancelledWriteBytes` - 取消写入字节数 (u64)

#### 网络信息 (5个)
- `TcpConnections` - TCP连接数 (usize)
- `Tcp6Connections` - TCP6连接数 (usize)
- `UdpSockets` - UDP套接字数 (usize)
- `Udp6Sockets` - UDP6套接字数 (usize)
- `UnixSockets` - Unix域套接字数 (usize)

#### 线程信息 (3个)
- `ThreadCount` - 线程数量 (usize)
- `ThreadIds` - 线程ID列表 (Vec<i32>)
- `MainThreadId` - 主线程ID (i32)

**总计: 43个Item类型**

## 使用示例

### 示例1: 获取进程基本信息

```rust
use libproc::v2::{ProcInfo, items::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let info = ProcInfo::new();
    let process = info.process(1)?;
    
    println!("PID: {}", process.get::<Pid>()?);
    println!("PPID: {}", process.get::<Ppid>()?);
    println!("Command: {}", process.get::<Comm>()?);
    println!("State: {}", process.get::<State>()?);
    
    Ok(())
}
```

### 示例2: 遍历所有进程

```rust
use libproc::v2::{ProcInfo, items::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let info = ProcInfo::new();
    
    for process in info.processes()? {
        if let Some(comm) = process.try_get::<Comm>() {
            println!("{}: {}", process.pid(), comm);
        }
    }
    
    Ok(())
}
```

### 示例3: 过滤进程

```rust
use libproc::v2::{ProcInfo, items::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let info = ProcInfo::new();
    
    // 查找所有bash进程
    let bash_processes: Vec<_> = info.processes()?
        .filter(|p| {
            p.try_get::<Comm>()
                .map(|c| c == "bash")
                .unwrap_or(false)
        })
        .collect();
    
    println!("Found {} bash processes", bash_processes.len());
    
    Ok(())
}
```

### 示例4: 获取内存使用情况

```rust
use libproc::v2::{ProcInfo, items::*};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let info = ProcInfo::new();
    
    let mut processes: Vec<_> = info.processes()?
        .filter_map(|p| {
            let pid = p.pid();
            let comm = p.try_get::<Comm>()?;
            let rss = p.try_get::<RssBytes>()?;
            Some((pid, comm, rss))
        })
        .collect();
    
    // 按内存使用排序
    processes.sort_by(|a, b| b.2.cmp(&a.2));
    
    println!("Top 10 processes by memory:");
    for (pid, comm, rss) in processes.iter().take(10) {
        println!("{:>6} {:>10} MB  {}", pid, rss / 1024 / 1024, comm);
    }
    
    Ok(())
}
```

### 示例5: 监控I/O活动

```rust
use libproc::v2::{ProcInfo, items::*};
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let info = ProcInfo::new();
    let process = info.process(1234)?;
    
    loop {
        let read = process.try_get::<ReadBytes>().unwrap_or(0);
        let write = process.try_get::<WriteBytes>().unwrap_or(0);
        
        println!("Read: {} bytes, Write: {} bytes", read, write);
        
        // 清除缓存以获取最新数据
        info.remove_from_cache(1234);
        
        thread::sleep(Duration::from_secs(1));
    }
}
```

## 错误处理

### 错误类型

```rust
pub enum Error {
    Io(std::io::Error),           // I/O错误
    ProcessNotFound(i32),          // 进程不存在
    PermissionDenied(i32),         // 权限拒绝
    ParseError {                   // 解析错误
        field: String,
        message: String,
    },
}
```

### 错误处理策略

#### 1. 使用 `?` 操作符传播错误

```rust
fn get_process_info(pid: i32) -> Result<String, Box<dyn std::error::Error>> {
    let info = ProcInfo::new();
    let process = info.process(pid)?;
    let comm = process.get::<Comm>()?;
    Ok(comm)
}
```

#### 2. 使用 `try_get` 忽略错误

```rust
let comm = process.try_get::<Comm>().unwrap_or_else(|| "unknown".to_string());
```

#### 3. 匹配特定错误

```rust
use libproc::v2::Error;

match info.process(pid) {
    Ok(process) => { /* 处理进程 */ },
    Err(Error::ProcessNotFound(_)) => println!("进程不存在"),
    Err(Error::PermissionDenied(_)) => println!("权限不足"),
    Err(e) => println!("其他错误: {}", e),
}
```

## 性能优化

### 1. 利用缓存

```rust
let info = ProcInfo::new();

// 第一次访问会读取文件
let process1 = info.process(1)?;
let comm1 = process1.get::<Comm>()?;  // 读取文件

// 第二次访问使用缓存
let process2 = info.process(1)?;
let comm2 = process2.get::<Comm>()?;  // 使用缓存，快118倍！
```

### 2. 批量处理

```rust
// 一次性收集所有进程
let processes: Vec<_> = info.processes()?.collect();

// 然后批量处理
for process in &processes {
    // 处理每个进程
}
```

### 3. 按需访问

```rust
// 只访问需要的字段
let pid = process.get::<Pid>()?;
let comm = process.get::<Comm>()?;

// 避免访问不需要的字段
// let _ = process.get::<ReadBytes>()?;  // 如果不需要就不要访问
```

### 4. 清理缓存

```rust
// 定期清理缓存以释放内存
info.clear_cache();

// 或只清理特定进程
info.remove_from_cache(pid);
```

## 迁移指南

### 从 v1 API 迁移到 v2 API

#### v1 API (旧)

```rust
use libproc::procfs::pids;

let processes = pids::all_pids()?;
for pid in processes {
    if let Ok(stat) = pids::stat(pid) {
        println!("{}: {}", pid, stat.comm);
    }
}
```

#### v2 API (新)

```rust
use libproc::v2::{ProcInfo, items::*};

let info = ProcInfo::new();
for process in info.processes()? {
    if let Some(comm) = process.try_get::<Comm>() {
        println!("{}: {}", process.pid(), comm);
    }
}
```

### 主要区别

| 特性 | v1 API | v2 API |
|------|--------|--------|
| 类型安全 | ❌ | ✅ |
| 缓存 | ❌ | ✅ |
| 懒加载 | ❌ | ✅ |
| 性能 | 基准 | 5-10x |
| API设计 | 函数式 | 面向对象 |

## 最佳实践

### 1. 复用 ProcInfo 实例

```rust
// ✅ 好
let info = ProcInfo::new();
for _ in 0..100 {
    let process = info.process(1)?;
    // 使用缓存
}

// ❌ 差
for _ in 0..100 {
    let info = ProcInfo::new();  // 每次都创建新实例
    let process = info.process(1)?;
}
```

### 2. 使用 try_get 处理可选字段

```rust
// ✅ 好
let comm = process.try_get::<Comm>().unwrap_or_else(|| "unknown".to_string());

// ❌ 差
let comm = process.get::<Comm>().unwrap();  // 可能panic
```

### 3. 及时清理缓存

```rust
// 长时间运行的程序
loop {
    // 处理进程
    
    // 定期清理缓存
    if iteration % 1000 == 0 {
        info.clear_cache();
    }
}
```

## 常见问题

### Q: 为什么有些字段返回错误？

A: 可能的原因：
1. 进程已退出
2. 权限不足（如访问其他用户的进程）
3. 文件不存在（如某些内核线程没有cmdline）

使用 `try_get` 可以优雅地处理这些情况。

### Q: 如何获取实时数据？

A: 清除缓存后重新访问：

```rust
info.remove_from_cache(pid);
let process = info.process(pid)?;
let data = process.get::<SomeItem>()?;
```

### Q: 性能如何？

A: 参见 [PERFORMANCE_ANALYSIS.md](PERFORMANCE_ANALYSIS.md)

关键数据：
- 缓存命中: 135ns
- 遍历所有进程: ~1ms
- 缓存加速: 118倍

## 更多资源

- [性能分析报告](PERFORMANCE_ANALYSIS.md)
- [重构方案](REFACTORING_PLAN.md)
- [实现总结](V2_FINAL_SUMMARY.md)
- [示例程序](examples/)

## 贡献

欢迎贡献代码和文档！请参考项目的贡献指南。

## 许可证

与主项目相同。