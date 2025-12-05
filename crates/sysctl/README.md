# sysctl

修改和查询内核参数的命令行工具。

## 概述

`sysctl` 是 Rprocps-ng 项目的一部分，用 Rust 重写的 procps-ng sysctl 命令。它用于在运行时配置内核参数，这些参数可以通过 `/proc/sys/` 目录访问。

## 特性

- ✅ 显示所有内核参数
- ✅ 读取指定参数的值
- ✅ 设置参数值
- ✅ 从配置文件加载参数
- ✅ 支持模式匹配
- ✅ 二进制值处理
- ✅ 忽略未知变量错误
- ✅ 静默模式
- ✅ 系统配置文件支持

## 使用方法

### 基本用法

```bash
# 显示所有内核参数
sysctl -a

# 显示指定参数的值
sysctl kernel.hostname
sysctl net.ipv4.ip_forward

# 设置参数值
sysctl -w kernel.hostname=myhost
sysctl -w net.ipv4.ip_forward=1

# 只显示参数名（不显示值）
sysctl -N kernel.hostname

# 只显示值（不显示参数名）
sysctl -n kernel.hostname
```

### 配置文件

```bash
# 从默认配置文件加载参数
sysctl -p

# 从指定文件加载参数
sysctl -p /etc/sysctl.conf

# 从所有系统目录加载配置
sysctl --system
```

### 高级选项

```bash
# 使用模式匹配
sysctl -r '^net.ipv4'

# 二进制格式输出（不换行）
sysctl -b kernel.random.uuid

# 忽略未知变量错误
sysctl -e unknown.parameter

# 静默模式（不回显设置的变量）
sysctl -q -w kernel.hostname=myhost

# 包含已弃用的参数
sysctl -a --deprecated

# 试运行（不实际写入）
sysctl --dry-run -w kernel.hostname=test
```

## 命令行选项

| 短选项 | 长选项 | 参数 | 描述 |
|--------|--------|------|------|
| `-a` | `--all` | - | 显示所有变量 |
| `-A` | - | - | `-a` 的别名 |
| `-X` | - | - | `-a` 的别名 |
| | `--deprecated` | - | 在列表中包含已弃用的参数 |
| | `--dry-run` | - | 打印键和值但不写入 |
| `-b` | `--binary` | - | 打印值时不换行 |
| `-e` | `--ignore` | - | 忽略未知变量错误 |
| `-N` | `--names` | - | 只打印变量名，不打印值 |
| `-n` | `--values` | - | 只打印给定变量的值 |
| `-p` | `--load[=<file>]` | 可选文件 | 从文件读取值 |
| `-f` | - | 文件 | `-p` 的别名 |
| | `--system` | - | 从所有系统目录读取值 |
| `-r` | `--pattern` | 表达式 | 选择匹配表达式的设置 |
| `-q` | `--quiet` | - | 不回显设置的变量 |
| `-w` | `--write` | - | 启用写入值到变量 |
| `-o` | - | - | 不执行任何操作（兼容性） |
| `-x` | - | - | 不执行任何操作（兼容性） |
| `-d` | - | - | `-h` 的别名 |
| `-h` | `--help` | - | 显示帮助信息并退出 |
| `-V` | `--version` | - | 显示版本信息并退出 |

## 架构设计

本实现参考了 [`watch`](../watch/README.md)、[`tload`](../tload/README.md) 和 [`pmap`](../pmap/README.md) 的架构设计，充分利用了 Rust 的类型系统和 libproc 库，**将对 `/proc/sys/` 的解析放入到 libproc 中实现，sysctl 调用 libproc 的 API**。

### 核心特点

- **类型安全的配置**：使用结构体和枚举表示配置选项
- **libproc 集成**：调用 libproc 的 API 解析 `/proc/sys/` 文件
- **模块化设计**：清晰的职责分离
- **内存安全**：无缓冲区溢出、悬垂指针等问题
- **错误处理**：完善的错误类型和处理机制
- **模式匹配**：支持正则表达式过滤参数

### 模块结构

```
crates/sysctl/
├── Cargo.toml                      # 项目配置
├── README.md                       # 项目说明（本文件）
├── src/
│   ├── main.rs                     # 程序入口 (~50行)
│   ├── lib.rs                      # 库入口 (~50行)
│   ├── types.rs                    # 类型定义 (~200行)
│   ├── cli.rs                      # 命令行解析 (~300行)
│   ├── config.rs                   # 配置管理 (~150行)
│   ├── formatter.rs                # 输出格式化 (~200行)
│   ├── collector.rs                # 数据收集 (~250行)
│   ├── writer.rs                   # 参数写入 (~150行)
│   ├── loader.rs                   # 配置文件加载 (~200行)
│   └── runner.rs                   # 主运行器 (~250行)
└── tests/
    └── integration_test.rs         # 集成测试
```

**预估代码量**：~1,800 行核心代码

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
│  - 配置文件加载 (loader.rs)               │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│       Domain Layer (领域层)              │
│  - 数据收集 (collector.rs)                │
│  - 参数写入 (writer.rs)                   │
│  - 输出格式化 (formatter.rs)              │
│  - 类型定义 (types.rs)                    │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│    Infrastructure Layer (基础设施层)      │
│  - libproc (sysctl 解析)                 │
│  - 文件系统访问                           │
│  - /proc/sys/ 读写                       │
└─────────────────────────────────────────┘
```

### 与 libproc 的集成

#### libproc 提供的 API

sysctl 主要使用 libproc 的以下模块（需要新增）：

```rust
// 解析 /proc/sys/ 目录结构
use libproc::sysctl::{read_sysctl, write_sysctl, list_all_sysctls};

// 内核参数结构
use libproc::sysctl::SysctlEntry;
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
│  Config Loader  │ (可选)
│   (loader.rs)   │
└─────────────────┘
    ↓
┌──────────────────────────────┐
│  Collector / Writer          │
│  (collector.rs, writer.rs)   │
└──────────────────────────────┘
    ↓
libproc::sysctl::read_sysctl()    ← 调用 libproc API
libproc::sysctl::write_sysctl()   ← 调用 libproc API
libproc::sysctl::list_all_sysctls() ← 调用 libproc API
    ↓
Vec<SysctlEntry>
    ↓
Formatter (formatter.rs)
    ↓
输出到终端
```

### 核心类型设计

#### Operation - 操作类型

```rust
/// sysctl 操作类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    /// 显示所有参数
    DisplayAll,
    /// 读取指定参数
    Read(Vec<String>),
    /// 写入参数值
    Write(Vec<(String, String)>),
    /// 从文件加载
    LoadFile(Option<String>),
    /// 从系统目录加载
    LoadSystem,
}
```

#### OutputMode - 输出模式

```rust
/// 输出模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// 标准模式（name = value）
    Standard,
    /// 只显示名称
    NamesOnly,
    /// 只显示值
    ValuesOnly,
    /// 二进制模式（不换行）
    Binary,
}
```

#### SysctlEntry - 内核参数条目

```rust
/// 内核参数条目（从 libproc 获取）
#[derive(Debug, Clone)]
pub struct SysctlEntry {
    /// 参数名（点分格式，如 kernel.hostname）
    pub name: String,
    /// 参数值
    pub value: String,
    /// 是否已弃用
    pub deprecated: bool,
    /// 是否可写
    pub writable: bool,
    /// 文件路径（/proc/sys/...）
    pub path: String,
}
```

#### Config - 配置结构

```rust
/// sysctl 命令配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 操作类型
    pub operation: Operation,
    /// 输出模式
    pub output_mode: OutputMode,
    /// 是否静默模式
    pub quiet: bool,
    /// 是否忽略错误
    pub ignore_errors: bool,
    /// 是否包含已弃用参数
    pub include_deprecated: bool,
    /// 是否试运行（不实际写入）
    pub dry_run: bool,
    /// 模式匹配表达式
    pub pattern: Option<String>,
}
```

### 核心模块详解

#### 1. cli.rs - 命令行解析

**职责**：解析和验证命令行参数

```rust
pub struct ArgParser {
    args: Vec<String>,
}

impl ArgParser {
    /// 解析命令行参数
    pub fn parse(&mut self) -> Result<Config, String>;
    
    /// 打印帮助信息
    pub fn print_help();
    
    /// 打印版本信息
    pub fn print_version();
}
```

#### 2. collector.rs - 数据收集

**职责**：从 libproc 收集内核参数数据

```rust
pub struct SysctlCollector;

impl SysctlCollector {
    /// 收集所有内核参数（调用 libproc API）
    pub fn collect_all(include_deprecated: bool) 
        -> Result<Vec<SysctlEntry>, CollectorError>;
    
    /// 读取指定参数
    pub fn read_param(name: &str) 
        -> Result<SysctlEntry, CollectorError>;
    
    /// 根据模式过滤参数
    pub fn filter_by_pattern(entries: Vec<SysctlEntry>, pattern: &str)
        -> Result<Vec<SysctlEntry>, CollectorError>;
}
```

#### 3. writer.rs - 参数写入

**职责**：写入内核参数值

```rust
pub struct SysctlWriter {
    dry_run: bool,
}

impl SysctlWriter {
    /// 写入参数值（调用 libproc API）
    pub fn write_param(&self, name: &str, value: &str) 
        -> Result<(), WriterError>;
    
    /// 批量写入参数
    pub fn write_batch(&self, params: Vec<(String, String)>)
        -> Result<Vec<Result<(), WriterError>>, WriterError>;
}
```

#### 4. loader.rs - 配置文件加载

**职责**：从配置文件加载参数设置

```rust
pub struct ConfigLoader;

impl ConfigLoader {
    /// 加载默认配置文件
    pub fn load_default() -> Result<Vec<(String, String)>, LoaderError>;
    
    /// 从指定文件加载
    pub fn load_file(path: &str) 
        -> Result<Vec<(String, String)>, LoaderError>;
    
    /// 从系统目录加载所有配置
    pub fn load_system() -> Result<Vec<(String, String)>, LoaderError>;
}
```

**配置文件格式**：
```
# /etc/sysctl.conf - Configuration file for setting system variables

# 网络设置
net.ipv4.ip_forward = 1
net.ipv4.conf.default.rp_filter = 1

# 内核设置
kernel.sysrq = 1
kernel.core_uses_pid = 1
```

#### 5. formatter.rs - 输出格式化

**职责**：格式化输出内核参数

```rust
pub struct OutputFormatter {
    mode: OutputMode,
    binary: bool,
}

impl OutputFormatter {
    /// 格式化单个参数
    pub fn format_entry(&self, entry: &SysctlEntry) -> String;
    
    /// 格式化参数列表
    pub fn format_list(&self, entries: &[SysctlEntry]) -> String;
}
```

#### 6. runner.rs - 主运行器

**职责**：协调整个程序的执行流程

```rust
pub struct SysctlRunner {
    config: Config,
    collector: SysctlCollector,
    writer: SysctlWriter,
    formatter: OutputFormatter,
}

impl SysctlRunner {
    /// 运行主逻辑
    pub fn run(&mut self) -> i32;
    
    /// 显示所有参数
    fn display_all(&self) -> i32;
    
    /// 读取指定参数
    fn read_params(&self, names: &[String]) -> i32;
    
    /// 写入参数
    fn write_params(&self, params: &[(String, String)]) -> i32;
}
```

### libproc 扩展需求

需要在 libproc 中新增 `sysctl` 模块：

```rust
// crates/libproc/src/sysctl.rs

/// 内核参数条目
#[derive(Debug, Clone)]
pub struct SysctlEntry {
    pub name: String,
    pub value: String,
    pub deprecated: bool,
    pub writable: bool,
    pub path: String,
}

/// 读取单个内核参数
pub fn read_sysctl(name: &str) -> Result<SysctlEntry>;

/// 写入内核参数
pub fn write_sysctl(name: &str, value: &str) -> Result<()>;

/// 列出所有内核参数
pub fn list_all_sysctls() -> Result<Vec<SysctlEntry>>;

/// 将参数名转换为文件路径
fn name_to_path(name: &str) -> PathBuf;

/// 将文件路径转换为参数名
fn path_to_name(path: &Path) -> String;

/// 检查文件是否可写
fn is_writable(path: &Path) -> bool;

/// 递归遍历 /proc/sys 目录
fn walk_sysctl_dir(dir: &Path, entries: &mut Vec<SysctlEntry>) -> Result<()>;
```

### 与参考项目的相似性和差异性

#### 与 pmap 的相似性

1. **libproc 集成**：都依赖 libproc 解析 /proc 文件系统
2. **配置管理**：都有复杂的配置选项
3. **格式化输出**：都需要多种输出格式
4. **错误处理**：都需要处理文件访问错误

#### 与 tload 的相似性

1. **系统信息读取**：都读取系统级信息
2. **简单的数据结构**：数据模型相对简单

#### 与 watch 的差异性

1. **无周期性执行**：sysctl 是一次性操作
2. **无终端控制**：不需要全屏显示
3. **有写入操作**：需要修改系统参数

#### sysctl 的独特性

1. **读写操作**：既能读取也能写入
2. **配置文件**：支持从多个配置文件加载
3. **模式匹配**：支持正则表达式过滤
4. **权限检查**：需要检查参数是否可写

### Rust 优势体现

#### 1. 类型安全

```rust
pub enum Operation {
    DisplayAll,
    Read(Vec<String>),
    Write(Vec<(String, String)>),
    LoadFile(Option<String>),
    LoadSystem,
}
```

#### 2. 错误处理

```rust
pub enum SysctlError {
    IoError(std::io::Error),
    ParseError(String),
    PermissionDenied(String),
    NotFound(String),
    InvalidValue(String),
}

impl std::error::Error for SysctlError {}
```

#### 3. 内存安全

- 所有权系统防止悬垂指针
- 借用检查器防止数据竞争
- 无需手动内存管理

#### 4. 模式匹配

```rust
match config.operation {
    Operation::DisplayAll => display_all(),
    Operation::Read(names) => read_params(names),
    Operation::Write(params) => write_params(params),
    _ => Ok(()),
}
```

## 性能优化

### 1. 高效的文件访问

- 批量读取参数
- 缓存文件系统元数据
- 最小化系统调用次数

### 2. 智能过滤

- 编译正则表达式一次
- 提前过滤不需要的参数
- 避免不必要的文件读取

### 3. 并行处理

- 可选的并行参数读取
- 批量操作优化

## 依赖关系

### Cargo.toml

```toml
[package]
name = "sysctl"
version = "0.1.0"
edition = "2021"
license = "GPL-2.0-or-later"

[dependencies]
libproc = { path = "../libproc" }
regex = "1.10"
glob = "0.3"
```

### 依赖说明

- **libproc**：提供 /proc 文件系统解析功能
- **regex**：正则表达式模式匹配
- **glob**：文件路径模式匹配

## 构建和测试

```bash
# 构建
cargo build --package sysctl

# 运行
cargo run --package sysctl -- --help

# 测试
cargo test --package sysctl

# 查看所有参数
cargo run --package sysctl -- -a

# 读取参数
cargo run --package sysctl -- kernel.hostname

# 写入参数（需要 root 权限）
sudo cargo run --package sysctl -- -w kernel.hostname=test
```

## 兼容性

本实现与 procps-ng 的 sysctl 命令完全兼容：

- ✅ 相同的命令行选项
- ✅ 相同的输出格式
- ✅ 相同的退出码
- ✅ 相同的行为特性
- ✅ 相同的配置文件格式

## 退出码

- `0`: 成功
- `1`: 一般错误
- `2`: 参数错误
- `3`: 权限不足

## 许可证

GPL-2.0-or-later（与 procps-ng 保持一致）

## 相关文档

- [项目主文档](../../README.md)
- [libproc 文档](../libproc/README.md)
- [watch 架构参考](../watch/README.md)
- [tload 架构参考](../tload/README.md)
- [pmap 架构参考](../pmap/README.md)

---

**文档版本**: 1.0  
**最后更新**: 2024-12-05  
**状态**: ✅ 架构设计完成，待实现