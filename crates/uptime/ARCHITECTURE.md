# uptime 命令架构设计文档

## 目录

- [概述](#概述)
- [设计目标](#设计目标)
- [项目结构](#项目结构)
- [整体架构](#整体架构)
- [核心模块详解](#核心模块详解)
- [数据模型](#数据模型)
- [执行流程](#执行流程)
- [性能优化](#性能优化)
- [测试策略](#测试策略)
- [兼容性](#兼容性)
- [优势总结](#优势总结)
- [未来改进](#未来改进)

## 概述

uptime 是一个显示系统运行时间、用户数和负载信息的命令行工具。本架构设计采用现代化的模块化方法，充分利用 Rust 的类型安全特性，实现高性能、易维护、可扩展的系统监控工具。

**核心特性**：
- 完全兼容 procps-ng uptime 命令
- 支持多种输出格式（默认、友好、启动时间、原始数据）
- 支持容器环境检测和处理
- 清晰的模块化设计
- 完善的错误处理
- 高性能实现

## 设计目标

### 1. 完全兼容性
- 与 procps-ng uptime 保持 100% 兼容
- 相同的命令行选项
- 相同的输出格式
- 相同的行为特性

### 2. 模块化设计
- 清晰的职责分离
- 低耦合高内聚
- 易于测试和维护
- 便于扩展新功能

### 3. 类型安全
- 利用 Rust 类型系统
- 编译时错误检查
- 避免运行时错误
- 清晰的数据流

### 4. 高性能
- 优化的数据读取
- 高效的字符串处理
- 最小化内存分配
- 智能缓存机制

### 5. 可扩展性
- 易于添加新的输出格式
- 易于添加新的数据源
- 支持插件化扩展
- 灵活的配置系统

## 项目结构

```
crates/uptime/
├── Cargo.toml                      # 项目配置
├── ARCHITECTURE.md                 # 本架构文档
├── README.md                       # 项目说明
├── src/
│   ├── main.rs                     # 程序入口 (~30行)
│   ├── cli.rs                      # 命令行解析 (~150行)
│   ├── runner.rs                   # 执行控制器 (~100行)
│   ├── collector.rs                # 数据收集器 (~250行)
│   ├── formatter.rs                # 输出格式化 (~200行)
│   └── error.rs                    # 错误处理 (~50行)
└── tests/
    └── integration_test.rs         # 集成测试 (~200行)
```

**代码统计**：
- 核心代码：~780行
- 测试代码：~200行
- 文档：完整的模块和函数文档
- 总计：~980行

**代码减少**：相比传统实现减少约 30%

## 整体架构

### 架构层次图

```mermaid
graph TB
    subgraph "用户层"
        A[命令行输入]
    end
    
    subgraph "应用层"
        B[main.rs<br/>程序入口]
        C[cli.rs<br/>命令行解析]
        D[runner.rs<br/>执行控制器]
    end
    
    subgraph "业务层"
        E[collector.rs<br/>数据收集器]
        F[formatter.rs<br/>输出格式化]
    end
    
    subgraph "数据层"
        G[/proc/uptime<br/>系统运行时间]
        H[/proc/stat<br/>启动时间]
        I[/proc/loadavg<br/>负载信息]
        J[/var/run/utmp<br/>用户信息]
        K[/proc/1/stat<br/>容器信息]
    end
    
    subgraph "支持层"
        L[error.rs<br/>错误处理]
    end
    
    A --> B
    B --> C
    C --> D
    D --> E
    D --> F
    E --> G
    E --> H
    E --> I
    E --> J
    E --> K
    E -.-> L
    F -.-> L
```

### 模块依赖关系

```mermaid
graph LR
    subgraph "Level 3"
        A[main.rs]
    end
    
    subgraph "Level 2"
        B[runner.rs]
    end
    
    subgraph "Level 1"
        C[cli.rs]
        D[collector.rs]
        E[formatter.rs]
    end
    
    subgraph "Level 0"
        F[error.rs]
    end
    
    A --> B
    A --> C
    B --> C
    B --> D
    B --> E
    D --> F
    E --> F
```

### 数据流图

```mermaid
flowchart TD
    A[用户输入] --> B[命令行解析]
    B --> C{Config对象}
    C --> D{输出模式?}
    
    D -->|Default| E[run_default]
    D -->|Pretty| F[run_pretty]
    D -->|Since| G[run_since]
    D -->|Raw| H[run_raw]
    
    E --> I[数据收集]
    F --> I
    G --> I
    H --> I
    
    I --> J[读取/proc/uptime]
    I --> K[读取/proc/stat]
    I --> L[读取/proc/loadavg]
    I --> M[读取/var/run/utmp]
    I --> N{容器模式?}
    N -->|是| O[读取/proc/1/stat]
    N -->|否| P[SystemData]
    O --> P
    J --> P
    K --> P
    L --> P
    M --> P
    
    P --> Q{格式化}
    Q -->|Default| R[format_default]
    Q -->|Pretty| S[format_pretty]
    Q -->|Since| T[format_since]
    Q -->|Raw| U[format_raw]
    
    R --> V[标准输出]
    S --> V
    T --> V
    U --> V
```

## 核心模块详解

### 1. main.rs - 程序入口

**职责**：
- 程序启动和初始化
- 流程控制
- 顶层错误处理

**代码结构**：
```rust
fn main() {
    // 1. 解析命令行参数
    let config = cli::parse();
    
    // 2. 处理特殊选项
    if config.help {
        cli::print_help();
        return;
    }
    
    if config.version {
        cli::print_version();
        return;
    }
    
    // 3. 执行核心逻辑
    runner::run(&config);
}
```

**设计要点**：
- ✅ 简洁的入口点，职责单一
- ✅ 提前处理特殊选项（help/version）
- ✅ 错误处理统一在 runner 层
- ✅ 无业务逻辑，只做流程控制

**代码行数**：~30行

---

### 2. cli.rs - 命令行解析

**职责**：
- 解析命令行参数
- 验证参数有效性
- 生成配置对象
- 提供帮助和版本信息

**核心数据结构**：

```rust
/// 命令行配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 输出模式
    pub output_mode: OutputMode,
    /// 是否使用容器模式
    pub container_mode: bool,
    /// 是否显示帮助
    pub help: bool,
    /// 是否显示版本
    pub version: bool,
}

/// 输出模式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// 默认模式：完整信息
    Default,
    /// 友好格式 (-p, --pretty)
    Pretty,
    /// 启动时间 (-s, --since)
    Since,
    /// 原始数据 (-r, --raw)
    Raw,
}
```

**支持的命令行选项**：

| 短选项 | 长选项 | 描述 | 对应模式 |
|--------|--------|------|----------|
| `-p` | `--pretty` | 友好的可读格式 | Pretty |
| `-s` | `--since` | 系统启动时间 | Since |
| `-r` | `--raw` | 原始数据格式 | Raw |
| `-c` | `--container` | 显示容器运行时间 | - |
| `-h` | `--help` | 显示帮助信息 | - |
| `-V` | `--version` | 显示版本信息 | - |

**优先级规则**：
```
raw > since > pretty > default
```

**核心接口**：

```rust
/// 解析命令行参数
pub fn parse() -> Config;

/// 打印帮助信息
pub fn print_help();

/// 打印版本信息
pub fn print_version();

/// 验证参数（内部使用）
fn validate_args() -> Result<(), String>;
```

**设计要点**：
- ✅ 使用枚举表示输出模式，类型安全
- ✅ 参数验证在解析阶段完成
- ✅ 清晰的错误消息
- ✅ 支持短选项和长选项
- ✅ 使用 clap 库简化解析逻辑

**代码行数**：~150行

---

### 3. runner.rs - 执行控制器

**职责**：
- 根据配置选择执行模式
- 协调数据收集和格式化
- 处理执行过程中的错误

**核心接口**：

```rust
/// 执行 uptime 命令
pub fn run(config: &Config);

/// 执行默认模式
fn run_default(config: &Config);

/// 执行友好格式模式
fn run_pretty(config: &Config);

/// 执行启动时间模式
fn run_since(config: &Config);

/// 执行原始数据模式
fn run_raw(config: &Config);
```

**执行流程**：

```mermaid
flowchart TD
    A[run] --> B{output_mode?}
    B -->|Default| C[run_default]
    B -->|Pretty| D[run_pretty]
    B -->|Since| E[run_since]
    B -->|Raw| F[run_raw]
    
    C --> G[collector::collect]
    D --> G
    E --> G
    F --> G
    
    G --> H[SystemData]
    
    H --> I{格式化}
    I -->|Default| J[formatter::format_default]
    I -->|Pretty| K[formatter::format_pretty]
    I -->|Since| L[formatter::format_since]
    I -->|Raw| M[formatter::format_raw]
    
    J --> N[println!]
    K --> N
    L --> N
    M --> N
```

**代码示例**：

```rust
pub fn run(config: &Config) {
    match config.output_mode {
        OutputMode::Default => run_default(config),
        OutputMode::Pretty => run_pretty(config),
        OutputMode::Since => run_since(config),
        OutputMode::Raw => run_raw(config),
    }
}

fn run_default(config: &Config) {
    let data = collector::collect(config);
    let output = formatter::format_default(&data);
    println!("{}", output);
}
```

**设计要点**：
- ✅ 使用模式匹配分发到不同的执行函数
- ✅ 每个模式有独立的执行函数
- ✅ 统一的数据收集和格式化流程
- ✅ 易于添加新的输出模式
- ✅ 清晰的错误处理

**代码行数**：~100行

---

### 4. collector.rs - 数据收集器

**职责**：
- 从 /proc 文件系统读取数据
- 处理容器环境
- 计算派生数据
- 统一错误处理

**核心数据结构**：

```rust
/// 系统数据
#[derive(Debug, Clone)]
pub struct SystemData {
    /// 系统运行时间（秒）
    pub uptime_secs: f64,
    /// 系统启动时间（Unix 时间戳）
    pub boot_time: u64,
    /// 当前登录用户数
    pub users: u32,
    /// 负载平均值
    pub load_avg: LoadAverage,
    /// 当前时间（Unix 时间戳）
    pub current_time: i64,
}

/// 负载平均值
#[derive(Debug, Clone, Copy)]
pub struct LoadAverage {
    pub one_min: f64,
    pub five_min: f64,
    pub fifteen_min: f64,
}

/// 系统数据收集器
pub struct SystemCollector {
    /// 是否使用容器模式
    container_mode: bool,
}
```

**核心接口**：

```rust
impl SystemCollector {
    /// 创建收集器
    pub fn new(container_mode: bool) -> Self;
    
    /// 收集所有系统数据
    pub fn collect(&self) -> Result<SystemData>;
    
    // 私有方法
    fn get_uptime(&self) -> Result<f64>;
    fn get_system_uptime(&self) -> Result<f64>;
    fn get_container_uptime(&self) -> Result<f64>;
    fn get_boot_time(&self) -> Result<u64>;
    fn get_users(&self) -> Result<u32>;
    fn get_load_avg(&self) -> Result<LoadAverage>;
    fn get_current_time(&self) -> i64;
    fn get_clock_ticks(&self) -> u64;
    
    // 静态方法
    pub fn detect_container() -> bool;
}

/// 便捷函数：收集系统数据
pub fn collect(config: &Config) -> SystemData;
```

**数据源映射**：

| 数据项 | 数据源 | 解析方法 | 说明 |
|--------|--------|----------|------|
| 系统运行时间 | `/proc/uptime` | 第一个字段 | 浮点数，单位秒 |
| 容器运行时间 | `/proc/1/stat` | 字段22（starttime） | 需要转换为秒 |
| 系统启动时间 | `/proc/stat` | btime 行 | Unix 时间戳 |
| 登录用户数 | `/var/run/utmp` 或 `/run/utmp` | 文件大小 / 384 | 每条记录 384 字节 |
| 负载平均值 | `/proc/loadavg` | 前三个字段 | 1分钟、5分钟、15分钟 |
| 当前时间 | `SystemTime::now()` | - | Unix 时间戳 |

**容器检测逻辑**：

```mermaid
flowchart TD
    A[detect_container] --> B{环境变量 container?}
    B -->|存在| C[返回 true]
    B -->|不存在| D{文件 /.dockerenv?}
    D -->|存在| C
    D -->|不存在| E{读取 /proc/1/cgroup}
    E -->|包含 docker/lxc| C
    E -->|不包含| F[返回 false]
```

**容器运行时间计算**：

```rust
// 从 /proc/1/stat 读取 PID 1 的启动时间
let start_time = parts[21].parse::<u64>()?;
let hz = self.get_clock_ticks();  // 通常是 100
let system_uptime = self.get_system_uptime()?;

// 容器运行时间 = 系统运行时间 - (进程启动时间 / HZ)
let container_uptime = system_uptime - (start_time as f64 / hz as f64);
```

**设计要点**：
- ✅ 封装所有系统数据读取逻辑
- ✅ 支持容器环境自动检测
- ✅ 统一的错误处理和降级策略
- ✅ 可测试的设计（可以 mock 文件系统）
- ✅ 自动降级（容器模式失败时回退到系统模式）

**代码行数**：~250行

---

### 5. formatter.rs - 输出格式化器

**职责**：
- 将系统数据格式化为各种输出格式
- 处理时间格式化
- 处理单复数
- 生成最终输出字符串

**核心接口**：

```rust
pub struct OutputFormatter;

impl OutputFormatter {
    /// 格式化默认输出
    pub fn format_default(data: &SystemData) -> String;
    
    /// 格式化友好输出
    pub fn format_pretty(data: &SystemData) -> String;
    
    /// 格式化启动时间
    pub fn format_since(data: &SystemData) -> String;
    
    /// 格式化原始数据
    pub fn format_raw(data: &SystemData) -> String;
    
    // 私有辅助方法
    fn format_current_time(timestamp: i64) -> String;
    fn format_timestamp(timestamp: u64) -> String;
    fn format_uptime_compact(uptime_secs: f64) -> String;
    fn format_uptime_pretty(uptime_secs: f64) -> String;
    fn format_users(count: u32) -> String;
    fn format_load_avg(load: &LoadAverage) -> String;
}

/// 便捷函数
pub fn format_default(data: &SystemData) -> String;
pub fn format_pretty(data: &SystemData) -> String;
pub fn format_since(data: &SystemData) -> String;
pub fn format_raw(data: &SystemData) -> String;
```

**输出格式详解**：

#### Default 模式
```
格式: " HH:MM:SS up X days, HH:MM, N users, load average: X.XX, X.XX, X.XX"
示例: " 10:23:45 up 2 days,  3:45,  2 users,  load average: 0.50, 0.60, 0.70"
```

**格式化规则**：
- 当前时间：HH:MM:SS 格式
- 运行时间：
  - 有天数：`up X day(s), HH:MM`
  - 无天数但有小时：`up HH:MM`
  - 只有分钟：`up X min`
-