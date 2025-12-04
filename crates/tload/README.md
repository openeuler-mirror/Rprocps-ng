# tload

图形化显示系统负载平均值的命令行工具。

## 概述

`tload` 是 Rprocps-ng 项目的一部分，用 Rust 重写的 procps-ng tload 命令。它以图形化的方式在终端中实时显示系统负载平均值，让用户可以直观地监控系统负载的变化趋势。

## 特性

- ✅ 实时显示系统负载平均值
- ✅ ASCII 图形化展示负载趋势
- ✅ 可配置的更新延迟
- ✅ 可配置的垂直缩放比例
- ✅ 支持指定 TTY 设备
- ✅ 自适应终端大小
- ✅ 平滑的图形渲染

## 使用方法

### 基本用法

```bash
# 默认显示（2秒更新间隔）
tload

# 指定更新延迟（秒）
tload -d 1

# 指定垂直缩放比例
tload -s 5

# 指定 TTY 设备
tload /dev/tty1
```

### 选项说明

```bash
tload [options] [tty]

Options:
 -d, --delay <secs>  update delay in seconds (更新延迟，单位：秒)
 -s, --scale <num>   vertical scale (垂直缩放比例)
 -h, --help          display this help and exit (显示帮助信息)
 -V, --version       output version information and exit (显示版本信息)
```

## 命令行选项

| 短选项 | 长选项 | 参数 | 描述 |
|--------|--------|------|------|
| `-d` | `--delay` | 秒数 | 更新延迟时间（默认：2秒） |
| `-s` | `--scale` | 数值 | 垂直缩放比例（默认：自动） |
| `-h` | `--help` | - | 显示帮助信息并退出 |
| `-V` | `--version` | - | 显示版本信息并退出 |

## 架构设计

本实现参考了 watch 命令的架构设计，充分利用了 Rust 的类型系统和异步特性：

### 核心特点

- **类型安全的配置**：使用结构体表示配置选项
- **异步更新**：使用 tokio 实现精确的时间间隔控制
- **终端控制**：使用 crossterm 实现跨平台的终端操作
- **图形渲染**：高效的 ASCII 图形绘制算法
- **内存安全**：无缓冲区溢出、悬垂指针等问题

### 模块结构

```
crates/tload/
├── Cargo.toml                      # 项目配置
├── README.md                       # 项目说明（本文件）
├── src/
│   ├── main.rs                     # 程序入口 (~50行)
│   ├── types.rs                    # 类型定义 (~150行)
│   ├── cli.rs                      # 命令行解析 (~150行)
│   ├── config.rs                   # 配置管理 (~100行)
│   ├── collector.rs                # 负载数据收集 (~150行)
│   ├── renderer.rs                 # 图形渲染器 (~300行)
│   ├── terminal.rs                 # 终端控制 (~150行)
│   ├── timer.rs                    # 时间控制 (~100行)
│   └── runner.rs                   # 主运行器 (~200行)
└── tests/
    └── integration_test.rs         # 集成测试
```

**预估代码量**：~1,300 行核心代码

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
│  - 事件处理                               │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│       Domain Layer (领域层)              │
│  - 负载数据收集                           │
│  - 图形渲染                               │
│  - 历史数据管理                           │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│    Infrastructure Layer (基础设施层)      │
│  - 终端控制                               │
│  - 时间控制                               │
│  - 系统信息读取                           │
└─────────────────────────────────────────┘
```

### 核心类型设计

#### Config - 配置结构

```rust
/// tload 命令配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 更新延迟（秒）
    pub delay: f64,
    
    /// 垂直缩放比例（None 表示自动）
    pub scale: Option<u32>,
    
    /// TTY 设备路径（None 表示使用标准输出）
    pub tty: Option<String>,
}
```

#### LoadData - 负载数据

```rust
/// 系统负载数据
#[derive(Debug, Clone, Copy)]
pub struct LoadData {
    /// 1分钟负载平均值
    pub one_min: f64,
    
    /// 5分钟负载平均值
    pub five_min: f64,
    
    /// 15分钟负载平均值
    pub fifteen_min: f64,
    
    /// 采集时间戳
    pub timestamp: std::time::Instant,
}
```

#### GraphState - 图形状态

```rust
/// 图形显示状态
#[derive(Debug)]
pub struct GraphState {
    /// 历史负载数据（用于绘制图形）
    pub history: VecDeque<LoadData>,
    
    /// 最大历史记录数（基于终端宽度）
    pub max_history: usize,
    
    /// 当前缩放比例
    pub scale: f64,
    
    /// 终端尺寸（宽度，高度）
    pub terminal_size: (u16, u16),
}
```

### 数据流

```mermaid
graph TD
    A[命令行参数] --> B[CLI Parser]
    B --> C[Config]
    C --> D[Runner]
    D --> E[Timer]
    D --> F[Collector]
    D --> G[Renderer]
    F --> H[LoadData]
    H --> I[GraphState]
    I --> G
    G --> J[Terminal]
    E --> D
    K[用户输入] --> D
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

#### 2. collector.rs - 负载数据收集

**职责**：从系统收集负载平均值

```rust
pub struct LoadCollector;

impl LoadCollector {
    /// 收集当前负载数据
    pub fn collect() -> Result<LoadData, CollectorError>;
    
    /// 从 /proc/loadavg 读取负载
    fn read_loadavg() -> Result<(f64, f64, f64), std::io::Error>;
}
```

**实现细节**：
- 读取 `/proc/loadavg` 文件
- 解析前三个浮点数（1分钟、5分钟、15分钟负载）
- 记录采集时间戳

#### 3. renderer.rs - 图形渲染器

**职责**：将负载数据渲染为 ASCII 图形

```rust
pub struct GraphRenderer {
    state: GraphState,
    config: RenderConfig,
}

impl GraphRenderer {
    /// 渲染负载图形
    pub fn render(&self) -> String;
    
    /// 计算图形高度
    fn calculate_height(&self, load: f64) -> usize;
    
    /// 绘制单列
    fn draw_column(&self, height: usize, max_height: usize) -> Vec<char>;
    
    /// 更新缩放比例
    fn update_scale(&mut self);
}
```

**渲染算法**：
- 使用 ASCII 字符绘制垂直柱状图
- 自动或手动缩放以适应终端高度
- 平滑的图形更新（从右向左滚动）

#### 4. terminal.rs - 终端控制

**职责**：管理终端显示和输出

```rust
pub struct Terminal {
    output: Box<dyn Write>,
    size: (u16, u16),
}

impl Terminal {
    /// 创建终端实例
    pub fn new(tty: Option<String>) -> Result<Self, TerminalError>;
    
    /// 初始化终端（进入原始模式）
    pub fn init(&mut self) -> Result<(), TerminalError>;
    
    /// 清屏
    pub fn clear(&mut self) -> Result<(), TerminalError>;
    
    /// 写入内容
    pub fn write(&mut self, content: &str) -> Result<(), TerminalError>;
    
    /// 获取终端大小
    pub fn size(&self) -> (u16, u16);
    
    /// 恢复终端
    pub fn restore(&mut self) -> Result<(), TerminalError>;
}
```

#### 5. runner.rs - 主运行器

**职责**：协调整个程序的执行流程

```rust
pub struct TloadRunner {
    config: Config,
    collector: LoadCollector,
    renderer: GraphRenderer,
    terminal: Terminal,
    timer: IntervalTimer,
}

impl TloadRunner {
    /// 运行主循环
    pub async fn run(&mut self) -> i32 {
        // 初始化终端
        // 进入主循环
        loop {
            // 1. 收集负载数据
            let load = self.collector.collect();
            
            // 2. 更新图形状态
            self.renderer.update(load);
            
            // 3. 渲染并显示
            let graph = self.renderer.render();
            self.terminal.write(&graph)?;
            
            // 4. 等待下一次更新
            self.timer.wait_next().await;
            
            // 5. 处理用户输入（Ctrl+C 退出）
            if self.should_exit() {
                break;
            }
        }
        
        // 清理终端
        // 返回退出码
    }
}
```

### 与 watch 的相似性和差异性

#### 相似性

1. **周期性更新**：都需要定时刷新显示
2. **终端控制**：都需要全屏显示和终端操作
3. **配置管理**：都有延迟时间等配置选项
4. **异步架构**：都使用异步运行时进行时间控制

#### 差异性

1. **数据源**：
   - watch：执行外部命令
   - tload：读取 `/proc/loadavg`

2. **显示方式**：
   - watch：显示命令输出文本
   - tload：绘制 ASCII 图形

3. **历史数据**：
   - watch：只保留上一次输出（用于差异检测）
   - tload：保留历史负载数据（用于绘制趋势图）

4. **复杂度**：
   - watch：更复杂（命令执行、差异检测、颜色处理）
   - tload：更简单（只需读取负载和绘制图形）

### Rust 优势体现

#### 1. 类型安全

```rust
pub struct Config {
    pub delay: f64,  // 类型明确，编译时检查
    pub scale: Option<u32>,  // 可选值明确表示
}
```

#### 2. 异步编程

```rust
pub async fn run(&mut self) -> i32 {
    loop {
        let load = self.collector.collect();
        self.renderer.update(load);
        self.timer.wait_next().await;  // 非阻塞等待
    }
}
```

#### 3. 内存安全

- 所有权系统防止悬垂指针
- 借用检查器防止数据竞争
- 无需手动内存管理

#### 4. 错误处理

```rust
pub enum TloadError {
    CollectorError(String),
    RendererError(String),
    TerminalError(String),
    ConfigError(String),
}

impl std::error::Error for TloadError {}
```

## 性能优化

### 1. 高效的数据收集

- 直接读取 `/proc/loadavg`，无需解析复杂格式
- 最小化系统调用次数
- 缓存不变的数据

### 2. 优化的图形渲染

- 增量更新：只重绘变化的部分
- 预分配缓冲区：避免频繁内存分配
- 批量写入终端：减少 I/O 操作

### 3. 异步 I/O

- 非阻塞的时间等待
- 高效的事件循环
- 并发处理用户输入

## 依赖关系

### Cargo.toml

```toml
[package]
name = "tload"
version = "0.1.0"
edition = "2021"
license = "GPL-2.0-or-later"

[dependencies]
tokio = { version = "1.0", features = ["full"] }
crossterm = "0.27"
```

### 依赖说明

- **tokio**：异步运行时（时间控制）
- **crossterm**：跨平台终端操作（显示、输入处理）

## 实现计划

### Phase 1: 项目初始化（0.5 天）
- 创建项目结构
- 配置依赖
- 编写基础文档

### Phase 2: 核心类型定义（0.5 天）
- 实现 Config 结构
- 实现 LoadData 和 GraphState
- 编写类型测试

### Phase 3: 数据收集（1 天）
- 实现 LoadCollector
- 读取和解析 `/proc/loadavg`
- 错误处理

### Phase 4: 图形渲染（2 天）
- 实现 GraphRenderer
- ASCII 图形绘制算法
- 缩放和自适应逻辑

### Phase 5: 终端控制（1 天）
- 实现 Terminal
- TTY 设备支持
- 终端初始化和清理

### Phase 6: 主循环和集成（1 天）
- 实现 TloadRunner
- 事件循环
- CLI 和集成测试

**预计总工时**: 6 天
**核心代码量**: ~1,300 行
**测试代码量**: ~400 行

## 验收标准

✅ **功能完整性**
- 支持所有命令行选项
- 正确显示负载图形
- 平滑的更新和滚动

✅ **兼容性**
- 与 procps-ng 行为一致
- 支持 TTY 设备
- 正确的退出码

✅ **质量标准**
- 测试覆盖率 > 80%
- 无 clippy 警告
- 通过所有集成测试

## 开发状态

🚧 **规划中** - 当前处于架构设计阶段

## 构建

```bash
# 构建
cargo build --package tload

# 构建 release 版本
cargo build --package tload --release

# 运行
cargo run --package tload -- --help
```

## 测试

```bash
# 运行所有测试
cargo test --package tload

# 运行单元测试
cargo test --package tload --lib

# 运行集成测试
cargo test --package tload --test integration_test
```

## 许可证

GPL-2.0-or-later（与 procps-ng 保持一致）

## 贡献

欢迎贡献！请查看项目的[贡献指南](../../README.md#贡献指南)。

## 相关文档

- [项目主文档](../../README.md)
- [watch 架构设计](../watch/README.md)
- [uptime 实现参考](../uptime/README.md)

---

**文档版本**: 1.0  
**最后更新**: 2024-12-03  
**状态**: ✅ 设计完成，待实现