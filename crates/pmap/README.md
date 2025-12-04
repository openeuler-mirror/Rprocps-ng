# pmap

显示进程内存映射的命令行工具。

## 概述

`pmap` 是 Rprocps-ng 项目的一部分，用 Rust 重写的 procps-ng pmap 命令。它报告进程的内存映射信息，帮助用户了解进程的内存使用情况。

## 特性

- ✅ 显示进程内存映射
- ✅ 支持多种显示格式（默认、扩展、设备）
- ✅ 支持地址范围过滤
- ✅ 支持多个 PID
- ✅ 支持配置文件（rc）
- ✅ 类型安全的内存映射解析
- ✅ 高性能的 /proc 文件解析

## 使用方法

### 基本用法

```bash
# 显示进程的内存映射
pmap 1234

# 显示多个进程
pmap 1234 5678 9012

# 扩展格式（显示详细信息）
pmap -x 1234

# 更详细的格式（根据 /proc/PID/smaps）
pmap -X 1234

# 显示所有内核提供的信息
pmap -XX 1234
```

### 格式选项

```bash
# 设备格式
pmap -d 1234

# 显示路径
pmap -p 1234

# 静默模式（不显示头部和尾部）
pmap -q 1234
```

### 地址范围过滤

```bash
# 只显示指定范围的映射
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
| `-X` | - | - | 显示更详细的格式（根据 smaps） |
| `-XX` | - | - | 显示所有内核提供的信息 |
| `-c` | `--read-rc` | - | 读取默认配置文件 |
| `-C` | `--read-rc-from` | 文件 | 从指定文件读取配置 |
| `-n` | `--create-rc` | - | 创建新的默认配置文件 |
| `-N` | `--create-rc-to` | 文件 | 创建配置文件到指定位置 |
| `-d` | `--device` | - | 显示设备格式 |
| `-q` | `--quiet` | - | 不显示头部和尾部 |
| `-p` | `--show-path` | - | 在映射中显示完整路径 |
| `-A` | `--range` | 范围 | 限制结果到指定地址范围 |
| `-h` | `--help` | - | 显示帮助信息并退出 |
| `-V` | `--version` | - | 显示版本信息并退出 |

## 架构设计

本实现参考了 watch 和 tload 的架构设计，充分利用了 Rust 的类型系统和 libproc 库。

### 核心特点

- **类型安全的配置**：使用结构体和枚举表示配置选项
- **libproc 集成**：调用 libproc 的 API 解析 /proc 文件
- **模块化设计**：清晰的职责分离
- **错误处理**：完善的错误处理和传播
- **内存安全**：无缓冲区溢出、悬垂指针等问题

### 模块结构

```
crates/pmap/
├── Cargo.toml                      # 项目配置
├── README.md                       # 项目说明（本文件）
├── src/
│   ├── main.rs                     # 程序入口 (~50行)
│   ├── lib.rs                      # 库入口 (~100行)
│   ├── types.rs                    # 类型定义 (~200行)
│   ├── cli.rs                      # 命令行解析 (~200行)
│   ├── config.rs                   # 配置管理 (~150行)
│   ├── formatter.rs                # 输出格式化 (~400行)
│   ├── runner.rs                   # 主运行器 (~200行)
│   └── rc.rs                       # 配置文件处理 (~150行)
└── tests/
    └── integration_test.rs         # 集成测试
```

**预估代码量**：~1,450 行核心代码

### 分层架构

```
┌─────────────────────────────────────────┐
│         CLI Layer (命令行层)              │
│  - 参数解析                               │
│  - 参数验证                               │
│  - 帮助信息                               │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│      Application Layer (应用层)          │
│  - 配置构建                               │
│  - 主循环控制                             │
│  - 错误处理                               │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│       Domain Layer (领域层)              │
│  - 内存映射解析                           │
│  - 格式化输出                             │
│  - 地址范围过滤                           │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│    Infrastructure Layer (基础设施层)      │
│  - libproc API 调用                      │
│  - 配置文件读写                           │
│  - 系统信息读取                           │
└─────────────────────────────────────────┘
```

### 核心类型设计

#### Config - 配置结构

```rust
/// pmap 命令配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 进程 ID 列表
    pub pids: Vec<i32>,
    
    /// 显示格式
    pub format: DisplayFormat,
    
    /// 是否显示路径
    pub show_path: bool,
    
    /// 是否静默模式（不显示头部和尾部）
    pub quiet: bool,
    
    /// 地址范围过滤
    pub range: Option<AddressRange>,
    
    /// 配置文件选项
    pub rc_option: RcOption,
}
```

#### DisplayFormat - 显示格式

```rust
/// 显示格式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayFormat {
    /// 默认格式
    Default,
    
    /// 扩展格式 (-x)
    Extended,
    
    /// 详细格式 (-X, 基于 smaps)
    Detailed,
    
    /// 完整格式 (-XX)
    Everything,
    
    /// 设备格式 (-d)
    Device,
}
```

#### MemoryMapping - 内存映射

```rust
/// 内存映射信息
#[derive(Debug, Clone)]
pub struct MemoryMapping {
    /// 起始地址
    pub address_start: u64,
    
    /// 结束地址
    pub address_end: u64,
    
    /// 权限（rwxp）
    pub perms: String,
    
    /// 偏移量
    pub offset: u64,
    
    /// 设备号
    pub dev: String,
    
    /// inode
    pub inode: u64,
    
    /// 路径名
    pub pathname: String,
    
    /// 大小（KB）
    pub size: u64,
    
    /// RSS（KB，常驻内存）
    pub rss: Option<u64>,
    
    /// PSS（KB，按比例共享内存）
    pub pss: Option<u64>,
    
    /// 共享干净内存（KB）
    pub shared_clean: Option<u64>,
    
    /// 共享脏内存（KB）
    pub shared_dirty: Option<u64>,
    
    /// 私有干净内存（KB）
    pub private_clean: Option<u64>,
    
    /// 私有脏内存（KB）
    pub private_dirty: Option<u64>,
    
    /// 引用计数
    pub referenced: Option<u64>,
    
    /// 匿名内存（KB）
    pub anonymous: Option<u64>,
    
    /// 交换内存（KB）
    pub swap: Option<u64>,
}
```

### libproc API 设计

在 `crates/libproc/src/maps.rs` 中实现：

```rust
//! 进程内存映射解析
//!
//! 提供解析 /proc/[pid]/maps 和 /proc/[pid]/smaps 的功能

/// 内存映射条目
#[derive(Debug, Clone)]
pub struct MapEntry {
    pub address_start: u64,
    pub address_end: u64,
    pub perms: String,
    pub offset: u64,
    pub dev: String,
    pub inode: u64,
    pub pathname: String,
}

/// 详细内存映射信息
#[derive(Debug, Clone)]
pub struct SmapsEntry {
    pub map: MapEntry,
    pub size: u64,
    pub rss: u64,
    pub pss: u64,
    pub shared_clean: u64,
    pub shared_dirty: u64,
    pub private_clean: u64,
    pub private_dirty: u64,
    pub referenced: u64,
    pub anonymous: u64,
    pub swap: u64,
}

/// 读取进程的内存映射
pub fn read_maps(pid: i32) -> io::Result<Vec<MapEntry>>;

/// 读取进程的详细内存映射（smaps）
pub fn read_smaps(pid: i32) -> io::Result<Vec<SmapsEntry>>;
```

### 输出格式示例

```
# 默认格式
1234:   /usr/bin/bash
0000000000400000    884K r-x-- bash
0000000000600000      4K r---- bash
0000000000601000     36K rw--- bash
...
 total            12345K

# 扩展格式 (-x)
1234:   /usr/bin/bash
Address           Kbytes     RSS   Dirty Mode  Mapping
0000000000400000     884     884       0 r-x-- bash
0000000000600000       4       4       4 r---- bash
...
----------------  ------  ------  ------
total kB           12345   10234    5678

# 设备格式 (-d)
1234:   /usr/bin/bash
Address           Kbytes Mode  Offset           Device    Mapping
0000000000400000     884 r-x-- 0000000000000000 008:00001 bash
...
```

## 依赖关系

```toml
[dependencies]
libproc = { path = "../libproc" }
anyhow = "1.0"
```

## 实现计划

### Phase 1: libproc 扩展（2 天）
- 在 libproc 中实现 maps.rs 模块
- 实现 MapEntry 和 SmapsEntry 解析
- 编写单元测试

### Phase 2: 核心类型定义（0.5 天）
- 实现 Config、DisplayFormat 等类型
- 实现 AddressRange 和过滤逻辑
- 编写类型测试

### Phase 3: CLI 解析（1 天）
- 实现命令行参数解析
- 实现参数验证
- 实现帮助和版本信息

### Phase 4: 格式化输出（2 天）
- 实现各种显示格式
- 实现头部、内容、尾部格式化
- 实现总计计算

### Phase 5: 主运行器（1 天）
- 实现 PmapRunner
- 集成 libproc API
- 实现地址范围过滤

### Phase 6: 配置文件支持（1 天）
- 实现 RcManager
- 实现配置文件读写
- 实现配置文件格式

### Phase 7: 测试和优化（1.5 天）
- 编写集成测试
- 性能优化
- 兼容性测试

**预计总工时**: 9 天  
**核心代码量**: ~1,450 行（pmap）+ ~500 行（libproc 扩展）  
**测试代码量**: ~400 行

## 验收标准

✅ **功能完整性**
- 支持所有命令行选项
- 正确解析内存映射
- 支持所有显示格式

✅ **兼容性**
- 与 procps-ng 输出格式一致
- 支持所有 procps-ng 功能
- 正确的退出码

✅ **质量标准**
- 测试覆盖率 > 80%
- 无 clippy 警告
- 通过所有集成测试

## 开发状态

🚧 **规划中** - 当前处于架构设计阶段

## 许可证

GPL-2.0-or-later（与 procps-ng 保持一致）

---

**文档版本**: 1.0  
**最后更新**: 2025-12-04  
**状态**: ✅ 设计完成，待实现
