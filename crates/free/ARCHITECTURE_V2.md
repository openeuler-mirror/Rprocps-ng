# free 命令 V2 架构设计

## 概述

本文档描述 `free` 命令基于 libproc V2 API 的全新架构设计。该设计完全重构现有实现，采用类型安全、模块化的方式对接 V2 API。

## 设计目标

1. **对接 V2 API**: 完全使用 libproc V2 API 获取系统内存信息
2. **类型安全**: 利用 Rust 类型系统确保编译时正确性
3. **模块化**: 清晰的职责分离，易于测试和维护
4. **高性能**: 利用 V2 API 的缓存机制提升性能
5. **兼容性**: 保持与原生 procps-ng free 命令的输出兼容

## 架构概览

```
┌─────────────────────────────────────────────────────────────┐
│                         main.rs                              │
│  - 命令行解析                                                 │
│  - 初始化 libproc                                            │
│  - 调用 runner                                               │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                       runner.rs                              │
│  - 控制执行流程（单次/循环/计数）                              │
│  - 协调 collector 和 formatter                               │
└────────────┬───────────────────────────┬────────────────────┘
             │                           │
             ▼                           ▼
┌────────────────────────┐    ┌─────────────────────────────┐
│     collector.rs       │    │       formatter.rs          │
│  - 使用 V2 API         │    │  - 格式化输出               │
│  - 收集系统内存信息     │    │  - 支持多种显示模式          │
│  - 创建 MemoryInfo     │    │  - 人类可读格式             │
└────────────────────────┘    └─────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────────────────────────┐
│                    libproc V2 API                            │
│  - SysInfo (新增): 系统级信息 Item                            │
│  - MemInfo Item: 内存统计信息                                │
│  - 懒加载和缓存                                              │
└─────────────────────────────────────────────────────────────┘
```

## 核心模块设计

### 1. V2 API 扩展 - 系统内存 Items

在 `libproc/src/v2/` 中新增系统级信息支持：

#### 1.1 新增 `sysinfo.rs` 模块

```rust
// libproc/src/v2/sysinfo.rs

/// 系统信息源（类似 ProcInfo，但用于系统级信息）
pub struct SysInfo {
    meminfo_cache: Arc<Mutex<Option<MemInfoData>>>,
}

impl SysInfo {
    pub fn new() -> Self { ... }
    
    /// 获取内存信息（带缓存）
    pub fn meminfo(&self) -> Result<MemInfoData> { ... }
    
    /// 清除缓存
    pub fn clear_cache(&self) { ... }
}

/// 内存信息数据（从 /proc/meminfo 解析）
#[derive(Clone, Debug)]
pub struct MemInfoData {
    pub mem_total: u64,      // KiB
    pub mem_free: u64,
    pub mem_available: u64,
    pub buffers: u64,
    pub cached: u64,
    pub sreclaimable: u64,
    pub shmem: u64,
    pub swap_total: u64,
    pub swap_free: u64,
    pub swap_cached: u64,
    pub commit_limit: u64,
    pub committed_as: u64,
    pub high_total: u64,
    pub high_free: u64,
    pub low_total: u64,
    pub low_free: u64,
}
```

#### 1.2 系统内存 Items

```rust
// libproc/src/v2/items/system.rs

/// 系统总内存（KiB）
pub struct MemTotal;
impl SysItem for MemTotal {
    type Value = u64;
    fn extract(sysinfo: &SysInfo) -> Result<u64> {
        Ok(sysinfo.meminfo()?.mem_total)
    }
}

/// 系统可用内存（KiB）
pub struct MemAvailable;
impl SysItem for MemAvailable {
    type Value = u64;
    fn extract(sysinfo: &SysInfo) -> Result<u64> {
        Ok(sysinfo.meminfo()?.mem_available)
    }
}

// ... 其他系统内存 Items
```

### 2. free 命令模块

#### 2.1 数据模型 (`models.rs`)

```rust
// crates/free/src/models.rs

/// 内存统计信息（已计算好的值）
#[derive(Clone, Debug)]
pub struct MemoryStats {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub shared: u64,
    pub buff_cache: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub swap_free: u64,
}

/// Low/High 内存统计（32位系统）
#[derive(Clone, Debug)]
pub struct LowHighStats {
    pub low_total: u64,
    pub low_used: u64,
    pub low_free: u64,
    pub high_total: u64,
    pub high_used: u64,
    pub high_free: u64,
}

/// 提交内存统计
#[derive(Clone, Debug)]
pub struct CommitStats {
    pub limit: u64,
    pub committed: u64,
    pub free: u64,
}

/// Wide 模式额外信息
#[derive(Clone, Debug)]
pub struct WideStats {
    pub buffers: u64,
    pub cache: u64,
}

/// 完整的内存信息（包含所有可选统计）
#[derive(Clone, Debug)]
pub struct MemoryInfo {
    pub memory: MemoryStats,
    pub lowhigh: Option<LowHighStats>,
    pub commit: Option<CommitStats>,
    pub wide: Option<WideStats>,
}
```

#### 2.2 数据收集器 (`collector.rs`)

```rust
// crates/free/src/collector.rs

use libproc::v2::SysInfo;
use crate::models::*;
use crate::cli::Cli;

/// 内存信息收集器
pub struct MemoryCollector {
    sysinfo: SysInfo,
}

impl MemoryCollector {
    pub fn new() -> Self {
        Self {
            sysinfo: SysInfo::new(),
        }
    }
    
    /// 收集内存信息
    pub fn collect(&self, cli: &Cli) -> Result<MemoryInfo> {
        let meminfo = self.sysinfo.meminfo()?;
        
        // 计算基本内存统计
        let memory = self.compute_memory_stats(&meminfo);
        
        // 根据选项收集额外信息
        let lowhigh = if cli.lohi {
            Some(self.compute_lowhigh_stats(&meminfo))
        } else {
            None
        };
        
        let commit = if cli.committed {
            Some(self.compute_commit_stats(&meminfo))
        } else {
            None
        };
        
        let wide = if cli.wide {
            Some(self.compute_wide_stats(&meminfo))
        } else {
            None
        };
        
        Ok(MemoryInfo {
            memory,
            lowhigh,
            commit,
            wide,
        })
    }
    
    /// 计算内存统计（遵循 procps-ng 算法）
    fn compute_memory_stats(&self, meminfo: &MemInfoData) -> MemoryStats {
        let total = meminfo.mem_total;
        let free = meminfo.mem_free;
        let shared = meminfo.shmem;
        let buff_cache = meminfo.buffers + meminfo.cached + meminfo.sreclaimable;
        
        let available = if meminfo.mem_available > 0 {
            meminfo.mem_available
        } else {
            // 旧内核回退算法
            let mut avail = free + buff_cache;
            if avail > total {
                avail = total;
            }
            avail
        };
        
        let used = if meminfo.mem_available > 0 {
            total.saturating_sub(meminfo.mem_available)
        } else {
            total.saturating_sub(free).saturating_sub(buff_cache)
        };
        
        let swap_total = meminfo.swap_total;
        let swap_free = meminfo.swap_free;
        let swap_used = swap_total.saturating_sub(swap_free);
        
        MemoryStats {
            total,
            used,
            free,
            shared,
            buff_cache,
            available,
            swap_total,
            swap_used,
            swap_free,
        }
    }
    
    fn compute_lowhigh_stats(&self, meminfo: &MemInfoData) -> LowHighStats {
        // Low/High 内存计算逻辑
        // ...
    }
    
    fn compute_commit_stats(&self, meminfo: &MemInfoData) -> CommitStats {
        CommitStats {
            limit: meminfo.commit_limit,
            committed: meminfo.committed_as,
            free: meminfo.commit_limit.saturating_sub(meminfo.committed_as),
        }
    }
    
    fn compute_wide_stats(&self, meminfo: &MemInfoData) -> WideStats {
        WideStats {
            buffers: meminfo.buffers,
            cache: meminfo.cached + meminfo.sreclaimable,
        }
    }
    
    /// 清除缓存（用于循环模式获取最新数据）
    pub fn clear_cache(&self) {
        self.sysinfo.clear_cache();
    }
}
```

#### 2.3 格式化器 (`formatter.rs`)

```rust
// crates/free/src/formatter.rs

use crate::models::*;
use crate::cli::Cli;
use crate::units::UnitConverter;

/// 输出格式化器
pub struct Formatter {
    converter: UnitConverter,
}

impl Formatter {
    pub fn new(cli: &Cli) -> Self {
        Self {
            converter: UnitConverter::from_cli(cli),
        }
    }
    
    /// 格式化表格输出
    pub fn format_table<W: Write>(
        &self,
        writer: &mut W,
        info: &MemoryInfo,
        cli: &Cli,
    ) -> io::Result<()> {
        // 打印表头
        self.print_header(writer, cli)?;
        
        // 打印内存行
        self.print_memory_row(writer, &info.memory, cli)?;
        
        // 打印 Low/High（如果有）
        if let Some(ref lowhigh) = info.lowhigh {
            self.print_lowhigh_rows(writer, lowhigh, cli)?;
        }
        
        // 打印 Swap 行
        self.print_swap_row(writer, &info.memory, cli)?;
        
        // 打印 Commit 行（如果有）
        if let Some(ref commit) = info.commit {
            self.print_commit_row(writer, commit, cli)?;
        }
        
        // 打印 Total 行（如果需要）
        if cli.total {
            self.print_total_row(writer, &info.memory, cli)?;
        }
        
        Ok(())
    }
    
    /// 格式化单行输出
    pub fn format_line<W: Write>(
        &self,
        writer: &mut W,
        info: &MemoryInfo,
        cli: &Cli,
    ) -> io::Result<()> {
        // 单行格式输出
        // ...
    }
    
    // 私有辅助方法
    fn print_header<W: Write>(&self, writer: &mut W, cli: &Cli) -> io::Result<()> {
        // ...
    }
    
    fn print_memory_row<W: Write>(
        &self,
        writer: &mut W,
        stats: &MemoryStats,
        cli: &Cli,
    ) -> io::Result<()> {
        // ...
    }
    
    // ... 其他打印方法
}
```

#### 2.4 单位转换器 (`units.rs`)

```rust
// crates/free/src/units.rs

use crate::cli::Cli;

/// 单位类型
#[derive(Clone, Copy, Debug)]
pub enum Unit {
    Bytes,
    Kilo,
    Mega,
    Giga,
    Tera,
    Peta,
    Kibi,
    Mebi,
    Gibi,
    Tebi,
    Pebi,
}

/// 单位转换器
pub struct UnitConverter {
    unit: Option<Unit>,
    human_readable: bool,
    si: bool,
}

impl UnitConverter {
    pub fn from_cli(cli: &Cli) -> Self {
        let unit = if cli.bytes {
            Some(Unit::Bytes)
        } else if cli.kilo {
            Some(Unit::Kilo)
        } else if cli.mega {
            Some(Unit::Mega)
        } else if cli.giga {
            Some(Unit::Giga)
        } else if cli.tera {
            Some(Unit::Tera)
        } else if cli.peta {
            Some(Unit::Peta)
        } else if cli.kibi {
            Some(Unit::Kibi)
        } else if cli.mebi {
            Some(Unit::Mebi)
        } else if cli.gibi {
            Some(Unit::Gibi)
        } else if cli.tebi {
            Some(Unit::Tebi)
        } else if cli.pebi {
            Some(Unit::Pebi)
        } else {
            None // 默认 KiB
        };
        
        Self {
            unit,
            human_readable: cli.human_readable,
            si: cli.si,
        }
    }
    
    /// 转换值（从 KiB）
    pub fn convert(&self, value_kib: u64) -> String {
        if self.human_readable {
            self.humanize(value_kib)
        } else if let Some(unit) = self.unit {
            self.scale(value_kib, unit).to_string()
        } else {
            value_kib.to_string()
        }
    }
    
    fn scale(&self, value_kib: u64, unit: Unit) -> u64 {
        // 单位转换逻辑
        // ...
    }
    
    fn humanize(&self, value_kib: u64) -> String {
        // 人类可读格式
        // ...
    }
}
```

#### 2.5 执行器 (`runner.rs`)

```rust
// crates/free/src/runner.rs

use crate::cli::Cli;
use crate::collector::MemoryCollector;
use crate::formatter::Formatter;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

/// 执行 free 命令
pub fn run(cli: &Cli) -> io::Result<()> {
    let collector = MemoryCollector::new();
    let formatter = Formatter::new(cli);
    
    // 根据选项决定执行模式
    match (cli.refresh_interval, cli.count) {
        // 循环模式（带间隔和计数）
        (Some(interval), Some(count)) if interval > 0.0 && count > 0 => {
            run_loop_with_count(&collector, &formatter, cli, interval, count as usize)
        }
        // 循环模式（仅带间隔）
        (Some(interval), None) if interval > 0.0 => {
            run_loop_infinite(&collector, &formatter, cli, interval)
        }
        // 计数模式（无间隔）
        (None, Some(count)) if count > 1 => {
            run_count(&collector, &formatter, cli, count as usize)
        }
        // 单次模式
        _ => run_once(&collector, &formatter, cli),
    }
}

fn run_once(
    collector: &MemoryCollector,
    formatter: &Formatter,
    cli: &Cli,
) -> io::Result<()> {
    let info = collector.collect(cli)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    
    if cli.line {
        formatter.format_line(&mut writer, &info, cli)?;
    } else {
        formatter.format_table(&mut writer, &info, cli)?;
    }
    
    Ok(())
}

fn run_loop_with_count(
    collector: &MemoryCollector,
    formatter: &Formatter,
    cli: &Cli,
    interval: f64,
    count: usize,
) -> io::Result<()> {
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    
    for i in 0..count {
        collector.clear_cache(); // 获取最新数据
        
        let info = collector.collect(cli)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        
        if cli.line {
            formatter.format_line(&mut writer, &info, cli)?;
        } else {
            formatter.format_table(&mut writer, &info, cli)?;
        }
        
        writer.flush()?;
        
        if i + 1 < count {
            if !cli.line {
                writeln!(writer)?;
            }
            thread::sleep(Duration::from_secs_f64(interval));
        }
    }
    
    Ok(())
}

fn run_loop_infinite(
    collector: &MemoryCollector,
    formatter: &Formatter,
    cli: &Cli,
    interval: f64,
) -> io::Result<()> {
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    
    loop {
        collector.clear_cache();
        
        let info = collector.collect(cli)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        
        if cli.line {
            formatter.format_line(&mut writer, &info, cli)?;
        } else {
            formatter.format_table(&mut writer, &info, cli)?;
        }
        
        writer.flush()?;
        
        if !cli.line {
            writeln!(writer)?;
        }
        
        thread::sleep(Duration::from_secs_f64(interval));
    }
}

fn run_count(
    collector: &MemoryCollector,
    formatter: &Formatter,
    cli: &Cli,
    count: usize,
) -> io::Result<()> {
    // 类似 run_loop_with_count，但间隔固定为 1 秒
    run_loop_with_count(collector, formatter, cli, 1.0, count)
}
```

#### 2.6 主入口 (`main.rs`)

```rust
// crates/free/src/main.rs

mod cli;
mod models;
mod collector;
mod formatter;
mod units;
mod runner;

use std::process;

fn main() {
    // 初始化 libproc
    libproc::init();
    
    // 解析命令行参数
    let cli = cli::parse();
    
    // 处理帮助和版本
    if cli.help {
        cli::print_help();
        return;
    }
    
    if cli.version {
        cli::print_version();
        return;
    }
    
    // 验证参数
    if let Err(e) = cli::validate(&cli) {
        eprintln!("free: {}", e);
        process::exit(1);
    }
    
    // 执行命令
    if let Err(e) = runner::run(&cli) {
        eprintln!("free: {}", e);
        process::exit(1);
    }
}
```

## V2 API 扩展需求

为了支持 `free` 命令，需要在 libproc V2 API 中新增以下功能：

### 1. 系统信息模块 (`libproc/src/v2/sysinfo.rs`)

```rust
/// 系统信息源
pub struct SysInfo {
    meminfo_cache: Arc<Mutex<Option<MemInfoData>>>,
}

/// 内存信息数据
pub struct MemInfoData {
    // 所有 /proc/meminfo 字段
}
```

### 2. 系统级 Item Trait

```rust
/// 系统级 Item（区别于进程级 Item）
pub trait SysItem {
    type Value;
    fn extract(sysinfo: &SysInfo) -> Result<Self::Value>;
}
```

### 3. 系统内存 Items (`libproc/src/v2/items/system.rs`)

- `MemTotal` - 总内存
- `MemFree` - 空闲内存
- `MemAvailable` - 可用内存
- `Buffers` - 缓冲区
- `Cached` - 缓存
- `SwapTotal` - 交换空间总量
- `SwapFree` - 交换空间空闲
- ... 等等

## 数据流

```
用户输入 → CLI 解析 → Runner
                         ↓
                    Collector (使用 V2 SysInfo)
                         ↓
                    MemoryInfo (数据模型)
                         ↓
                    Formatter (使用 UnitConverter)
                         ↓
                    标准输出
```

## 优势

1. **类型安全**: 使用 V2 API 的类型系统，编译时捕获错误
2. **缓存优化**: 利用 V2 API 的缓存机制，循环模式下性能更好
3. **模块化**: 清晰的职责分离，易于测试
4. **可扩展**: 易于添加新的显示模式或统计信息
5. **一致性**: 与其他使用 V2 API 的工具保持一致的架构

## 测试策略

1. **单元测试**:
   - `collector.rs`: 测试内存统计计算逻辑
   - `formatter.rs`: 测试各种格式化输出
   - `units.rs`: 测试单位转换

2. **集成测试**:
   - 测试完整的命令执行流程
   - 对比原生 procps-ng 的输出

3. **性能测试**:
   - 测试缓存效果
   - 循环模式性能

## 实现计划

1. **阶段 1**: V2 API 扩展
   - 实现 `SysInfo` 和 `MemInfoData`
   - 实现系统内存 Items
   - 添加测试

2. **阶段 2**: free 核心模块
   - 实现数据模型 (`models.rs`)
   - 实现收集器 (`collector.rs`)
   - 添加单元测试

3. **阶段 3**: 格式化和单位
   - 实现格式化器 (`formatter.rs`)
   - 实现单位转换器 (`units.rs`)
   - 添加格式化测试

4. **阶段 4**: 执行器和集成
   - 实现执行器 (`runner.rs`)
   - 更新主入口 (`main.rs`)
   - 集成测试

5. **阶段 5**: 验证和优化
   - 与原生 procps-ng 对比测试
   - 性能优化
   - 文档完善

## 兼容性考虑

- 保持与原生 procps-ng free 命令的输出格式完全一致
- 支持所有原有的命令行选项
- 错误消息格式保持一致
- 数值计算算法与原生实现一致

## 性能目标

- 单次执行: < 5ms
- 循环模式（带缓存）: < 1ms per iteration
- 内存占用: < 5MB

## 文档

- API 文档（rustdoc）
- 使用示例
- 架构说明（本文档）
- 迁移指南（从旧实现）