# free 命令 V2 实现计划

## 概述

本文档提供 `free` 命令基于 libproc V2 API 重构的详细实现计划，包括任务分解、优先级、时间估算和验收标准。

## 总体目标

将 `free` 命令从当前的直接 procfs 访问方式迁移到 libproc V2 API，实现：
- 类型安全的内存信息访问
- 利用 V2 API 的缓存机制提升性能
- 模块化、可测试的代码结构
- 与原生 procps-ng 完全兼容的输出

## 实施阶段

### 阶段 1: V2 API 扩展 - 系统信息支持

**目标**: 在 libproc V2 API 中添加系统级信息支持

#### 任务 1.1: 创建 SysInfo 核心结构
- **文件**: `crates/libproc/src/v2/sysinfo.rs`
- **工作量**: 4 小时
- **优先级**: P0（阻塞）

**实现内容**:
```rust
// 1. 定义 SysInfo 结构
pub struct SysInfo {
    meminfo_cache: Arc<Mutex<Option<MemInfoData>>>,
}

// 2. 实现基本方法
impl SysInfo {
    pub fn new() -> Self
    pub fn meminfo(&self) -> Result<MemInfoData>
    pub fn clear_cache(&self)
}

// 3. 定义 MemInfoData
#[derive(Clone, Debug)]
pub struct MemInfoData {
    // 所有必需的字段
}
```

**验收标准**:
- [ ] `SysInfo::new()` 可以成功创建实例
- [ ] `meminfo()` 可以正确解析 `/proc/meminfo`
- [ ] 缓存机制正常工作（第二次调用使用缓存）
- [ ] `clear_cache()` 可以清除缓存
- [ ] 通过所有单元测试

#### 任务 1.2: 实现 MemInfoData 解析
- **文件**: `crates/libproc/src/v2/sysinfo.rs`
- **工作量**: 3 小时
- **优先级**: P0

**实现内容**:
```rust
impl MemInfoData {
    // 从 /proc/meminfo 解析
    pub(crate) fn parse() -> Result<Self>
    
    // 复用现有的 procfs::meminfo 模块
    fn from_meminfo(mi: &crate::procfs::meminfo::MemInfo) -> Self
}
```

**验收标准**:
- [ ] 正确解析所有必需的 meminfo 字段
- [ ] 处理缺失字段（旧内核兼容性）
- [ ] 错误处理完善
- [ ] 通过解析测试

#### 任务 1.3: 定义 SysItem Trait
- **文件**: `crates/libproc/src/v2/item.rs`
- **工作量**: 2 小时
- **优先级**: P0

**实现内容**:
```rust
/// 系统级 Item（区别于进程级 Item）
pub trait SysItem {
    type Value;
    fn extract(sysinfo: &SysInfo) -> Result<Self::Value>;
}
```

**验收标准**:
- [ ] Trait 定义清晰
- [ ] 与现有 Item trait 协调一致
- [ ] 文档完善

#### 任务 1.4: 实现系统内存 Items
- **文件**: `crates/libproc/src/v2/items/system.rs`
- **工作量**: 4 小时
- **优先级**: P0

**实现内容**:
```rust
// 实现所有必需的系统内存 Items
pub struct MemTotal;
pub struct MemFree;
pub struct MemAvailable;
pub struct Buffers;
pub struct Cached;
pub struct SReclaimable;
pub struct Shmem;
pub struct SwapTotal;
pub struct SwapFree;
pub struct SwapCached;
pub struct CommitLimit;
pub struct CommittedAS;
pub struct HighTotal;
pub struct HighFree;
pub struct LowTotal;
pub struct LowFree;

// 每个都实现 SysItem trait
```

**验收标准**:
- [ ] 所有 Items 正确实现 SysItem trait
- [ ] 每个 Item 有对应的单元测试
- [ ] 文档说明每个 Item 的含义和单位
- [ ] 通过所有测试

#### 任务 1.5: 更新 V2 模块导出
- **文件**: `crates/libproc/src/v2/mod.rs`
- **工作量**: 1 小时
- **优先级**: P1

**实现内容**:
```rust
// 导出新的系统信息模块
pub mod sysinfo;
pub use sysinfo::{SysInfo, MemInfoData};

// 导出系统 Items
pub use items::system::*;
```

**验收标准**:
- [ ] 公共 API 正确导出
- [ ] 文档更新
- [ ] 示例代码可以编译

#### 任务 1.6: 编写 V2 系统信息示例
- **文件**: `crates/libproc/examples/v2_sysinfo.rs`
- **工作量**: 2 小时
- **优先级**: P2

**实现内容**:
```rust
// 展示如何使用 SysInfo 和系统 Items
fn main() {
    let sysinfo = SysInfo::new();
    let meminfo = sysinfo.meminfo().unwrap();
    println!("Total Memory: {} KiB", meminfo.mem_total);
    // ...
}
```

**验收标准**:
- [ ] 示例可以运行
- [ ] 展示主要功能
- [ ] 代码注释清晰

**阶段 1 总工作量**: 16 小时
**阶段 1 里程碑**: V2 API 支持系统级内存信息查询

---

### 阶段 2: free 核心数据模型

**目标**: 实现 free 命令的数据模型和收集器

#### 任务 2.1: 定义数据模型
- **文件**: `crates/free/src/models.rs`
- **工作量**: 2 小时
- **优先级**: P0

**实现内容**:
```rust
pub struct MemoryStats { ... }
pub struct LowHighStats { ... }
pub struct CommitStats { ... }
pub struct WideStats { ... }
pub struct MemoryInfo { ... }
```

**验收标准**:
- [ ] 所有数据结构定义完整
- [ ] 实现必要的 trait (Clone, Debug)
- [ ] 文档说明每个字段的含义

#### 任务 2.2: 实现 MemoryCollector
- **文件**: `crates/free/src/collector.rs`
- **工作量**: 6 小时
- **优先级**: P0

**实现内容**:
```rust
pub struct MemoryCollector {
    sysinfo: SysInfo,
}

impl MemoryCollector {
    pub fn new() -> Self
    pub fn collect(&self, cli: &Cli) -> Result<MemoryInfo>
    fn compute_memory_stats(&self, meminfo: &MemInfoData) -> MemoryStats
    fn compute_lowhigh_stats(&self, meminfo: &MemInfoData) -> LowHighStats
    fn compute_commit_stats(&self, meminfo: &MemInfoData) -> CommitStats
    fn compute_wide_stats(&self, meminfo: &MemInfoData) -> WideStats
    pub fn clear_cache(&self)
}
```

**验收标准**:
- [ ] 内存统计计算与 procps-ng 算法一致
- [ ] 正确处理 MemAvailable 缺失的情况（旧内核）
- [ ] Low/High 内存计算正确
- [ ] 所有计算方法有单元测试
- [ ] 边界情况处理（如内存为 0）

#### 任务 2.3: 编写 Collector 单元测试
- **文件**: `crates/free/src/collector.rs` (tests 模块)
- **工作量**: 4 小时
- **优先级**: P0

**测试用例**:
```rust
#[test]
fn test_compute_memory_stats_with_available()
#[test]
fn test_compute_memory_stats_without_available()
#[test]
fn test_compute_lowhigh_stats()
#[test]
fn test_compute_commit_stats()
#[test]
fn test_compute_wide_stats()
#[test]
fn test_cache_behavior()
```

**验收标准**:
- [ ] 所有测试通过
- [ ] 测试覆盖率 > 90%
- [ ] 包含边界情况测试

**阶段 2 总工作量**: 12 小时
**阶段 2 里程碑**: 数据收集和计算逻辑完成

---

### 阶段 3: 格式化和单位转换

**目标**: 实现输出格式化和单位转换

#### 任务 3.1: 实现 UnitConverter
- **文件**: `crates/free/src/units.rs`
- **工作量**: 4 小时
- **优先级**: P0

**实现内容**:
```rust
pub enum Unit { ... }

pub struct UnitConverter {
    unit: Option<Unit>,
    human_readable: bool,
    si: bool,
}

impl UnitConverter {
    pub fn from_cli(cli: &Cli) -> Self
    pub fn convert(&self, value_kib: u64) -> String
    fn scale(&self, value_kib: u64, unit: Unit) -> u64
    fn humanize(&self, value_kib: u64) -> String
}
```

**验收标准**:
- [ ] 所有单位转换正确
- [ ] 人类可读格式与 procps-ng 一致
- [ ] SI 和二进制单位都支持
- [ ] 单元测试覆盖所有单位

#### 任务 3.2: 实现 Formatter
- **文件**: `crates/free/src/formatter.rs`
- **工作量**: 6 小时
- **优先级**: P0

**实现内容**:
```rust
pub struct Formatter {
    converter: UnitConverter,
}

impl Formatter {
    pub fn new(cli: &Cli) -> Self
    pub fn format_table<W: Write>(...) -> io::Result<()>
    pub fn format_line<W: Write>(...) -> io::Result<()>
    fn print_header<W: Write>(...) -> io::Result<()>
    fn print_memory_row<W: Write>(...) -> io::Result<()>
    fn print_lowhigh_rows<W: Write>(...) -> io::Result<()>
    fn print_swap_row<W: Write>(...) -> io::Result<()>
    fn print_commit_row<W: Write>(...) -> io::Result<()>
    fn print_total_row<W: Write>(...) -> io::Result<()>
}
```

**验收标准**:
- [ ] 表格输出格式与 procps-ng 完全一致
- [ ] 单行输出格式正确
- [ ] Wide 模式正确显示
- [ ] 列对齐正确
- [ ] 所有格式化方法有测试

#### 任务 3.3: 编写格式化测试
- **文件**: `crates/free/src/formatter.rs` (tests 模块)
- **工作量**: 4 小时
- **优先级**: P0

**测试用例**:
```rust
#[test]
fn test_format_table_default()
#[test]
fn test_format_table_human_readable()
#[test]
fn test_format_table_wide()
#[test]
fn test_format_table_with_lowhigh()
#[test]
fn test_format_table_with_commit()
#[test]
fn test_format_table_with_total()
#[test]
fn test_format_line()
```

**验收标准**:
- [ ] 所有测试通过
- [ ] 输出与预期完全匹配
- [ ] 包含各种选项组合的测试

**阶段 3 总工作量**: 14 小时
**阶段 3 里程碑**: 格式化和单位转换完成

---

### 阶段 4: 执行器和主入口

**目标**: 实现命令执行逻辑和主入口

#### 任务 4.1: 实现 Runner
- **文件**: `crates/free/src/runner.rs`
- **工作量**: 5 小时
- **优先级**: P0

**实现内容**:
```rust
pub fn run(cli: &Cli) -> io::Result<()>
fn run_once(...) -> io::Result<()>
fn run_loop_with_count(...) -> io::Result<()>
fn run_loop_infinite(...) -> io::Result<()>
fn run_count(...) -> io::Result<()>
```

**验收标准**:
- [ ] 单次执行模式正常
- [ ] 循环模式（带间隔）正常
- [ ] 计数模式正常
- [ ] 循环+计数组合正常
- [ ] 缓存清除时机正确
- [ ] 错误处理完善

#### 任务 4.2: 更新 CLI 模块
- **文件**: `crates/free/src/cli.rs`
- **工作量**: 2 小时
- **优先级**: P1

**实现内容**:
```rust
// 添加参数验证
pub fn validate(cli: &Cli) -> Result<(), String>

// 保持现有的帮助和版本输出
```

**验收标准**:
- [ ] 参数验证逻辑完整
- [ ] 错误消息与 procps-ng 一致
- [ ] 帮助信息正确

#### 任务 4.3: 重构 main.rs
- **文件**: `crates/free/src/main.rs`
- **工作量**: 2 小时
- **优先级**: P0

**实现内容**:
```rust
mod cli;
mod models;
mod collector;
mod formatter;
mod units;
mod runner;

fn main() {
    libproc::init();
    let cli = cli::parse();
    // ... 处理帮助、版本、验证
    runner::run(&cli).unwrap_or_else(|e| {
        eprintln!("free: {}", e);
        process::exit(1);
    });
}
```

**验收标准**:
- [ ] 模块组织清晰
- [ ] 错误处理完善
- [ ] 退出码正确

#### 任务 4.4: 删除旧代码
- **文件**: `crates/free/src/format.rs`, `crates/free/src/runner.rs` (旧版本)
- **工作量**: 1 小时
- **优先级**: P2

**实现内容**:
- 删除不再使用的旧代码
- 确保没有遗留的依赖

**验收标准**:
- [ ] 旧代码完全移除
- [ ] 编译无警告
- [ ] 所有测试通过

**阶段 4 总工作量**: 10 小时
**阶段 4 里程碑**: 完整的命令执行流程

---

### 阶段 5: 集成测试和验证

**目标**: 确保与原生 procps-ng 完全兼容

#### 任务 5.1: 编写集成测试
- **文件**: `crates/free/tests/integration_test.rs`
- **工作量**: 6 小时
- **优先级**: P0

**测试用例**:
```rust
#[test]
fn test_default_output()
#[test]
fn test_human_readable_output()
#[test]
fn test_wide_output()
#[test]
fn test_lohi_output()
#[test]
fn test_committed_output()
#[test]
fn test_total_output()
#[test]
fn test_line_output()
#[test]
fn test_all_units()
#[test]
fn test_loop_mode()
#[test]
fn test_count_mode()
```

**验收标准**:
- [ ] 所有集成测试通过
- [ ] 输出与原生 free 命令一致
- [ ] 边界情况处理正确

#### 任务 5.2: 对比测试脚本
- **文件**: `scripts/test_free_compat.sh`
- **工作量**: 3 小时
- **优先级**: P1

**实现内容**:
```bash
#!/bin/bash
# 对比 Rust 版本和原生版本的输出

# 测试各种选项组合
test_option() {
    local opts="$1"
    echo "Testing: free $opts"
    
    native_output=$(free $opts)
    rust_output=$(./target/release/free $opts)
    
    # 对比输出（忽略微小的数值差异）
    # ...
}

test_option ""
test_option "-h"
test_option "-w"
test_option "-t"
# ...
```

**验收标准**:
- [ ] 脚本可以自动化测试
- [ ] 覆盖所有主要选项
- [ ] 输出差异报告清晰

#### 任务 5.3: 性能基准测试
- **文件**: `crates/free/benches/free_bench.rs`
- **工作量**: 3 小时
- **优先级**: P2

**实现内容**:
```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_single_run(c: &mut Criterion) {
    c.bench_function("free single run", |b| {
        b.iter(|| {
            // 执行一次 free
        });
    });
}

fn bench_loop_with_cache(c: &mut Criterion) {
    c.bench_function("free loop with cache", |b| {
        b.iter(|| {
            // 循环执行，测试缓存效果
        });
    });
}

criterion_group!(benches, bench_single_run, bench_loop_with_cache);
criterion_main!(benches);
```

**验收标准**:
- [ ] 单次执行 < 5ms
- [ ] 循环模式（带缓存）< 1ms
- [ ] 性能报告生成

#### 任务 5.4: 文档完善
- **文件**: 各模块的文档注释
- **工作量**: 4 小时
- **优先级**: P1

**实现内容**:
- 为所有公共 API 添加文档注释
- 添加使用示例
- 更新 README

**验收标准**:
- [ ] `cargo doc` 无警告
- [ ] 所有公共 API 有文档
- [ ] 示例代码可以运行

**阶段 5 总工作量**: 16 小时
**阶段 5 里程碑**: 完全验证和文档化

---

## 总体时间估算

| 阶段 | 工作量 | 依赖 |
|------|--------|------|
| 阶段 1: V2 API 扩展 | 16 小时 | 无 |
| 阶段 2: 核心数据模型 | 12 小时 | 阶段 1 |
| 阶段 3: 格式化和单位 | 14 小时 | 阶段 2 |
| 阶段 4: 执行器和主入口 | 10 小时 | 阶段 3 |
| 阶段 5: 集成测试和验证 | 16 小时 | 阶段 4 |
| **总计** | **68 小时** | |

**预计完成时间**: 约 2 周（按每天 4-5 小时工作量）

## 风险和缓解措施

### 风险 1: V2 API 设计不够通用
**影响**: 可能需要重新设计 SysInfo 接口
**概率**: 中
**缓解**: 
- 在阶段 1 完成后进行设计评审
- 参考其他系统信息工具的需求
- 预留接口扩展空间

### 风险 2: 输出格式与原生不完全一致
**影响**: 兼容性问题
**概率**: 中
**缓解**:
- 使用自动化对比测试
- 仔细研究 procps-ng 源码
- 逐个选项验证

### 风险 3: 性能不达标
**影响**: 用户体验下降
**概率**: 低
**缓解**:
- 利用 V2 API 的缓存机制
- 进行性能基准测试
- 必要时优化热点代码

### 风险 4: 旧内核兼容性问题
**影响**: 在旧系统上无法运行
**概率**: 低
**缓解**:
- 处理 MemAvailable 缺失的情况
- 测试多个内核版本
- 提供回退逻辑

## 验收标准

### 功能完整性
- [ ] 支持所有原生 free 命令的选项
- [ ] 输出格式与原生完全一致
- [ ] 错误处理与原生一致

### 代码质量
- [ ] 所有模块有单元测试
- [ ] 测试覆盖率 > 85%
- [ ] 无编译警告
- [ ] 通过 clippy 检查

### 性能
- [ ] 单次执行 < 5ms
- [ ] 循环模式（带缓存）< 1ms
- [ ] 内存占用 < 5MB

### 文档
- [ ] 所有公共 API 有文档
- [ ] 架构文档完整
- [ ] 有使用示例

### 兼容性
- [ ] 通过所有集成测试
- [ ] 与原生 free 输出一致
- [ ] 支持旧内核（无 MemAvailable）

## 后续优化

完成基本实现后，可以考虑以下优化：

1. **性能优化**
   - 优化字符串格式化
   - 减少内存分配
   - 并行处理（如果有多个数据源）

2. **功能增强**
   - 添加更多统计信息
   - 支持自定义输出格式
   - 添加 JSON 输出选项

3. **用户体验**
   - 彩色输出
   - 交互式模式
   - 图形化显示

4. **代码质量**
   - 增加更多边界测试
   - 性能回归测试
   - 模糊测试

## 参考资料

- [procps-ng free.c 源码](https://gitlab.com/procps-ng/procps/-/blob/master/src/free.c)
- [libproc V2 API 文档](../libproc/API_GUIDE.md)
- [架构设计文档](./ARCHITECTURE_V2.md)
- [Linux /proc/meminfo 文档](https://www.kernel.org/doc/Documentation/filesystems/proc.txt)