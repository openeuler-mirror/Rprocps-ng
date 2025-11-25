# libproc V2 迁移指南

## 概述

libproc 已完成从 V1 到 V2 的重大升级。V2 版本现已成为正式实现，V1 API 已被完全移除。本文档提供了各工具迁移到新 API 的详细指南。

## 主要变更

### 1. 模块结构变更

**之前 (V1 + V2 共存):**
```rust
// V1 API (已删除)
use libproc::{init, hz, pagesize};
use libproc::procfs::{read_stat_for, TaskId};
use libproc::sysinfo::{read_uptime, read_meminfo};

// V2 API (在 v2 模块下)
use libproc::v2::{ProcInfo, SysInfo};
use libproc::v2::items::*;
```

**现在 (仅 V2，已提升到根级别):**
```rust
// 新的统一 API
use libproc::{ProcInfo, SysInfo};
use libproc::items::*;
```

### 2. API 变更总结

| 功能 | V1 API (已删除) | V2 API (现在) |
|------|----------------|---------------|
| 进程信息 | `PidsInfo`, `PidsStack` | `ProcInfo`, `Process` |
| 系统信息 | `read_meminfo()`, `read_uptime()` | `SysInfo::new().meminfo()` |
| 字段访问 | `stack.get(PidItem::Pid)` | `process.get::<Pid>()` |
| 进程遍历 | `pids_get(info, FetchType::Next)` | `info.processes()` |

## 工具迁移计划

### ✅ 已完成迁移的工具

#### 1. free
- **状态**: 已完全迁移到 V2
- **文件**: `crates/free/src/collector.rs`
- **使用的 API**:
  - `libproc::SysInfo`
  - `libproc::MemInfoData`
- **无需额外操作**

#### 2. pidof
- **状态**: 已完全迁移到 V2
- **文件**: `crates/pidof/src/finder.rs`, `crates/pidof/src/matcher.rs`
- **使用的 API**:
  - `libproc::ProcInfo`
  - `libproc::Process`
  - `libproc::items::*`
- **无需额外操作**

#### 3. uptime
- **状态**: 使用 V1 API，但 V1 已删除
- **文件**: `crates/uptime/src/data.rs`
- **当前问题**: 依赖已删除的 V1 函数
- **需要迁移**: ⚠️ **高优先级**

#### 4. pwdx
- **状态**: 不依赖 libproc 的进程 API
- **文件**: `crates/pwdx/src/query.rs`
- **说明**: 直接读取 `/proc/[pid]/cwd`，无需迁移

### ⚠️ 需要迁移的工具

#### 1. ps (高优先级)
- **状态**: 完全依赖 V1 API
- **影响文件**:
  - `crates/ps/src/global/mod.rs`
  - `crates/ps/src/select/mod.rs`
  - `crates/ps/src/display/*.rs`
- **当前使用的 V1 API**:
  ```rust
  use libproc::{FetchType, PidsInfo, PidsStack, ThreadsInfo, PidItem};
  ```
- **迁移复杂度**: 高
- **预计工作量**: 2-3天

**迁移步骤**:

1. **替换核心数据结构**
   ```rust
   // 之前
   let mut info = libproc::pids_new(&items[..]);
   loop {
       let st = libproc::pids_get(&mut info, FetchType::Next);
       // ...
   }
   
   // 之后
   let info = ProcInfo::new();
   for process in info.processes()? {
       // ...
   }
   ```

2. **替换字段访问**
   ```rust
   // 之前
   let pid = stack.pid;
   let comm = stack.comm.unwrap_or_default();
   
   // 之后
   let pid = process.pid();
   let comm = process.get::<Comm>()?;
   ```

3. **替换线程遍历**
   ```rust
   // 之前
   let tids = libproc::list_task_tids(pid)?;
   let tst = libproc::thread_stack_for(pid, tid, &items)?;
   
   // 之后
   let thread_ids = process.get::<ThreadIds>()?;
   // 或使用 ProcInfo 获取线程信息
   ```

#### 2. uptime (中优先级)
- **状态**: 使用已删除的 V1 函数
- **影响文件**:
  - `crates/uptime/src/data.rs`
- **当前使用的 V1 API**:
  ```rust
  libproc::read_uptime()
  libproc::users()
  libproc::read_loadavg()
  libproc::read_container_uptime()
  libproc::read_btime()
  ```
- **迁移复杂度**: 低
- **预计工作量**: 半天

**迁移方案**:

由于 V2 目前主要关注进程信息，uptime 需要的系统级函数需要重新实现或保留。

**选项 A: 在 libproc 中添加系统信息 API**
```rust
// 在 libproc/src/sysinfo.rs 中添加
impl SysInfo {
    pub fn uptime(&self) -> Result<UptimeData> { ... }
    pub fn loadavg(&self) -> Result<LoadAvg> { ... }
    pub fn boot_time(&self) -> Result<u64> { ... }
    pub fn users(&self) -> Result<u32> { ... }
}
```

**选项 B: 在 uptime 中直接读取 /proc 文件**
```rust
// 在 crates/uptime/src/data.rs 中
fn read_uptime() -> io::Result<f64> {
    let content = fs::read_to_string("/proc/uptime")?;
    // 解析...
}
```

**推荐**: 选项 A，保持 API 一致性

#### 3. local (低优先级)
- **状态**: 仅使用 V1 的错误类型
- **影响文件**:
  - `crates/local/src/fs.rs`
  - `crates/local/src/parse.rs`
- **当前使用的 V1 API**:
  ```rust
  use libproc::errors::{Error, Result};
  ```
- **迁移复杂度**: 极低
- **预计工作量**: 10分钟

**迁移步骤**:
```rust
// 之前
use libproc::errors::{Error, Result};

// 之后
use libproc::{Error, Result};
```

## 迁移优先级

### 立即需要 (阻塞编译)
1. **uptime** - 使用已删除的函数，需要立即修复
2. **local** - 简单的导入路径更新

### 高优先级 (核心功能)
3. **ps** - 最复杂的工具，需要完整重写进程遍历逻辑

### 已完成
- ✅ free
- ✅ pidof
- ✅ pwdx (无需迁移)

## V2 API 优势

### 1. 类型安全
```rust
// V1: 运行时错误
let pid: String = stack.get(PidItem::Pid)?; // 编译通过，运行时panic

// V2: 编译时错误
let pid: String = process.get::<Pid>()?; // 编译失败，类型不匹配
```

### 2. 性能提升
- **懒加载**: 只在需要时读取数据
- **智能缓存**: 缓存加速高达 118倍
- **零成本抽象**: Item 类型无运行时开销

### 3. 更好的 API 设计
```rust
// V1: 紧耦合
let mut info = pids_new(&items);
loop {
    let stack = pids_get(&mut info, FetchType::Next);
    // ...
}

// V2: 解耦、符合 Rust 习惯
let info = ProcInfo::new();
for process in info.processes()? {
    // ...
}
```

## 迁移检查清单

### 对于每个工具:

- [ ] 识别所有 V1 API 使用
- [ ] 规划 V2 API 替代方案
- [ ] 更新导入语句
- [ ] 重写核心逻辑
- [ ] 更新测试
- [ ] 验证功能正确性
- [ ] 性能测试
- [ ] 更新文档

## 获取帮助

- **API 文档**: 查看 `crates/libproc/src/lib.rs` 中的文档注释
- **示例代码**: 参考 `crates/libproc/examples/` 目录
- **已迁移工具**: 参考 `free` 和 `pidof` 的实现

## 时间表

| 工具 | 优先级 | 预计工作量 | 目标完成时间 |
|------|--------|-----------|-------------|
| local | 高 | 10分钟 | 立即 |
| uptime | 高 | 半天 | 1天内 |
| ps | 中 | 2-3天 | 1周内 |

## 总结

libproc V2 提供了更安全、更快速、更符合 Rust 习惯的 API。虽然迁移需要一些工作，但长期来看将大大提升代码质量和维护性。

优先完成 `uptime` 和 `local` 的迁移以恢复编译，然后逐步迁移 `ps` 工具。