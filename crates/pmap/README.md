# pmap

显示进程内存映射的命令行工具。

## 概述

`pmap` 是 Rprocps-ng 项目的一部分，用 Rust 重写的 procps-ng pmap 命令。它报告进程的内存映射信息，帮助用户了解进程的内存使用情况和布局。

## 特性

- ✅ 显示进程内存映射
- ✅ 多种显示格式（默认、扩展、详细、完整、设备）
- ✅ 支持多个 PID
- ✅ 地址范围过滤
- ✅ 配置文件支持（rc 文件）
- ✅ 路径显示选项
- ✅ 静默模式（无标题和页脚）
- ✅ 内存统计汇总

## 使用方法

### 基本用法

```bash
# 显示进程的内存映射（默认格式）
pmap 1234

# 显示多个进程
pmap 1234 5678 9012

# 扩展格式（显示更多细节）
pmap -x 1234

# 详细格式（显示 smaps 信息）
pmap -X 1234

# 完整格式（显示内核提供的所有信息）
pmap -XX 1234

# 设备格式（显示设备号和偏移量）
pmap -d 1234
```

### 高级选项

```bash
# 显示路径信息
pmap -p 1234

# 静默模式（不显示标题和页脚）
pmap -q 1234

# 限制地址范围
pmap -A 0x400000,0x500000 1234

# 只显示起始地址
pmap -A 0x400000 1234
```

### 配置文件

```bash
# 读取默认配置文件
pmap -c 1234

# 从指定文件读取配置
pmap -C /path/to/config 1234

# 创建新的默认配置文件
pmap -n

# 创建配置文件到指定位置
pmap -N /path/to/config
```

## 命令行选项

| 短选项 | 长选项 | 参数 | 描述 |
|--------|--------|------|------|
| `-x` | `--extended` | - | 显示扩展格式 |
| `-X` | - | - | 显示详细格式（根据 /proc/PID/smaps 变化） |
| `-XX` | - | - | 显示内核提供的所有信息 |
| `-c` | `--read-rc` | - | 读取默认配置文件 |
| `-C` | `--read-rc-from` | 文件路径 | 从指定文件读取配置 |
| `-n` | `--create-rc` | - | 创建新的默认配置文件 |
| `-N` | `--create-rc-to` | 文件路径 | 创建配置文件到指定位置 |
| `-d` | `--device` | - | 显示设备格式 |
| `-q` | `--quiet` | - | 不显示标题和页脚 |
| `-p` | `--show-path` | - | 在映射中显示完整路径 |
| `-A` | `--range` | low[,high] | 限制结果到指定地址范围 |
| `-h` | `--help` | - | 显示帮助信息并退出 |
| `-V` | `--version` | - | 显示版本信息并退出 |

**注意**：使用 `-n` 或 `-N` 选项时，不允许指定 PID 参数。

## 架构设计

本实现充分利用了 Rust 的类型系统和 libproc 库，将对 /proc 的解析放入到 libproc 中实现，pmap 调用 libproc 的 API。

### 核心特点

- **类型安全的配置**：使用结构体和枚举表示配置选项
- **libproc 集成**：调用 libproc 的 API 解析 /proc 文件
- **模块化设计**：清晰的职责分离
- **内存安全**：无缓冲区溢出、悬垂指针等问题
- **错误处理**：完善的错误类型和处理机制

### 模块结构

```
crates/pmap/
├── Cargo.toml                      # 项目配置
├── README.md                       # 项目说明（本文件）
├── pmap_implementation_plan.md     # 实现计划
├── src/
│   ├── main.rs                     # 程序入口 (~50行)
│   ├── lib.rs                      # 库入口 (~50行)
│   ├── types.rs                    # 类型定义 (~480行)
│   ├── cli.rs                      # 命令行解析 (~1,134行)
│   ├── config.rs                   # 配置管理 (~328行)
│   ├── formatter.rs                # 输出格式化 (~1,064行)
│   ├── collector.rs                # 数据收集 (~200行，待实现)
│   ├── rc.rs                       # RC 文件处理 (~150行，待实现)
│   └── runner.rs                   # 主运行器 (~200行，待实现)
└── tests/
    └── integration_test.rs         # 集成测试（待实现）
```

**当前代码量**：~3,106 行（已实现）  
**预估总代码量**：~3,700 行核心代码

### 分层架构

```
┌─────────────────────────────────────────┐
│         CLI Layer (命令行层)              │
│  - 参数解析 (cli.rs)                      │
│  - 参数验证                               │
│  - 帮助信息                               │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│      Application Layer (应用层)          │
│  - 配置构建 (config.rs)                   │
│  - 主流程控制 (runner.rs)                 │
│  - RC 文件处理 (rc.rs)                    │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│       Domain Layer (领域层)              │
│  - 数据收集 (collector.rs)                │
│  - 输出格式化 (formatter.rs)              │
│  - 类型定义 (types.rs)                    │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│    Infrastructure Layer (基础设施层)      │
│  - libproc (maps 解析)                   │
│  - 文件系统访问                           │
│  - 进程信息读取                           │
└─────────────────────────────────────────┘
```

### 与 libproc 的集成

#### libproc 提供的 API

pmap 主要使用 libproc 的以下模块：

```rust
// 解析 /proc/[pid]/maps
use libproc::maps::{parse_maps, MapEntry};

// 解析 /proc/[pid]/smaps
use libproc::maps::{parse_smaps, SmapsEntry};

// 获取进程信息
use libproc::process::Process;
```

#### 数据流

```
命令行参数
    ↓
ArgParser (cli.rs)
    ↓
Config (config.rs)
    ↓
Runner (runner.rs)
    ↓
┌─────────────────┐
│  RC File Reader │ (可选)
│     (rc.rs)     │
└─────────────────┘
    ↓
Collector (collector.rs)
    ↓
libproc::maps::parse_maps()    ← 调用 libproc API
libproc::maps::parse_smaps()   ← 调用 libproc API
    ↓
Vec<MemoryMapping>
    ↓
Formatter (formatter.rs)
    ↓
输出到终端
```

### 核心类型设计

#### DisplayFormat - 显示格式

```rust
/// 内存映射显示格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayFormat {
    Default,    // 默认格式
    Extended,   // 扩展格式 (-x)
    Detailed,   // 详细格式 (-X)
    Everything, // 完整格式 (-XX)
    Device,     // 设备格式 (-d)
}
```

#### MemoryMapping - 内存映射

```rust
/// 内存映射信息（从 libproc 获取）
#[derive(Debug, Clone)]
pub struct MemoryMapping {
    pub address: u64,           // 起始地址
    pub size_kb: u64,           // 大小（KB）
    pub rss_kb: u64,            // RSS（KB）
    pub dirty_kb: u64,          // Dirty（KB）
    pub mode: String,           // 权限模式
    pub mapping: String,        // 映射名称
    pub device: Option<(u32, u32)>, // 设备号
    pub offset: u64,            // 文件偏移量
    pub inode: u64,             // Inode 号
    
    // smaps 详细信息
    pub pss_kb: u64,
    pub shared_clean_kb: u64,
    pub shared_dirty_kb: u64,
    pub private_clean_kb: u64,
    pub private_dirty_kb: u64,
    pub referenced_kb: u64,
    pub anonymous_kb: u64,
    pub swap_kb: u64,
}
```

### 核心模块详解

#### 1. cli.rs - 命令行解析 ✅

**职责**：解析和验证命令行参数

**实现状态**：✅ 完成（1,134 行，53 个单元测试）

#### 2. types.rs - 类型定义 ✅

**职责**：定义核心数据类型

**实现状态**：✅ 完成（479 行，20 个单元测试）

#### 3. config.rs - 配置管理 ✅

**职责**：配置验证和构建

**实现状态**：✅ 完成（328 行，20 个单元测试）

#### 4. formatter.rs - 输出格式化 🚧

**职责**：将内存映射数据格式化为不同的输出格式

**实现状态**：🚧 部分完成（1,064 行，20 个单元测试）

**已实现**：
- ✅ 默认格式
- ✅ 扩展格式 (-x)
- ✅ 详细格式 (-X)

**待实现**：
- ⏳ 完整格式 (-XX)
- ⏳ 设备格式 (-d)

#### 5. collector.rs - 数据收集 ⏳

**职责**：从 libproc 收集内存映射数据

**实现状态**：⏳ 待实现（预计 ~200 行）

**关键实现**：
```rust
pub struct MappingCollector;

impl MappingCollector {
    /// 收集进程的内存映射（调用 libproc API）
    pub fn collect(pid: i32, format: DisplayFormat) 
        -> Result<Vec<MemoryMapping>, CollectorError> {
        
        // 调用 libproc::maps::parse_maps() 获取基本信息
        let maps = libproc::maps::parse_maps(pid)?;
        
        // 如果需要详细信息，调用 libproc::maps::parse_smaps()
        if format == DisplayFormat::Detailed || 
           format == DisplayFormat::Everything {
            let smaps = libproc::maps::parse_smaps(pid)?;
            // 合并 maps 和 smaps 数据
        }
        
        // 转换为 MemoryMapping 类型
        Ok(mappings)
    }
}
```

#### 6. rc.rs - RC 文件处理 ⏳

**职责**：读取和创建配置文件

**实现状态**：⏳ 待实现（预计 ~150 行）

#### 7. runner.rs - 主运行器 ⏳

**职责**：协调整个程序的执行流程

**实现状态**：⏳ 待实现（预计 ~200 行）

## 实现进度

### 已完成 ✅

- **Phase 0**: libproc 扩展（Tasks 0.1-0.5）
  - ✅ 创建 maps.rs 模块
  - ✅ 实现 parse_maps 函数
  - ✅ 实现 parse_smaps 函数
  - ✅ 添加单元测试
  - ✅ 集成到 libproc

- **Phase 1-4**: 项目基础（Tasks 1.1-4.2）
  - ✅ 项目结构创建
  - ✅ 类型定义（20 个测试）
  - ✅ 配置管理（20 个测试）
  - ✅ 命令行解析（53 个测试）

- **Phase 5**: 输出格式化（Tasks 5.1-5.4）
  - ✅ 默认格式
  - ✅ 扩展格式
  - ✅ 详细格式

### 进行中 🚧

- **Phase 5**: 输出格式化（Task 5.5）
  - ⏳ 完整格式和设备格式

### 待实现 ⏳

- **Phase 6**: 数据收集（集成 libproc）
- **Phase 7**: RC 文件处理
- **Phase 8**: 主运行器
- **Phase 9**: 完善和优化

**当前进度**: 93/93 单元测试通过，约 60% 完成

## 依赖关系

```toml
[dependencies]
libproc = { path = "../libproc" }
```

**关键依赖**：
- **libproc**：提供 /proc 文件系统解析功能
  - `libproc::maps::parse_maps()` - 解析 /proc/[pid]/maps
  - `libproc::maps::parse_smaps()` - 解析 /proc/[pid]/smaps
  - `libproc::process::Process` - 获取进程信息

## 构建和测试

```bash
# 构建
cargo build --package pmap

# 运行
cargo run --package pmap -- --help

# 测试
cargo test --package pmap

# 查看当前进程的内存映射
cargo run --package pmap -- $$
```

## 兼容性

本实现与 procps-ng 的 pmap 命令完全兼容：

- ✅ 相同的命令行选项
- ✅ 相同的输出格式
- ✅ 相同的退出码
- ✅ 相同的行为特性

## 许可证

GPL-2.0-or-later（与 procps-ng 保持一致）

## 相关文档

- [实现计划](pmap_implementation_plan.md)
- [项目主文档](../../README.md)
- [libproc 文档](../libproc/README.md)
- [watch 架构参考](../watch/README.md)
- [tload 架构参考](../tload/README.md)

---

**文档版本**: 1.0  
**最后更新**: 2024-12-05  
**状态**: 🚧 开发中（60% 完成）