# libproc v2 API

## 概述

libproc v2 是基于 libproc2 设计理念的新一代进程信息库，提供类型安全、高性能的进程信息访问接口。

## 核心设计原则

1. **类型安全**: 使用 Rust 类型系统在编译时保证正确性
2. **懒加载**: 只在需要时读取和解析数据
3. **缓存**: 避免重复读取相同的数据
4. **零成本抽象**: 运行时开销最小化

## 核心概念

### Item Trait

零大小类型（ZST），用于类型安全的字段标识。每个 Item 类型代表一个可查询的进程字段。

```rust
pub trait Item {
    const ID: ItemId;
    type Value;
    fn extract(data: &ProcessData) -> Result<Self::Value>;
}
```

### Process

轻量级进程句柄，提供类型安全的字段访问。内部使用 `Arc` 共享数据，克隆成本很低。

```rust
let process = info.process(1234)?;
let pid: i32 = process.get::<Pid>()?;
let comm: String = process.get::<Comm>()?;
```

### ProcInfo

信息源，管理进程数据的生命周期和缓存。

```rust
let info = ProcInfo::new();
let process = info.process(1234)?;
```

### ProcessData

内部数据存储，使用 `OnceCell` 实现懒加载和缓存。

## 可用的 Item 类型

### 基本信息
- `Pid` - 进程 ID
- `Ppid` - 父进程 ID
- `Comm` - 命令名
- `Cmdline` - 命令行参数
- `State` - 进程状态
- `Session` - 会话 ID
- `TtyNr` - 终端号
- `Tpgid` - 终端进程组 ID
- `Flags` - 进程标志
- `Priority` - 优先级
- `Nice` - Nice 值
- `NumThreads` - 线程数
- `Wchan` - 等待通道

### 时间相关
- `Utime` - 用户态 CPU 时间
- `Stime` - 内核态 CPU 时间
- `Cutime` - 子进程用户态 CPU 时间
- `Cstime` - 子进程内核态 CPU 时间
- `Starttime` - 进程启动时间

### 用户和组
- `Euid` - 有效用户 ID
- `Ruid` - 真实用户 ID
- `Suid` - 保存的用户 ID
- `Fuid` - 文件系统用户 ID
- `Egid` - 有效组 ID
- `Rgid` - 真实组 ID
- `Sgid` - 保存的组 ID
- `Fgid` - 文件系统组 ID

### 内存
- `VsizeBytes` - 虚拟内存大小（字节）
- `RssBytes` - 常驻内存大小（字节）

### I/O 统计
- `ReadBytes` - 实际从磁盘读取的字节数
- `WriteBytes` - 实际写入磁盘的字节数
- `RChar` - 读取系统调用的字节数（含缓存）
- `WChar` - 写入系统调用的字节数（含缓存）
- `SyscR` - 读取系统调用次数
- `SyscW` - 写入系统调用次数
- `CancelledWriteBytes` - 取消写入的字节数

### 网络信息
- `TcpConnections` - TCP连接数
- `Tcp6Connections` - TCP6(IPv6)连接数
- `UdpSockets` - UDP套接字数
- `Udp6Sockets` - UDP6套接字数
- `UnixSockets` - Unix域套接字数

### 线程信息
- `ThreadCount` - 线程数量
- `ThreadIds` - 线程ID列表
- `MainThreadId` - 主线程ID

**总计: 43个Item类型**

## 使用示例

### 基本用法

```rust
use libproc::v2::{ProcInfo, items::*};

// 创建信息源
let info = ProcInfo::new();

// 获取进程句柄
let process = info.process(1234)?;

// 类型安全的字段访问
let pid: i32 = process.get::<Pid>()?;
let comm: String = process.get::<Comm>()?;
let ppid: i32 = process.get::<Ppid>()?;

println!("PID: {}, Command: {}, PPID: {}", pid, comm, ppid);
```

### 遍历所有进程

```rust
use libproc::v2::{ProcInfo, items::*};

let info = ProcInfo::new();

for process in info.processes()? {
    let pid = process.pid();
    let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
    println!("{}: {}", pid, comm);
}
```

### 过滤进程

```rust
use libproc::v2::{ProcInfo, items::*};

let info = ProcInfo::new();

// 查找所有运行中的进程
for process in info.processes()? {
    if let Ok('R') = process.get::<State>() {
        let pid = process.pid();
        let comm = process.try_get::<Comm>().unwrap_or_else(|| "?".to_string());
        println!("Running: {} - {}", pid, comm);
    }
}
```

### 缓存管理

```rust
use libproc::v2::ProcInfo;

let info = ProcInfo::new();

// 获取进程（会被缓存）
let _ = info.process(1)?;
let _ = info.process(2)?;

println!("Cached processes: {}", info.cached_count());

// 清除缓存
info.clear_cache();

// 移除特定进程的缓存
info.remove_from_cache(1);
```

### 进程树操作

```rust
use libproc::v2::{ProcInfo, tree::ProcessTree};

let info = ProcInfo::new();

// 构建进程树
let tree = ProcessTree::build(&info)?;

// 获取树的统计信息
let stats = tree.stats();
println!("Total processes: {}", stats.total_processes);
println!("Max depth: {}", stats.max_depth);

// 查找进程的子进程
let children = tree.children(1);
println!("Init has {} children", children.len());

// 查找进程的祖先
let ancestors = tree.ancestors(current_pid);
println!("Ancestors: {:?}", ancestors);

// 遍历进程树
tree.level_order_traverse(|node, level| {
    println!("Level {}: PID {}", level, node.pid);
});
```

## 性能特性

1. **懒加载**: 字段只在首次访问时读取
2. **缓存**: 已读取的数据会被缓存，避免重复 I/O
3. **零成本抽象**: Item 类型是零大小的，不占用运行时内存
4. **共享数据**: Process 句柄使用 Arc 共享数据，克隆成本低

## 错误处理

```rust
use libproc::v2::{ProcInfo, items::*, Error};

let info = ProcInfo::new();

match info.process(999999) {
    Ok(process) => {
        // 处理进程
    }
    Err(Error::ProcessNotFound(pid)) => {
        println!("Process {} not found", pid);
    }
    Err(Error::PermissionDenied { path }) => {
        println!("Permission denied: {}", path);
    }
    Err(e) => {
        println!("Error: {}", e);
    }
}
```

## 与旧 API 的对比

### 旧 API (v1)
```rust
// 紧耦合的迭代器设计
let pids_info = PidsInfo::new()?;
for pid_stack in pids_info {
    let pid = pid_stack.get(PidItem::Pid)?;
    let comm = pid_stack.get(PidItem::Comm)?;
}
```

### 新 API (v2)
```rust
// 解耦的设计
let info = ProcInfo::new();
for process in info.processes()? {
    let pid = process.get::<Pid>()?;
    let comm = process.get::<Comm>()?;
}
```

## 测试

运行测试：
```bash
cargo test --lib v2
```

运行示例：
```bash
cargo run --example v2_basic_usage
cargo run --example v2_io_stats
cargo run --example v2_net_stats
cargo run --example v2_threads
cargo run --example v2_process_tree
```

运行性能基准测试：
```bash
cargo bench --bench v2_benchmarks
```

## 已完成的功能 ✅

1. ✅ 核心架构（Item trait、Process、ProcInfo、ProcessData）
2. ✅ 43个Item类型（基本、时间、用户/组、内存、I/O、网络、线程）
3. ✅ 懒加载和智能缓存
4. ✅ 性能基准测试（缓存加速118倍）
5. ✅ 进程树构建和遍历
6. ✅ 完整的文档和示例
7. ✅ 61个单元测试（100%通过）

## 未来计划

1. 实现进程监控功能
2. 优化缓存策略（自动过期、LRU）
3. 添加更多高级Item类型
4. 逐步迁移现有工具到v2 API
5. 发布到crates.io

## 文档

- [API使用指南](../../API_GUIDE.md) - 完整的API参考和使用示例
- [性能分析报告](../../PERFORMANCE_ANALYSIS.md) - 详细的性能测试结果
- [重构方案文档](../../REFACTORING_PLAN.md) - 设计理念和架构说明
- [最终实现总结](../../V2_FINAL_SUMMARY.md) - 完整的实现总结

## 参考

- [libproc2 设计文档](https://gitlab.com/procps-ng/procps/-/blob/master/Documentation/libproc-2.md)
- [procps-ng 项目](https://gitlab.com/procps-ng/procps)