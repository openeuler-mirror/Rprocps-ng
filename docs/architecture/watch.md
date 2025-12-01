# watch 架构设计文档

## 1. 概述

本文档描述了 `watch` 命令的架构设计。该设计充分利用 Rust 的类型安全、异步编程和内存安全特性，同时保持与 procps-ng 的完全兼容性。

### 1.1 设计目标

- **类型安全**：利用 Rust 类型系统在编译时捕获错误
- **高性能**：使用异步 I/O 和高效的差异检测算法
- **可读性强**：清晰的模块划分和命名规范
- **可维护性强**：低耦合高内聚，易于测试和扩展
- **完全兼容**：与 procps-ng 的 watch 命令行为完全一致
- **跨平台**：支持 Linux、macOS 等 Unix-like 系统

### 1.2 核心特性

✅ **周期性执行**
- 可配置的时间间隔（默认 2 秒）
- 精确时间控制模式
- 异步非阻塞执行

✅ **输出显示**
- 全屏终端界面
- 标题栏显示（命令、时间、主机名）
- 自动换行控制
- ANSI 颜色支持

✅ **变化检测**
- 高亮显示变化内容
- 永久高亮模式
- 输出比较算法

✅ **退出条件**
- 命令错误退出
- 输出变化退出
- 输出不变退出
- 用户中断（Ctrl+C）

## 2. 架构设计

### 2.1 分层架构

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
│  - 命令执行                               │
│  - 输出捕获                               │
│  - 差异检测                               │
│  - 退出条件判断                           │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│    Infrastructure Layer (基础设施层)      │
│  - 终端控制                               │
│  - 进程管理                               │
│  - 时间控制                               │
│  - 信号处理                               │
└─────────────────────────────────────────┘
```

### 2.2 模块结构

```
crates/watch/
├── Cargo.toml                      # 项目配置
├── README.md                       # 项目说明
├── src/
│   ├── main.rs                     # 程序入口 (~50行)
│   ├── types.rs                    # 类型定义 (~250行)
│   ├── cli.rs                      # 命令行解析 (~200行)
│   ├── config.rs                   # 配置构建 (~100行)
│   ├── executor.rs                 # 命令执行器 (~200行)
│   ├── display.rs                  # 显示管理器 (~300行)
│   ├── differ.rs                   # 差异检测器 (~250行)
│   ├── terminal.rs                 # 终端控制 (~200行)
│   ├── timer.rs                    # 时间控制 (~150行)
│   └── runner.rs                   # 主运行器 (~300行)
└── tests/
    ├── integration_test.rs         # 集成测试
    ├── executor_test.rs            # 执行器测试
    └── differ_test.rs              # 差异检测测试
```

**预估代码量**：~2,000 行核心代码

### 2.3 数据流

```mermaid
graph TD
    A[命令行参数] --> B[CLI Parser]
    B --> C[Config]
    C --> D[Runner]
    D --> E[Timer]
    D --> F[Executor]
    D --> G[Display]
    F --> H[命令输出]
    H --> I[Differ]
    I --> J[变化检测]
    J --> G
    G --> K[终端显示]
    E --> D
    L[用户输入] --> D
    D --> M[退出条件检查]
    M --> N[退出码]
```

## 3. 核心类型设计

### 3.1 Config - 配置结构

```rust
/// watch 命令配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 要执行的命令
    pub command: Vec<String>,
    
    /// 更新间隔（秒）
    pub interval: f64,
    
    /// 是否使用精确时间间隔
    pub precise: bool,
    
    /// 是否显示标题栏
    pub show_title: bool,
    
    /// 是否启用自动换行
    pub wrap: bool,
    
    /// 是否使用 exec 而不是 sh -c
    pub use_exec: bool,
    
    /// 颜色模式
    pub color_mode: ColorMode,
    
    /// 差异高亮模式
    pub diff_mode: Option<DiffMode>,
    
    /// 退出条件
    pub exit_condition: ExitCondition,
    
    /// 是否在错误时发出蜂鸣声
    pub beep_on_error: bool,
    
    /// 窗口大小改变时是否重新运行
    pub rerun_on_resize: bool,
}
```

### 3.2 ColorMode - 颜色模式

```rust
/// 颜色处理模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    /// 自动检测（默认）
    Auto,
    
    /// 启用颜色（解释 ANSI 序列）
    Always,
    
    /// 禁用颜色（移除 ANSI 序列）
    Never,
}
```

### 3.3 DiffMode - 差异模式

```rust
/// 差异高亮模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffMode {
    /// 临时高亮（变化后一段时间消失）
    Temporary,
    
    /// 永久高亮（直到下次变化）
    Permanent,
}
```

### 3.4 ExitCondition - 退出条件

```rust
/// 退出条件
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExitCondition {
    /// 仅用户中断（默认）
    UserInterrupt,
    
    /// 命令返回非零退出码
    OnError,
    
    /// 输出发生变化
    OnChange,
    
    /// 输出连续 N 次不变
    OnNoChange(usize),
}
```

### 3.5 CommandOutput - 命令输出

```rust
/// 命令执行输出
#[derive(Debug, Clone)]
pub struct CommandOutput {
    /// 标准输出
    pub stdout: String,
    
    /// 标准错误
    pub stderr: String,
    
    /// 退出码
    pub exit_code: i32,
    
    /// 执行时间戳
    pub timestamp: std::time::Instant,
}
```

### 3.6 DisplayState - 显示状态

```rust
/// 显示状态
#[derive(Debug)]
pub struct DisplayState {
    /// 当前输出
    pub current_output: String,
    
    /// 上一次输出
    pub previous_output: Option<String>,
    
    /// 变化位置（用于高亮）
    pub changes: Vec<Change>,
    
    /// 终端尺寸
    pub terminal_size: (u16, u16),
    
    /// 执行次数
    pub run_count: usize,
}
```

## 4. 核心模块详解

### 4.1 cli.rs - 命令行解析

**职责**：解析和验证命令行参数

**核心功能**：

```rust
pub struct ArgParser {
    args: Vec<String>,
}

impl ArgParser {
    /// 解析命令行参数
    pub fn parse(&mut self) -> Result<Config, String> {
        // 解析选项和命令
        // 验证参数有效性
        // 构建配置对象
    }
    
    /// 打印帮助信息
    pub fn print_help() {
        // 输出帮助文本
    }
    
    /// 打印版本信息
    pub fn print_version() {
        // 输出版本信息
    }
}
```

**Rust 优势**：
- 使用 `Result` 类型强制错误处理
- 模式匹配简化选项解析
- 类型安全的参数验证

### 4.2 executor.rs - 命令执行器

**职责**：执行外部命令并捕获输出

**核心功能**：

```rust
pub struct CommandExecutor {
    use_exec: bool,
}

impl CommandExecutor {
    /// 执行命令
    pub async fn execute(&self, command: &[String]) 
        -> Result<CommandOutput, ExecuteError> {
        // 使用 tokio::process 执行命令
        // 捕获 stdout 和 stderr
        // 记录退出码和时间戳
    }
    
    /// 使用 sh -c 执行
    async fn execute_with_shell(&self, command: &str) 
        -> Result<CommandOutput, ExecuteError> {
        // 通过 shell 执行命令
    }
    
    /// 直接执行（不使用 shell）
    async fn execute_direct(&self, command: &[String]) 
        -> Result<CommandOutput, ExecuteError> {
        // 直接执行命令
    }
}
```

**设计亮点**：
- 异步执行，不阻塞主线程
- 支持两种执行模式（shell 和 direct）
- 完整的输出捕获

### 4.3 differ.rs - 差异检测器

**职责**：检测输出变化并生成高亮信息

**核心功能**：

```rust
pub struct OutputDiffer {
    mode: DiffMode,
}

impl OutputDiffer {
    /// 比较两个输出
    pub fn diff(&self, old: &str, new: &str) -> Vec<Change> {
        // 逐行比较
        // 逐字符比较（对于变化的行）
        // 生成变化列表
    }
    
    /// 检查是否有变化
    pub fn has_changes(&self, old: &str, new: &str) -> bool {
        // 快速检查是否有变化
    }
}

/// 变化信息
#[derive(Debug, Clone)]
pub struct Change {
    /// 行号
    pub line: usize,
    
    /// 列号范围
    pub columns: (usize, usize),
    
    /// 变化类型
    pub change_type: ChangeType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeType {
    Added,
    Removed,
    Modified,
}
```

**算法优化**：
- 使用高效的字符串比较算法
- 缓存上一次输出避免重复比较
- 增量更新变化列表

### 4.4 display.rs - 显示管理器

**职责**：管理终端显示和输出渲染

**核心功能**：

```rust
pub struct DisplayManager {
    terminal: Terminal,
    state: DisplayState,
    config: DisplayConfig,
}

impl DisplayManager {
    /// 渲染输出到终端
    pub fn render(&mut self, output: &CommandOutput, changes: &[Change]) 
        -> Result<(), DisplayError> {
        // 清屏
        // 渲染标题栏
        // 渲染输出内容（带高亮）
        // 刷新终端
    }
    
    /// 渲染标题栏
    fn render_title(&self, output: &CommandOutput) -> String {
        // 格式化标题信息
        // 包含：命令、时间、主机名等
    }
    
    /// 应用颜色和高亮
    fn apply_highlighting(&self, text: &str, changes: &[Change]) -> String {
        // 应用 ANSI 颜色序列
        // 高亮变化部分
    }
}
```

**终端控制**：
- 使用 crossterm 实现跨平台终端操作
- 支持全屏模式
- 处理终端大小变化

### 4.5 timer.rs - 时间控制

**职责**：管理执行时间间隔

**核心功能**：

```rust
pub struct IntervalTimer {
    interval: Duration,
    precise: bool,
    last_run: Option<Instant>,
}

impl IntervalTimer {
    /// 等待下一次执行
    pub async fn wait_next(&mut self) {
        if self.precise {
            self.wait_precise().await;
        } else {
            self.wait_simple().await;
        }
    }
    
    /// 精确等待（补偿执行时间）
    async fn wait_precise(&mut self) {
        // 计算实际等待时间
        // 补偿命令执行时间
    }
    
    /// 简单等待（固定间隔）
    async fn wait_simple(&mut self) {
        tokio::time::sleep(self.interval).await;
    }
}
```

**精确模式**：
- 补偿命令执行时间
- 保持稳定的执行频率
- 避免时间漂移

### 4.6 runner.rs - 主运行器

**职责**：协调整个程序的执行流程

**核心流程**：

```rust
pub struct WatchRunner {
    config: Config,
    executor: CommandExecutor,
    differ: OutputDiffer,
    display: DisplayManager,
    timer: IntervalTimer,
}

impl WatchRunner {
    /// 运行主循环
    pub async fn run(&mut self) -> i32 {
        // 初始化终端
        // 进入主循环
        loop {
            // 1. 执行命令
            let output = self.executor.execute(&self.config.command).await;
            
            // 2. 检测变化
            let changes = self.differ.diff(&old_output, &output.stdout);
            
            // 3. 显示输出
            self.display.render(&output, &changes)?;
            
            // 4. 检查退出条件
            if self.should_exit(&output, &changes) {
                break;
            }
            
            // 5. 等待下一次执行
            self.timer.wait_next().await;
            
            // 6. 处理用户输入
            if self.handle_input()? {
                break;
            }
        }
        
        // 清理终端
        // 返回退出码
    }
    
    /// 检查是否应该退出
    fn should_exit(&self, output: &CommandOutput, changes: &[Change]) -> bool {
        match &self.config.exit_condition {
            ExitCondition::UserInterrupt => false,
            ExitCondition::OnError => output.exit_code != 0,
            ExitCondition::OnChange => !changes.is_empty(),
            ExitCondition::OnNoChange(n) => self.check_no_change(*n),
        }
    }
}
```

## 5. Rust 优势体现

### 5.1 类型安全

**问题**：C 语言中配置使用全局变量和标志位，容易出错

**Rust 解决方案**：使用强类型配置结构
```rust
pub struct Config {
    pub interval: f64,  // 类型明确
    pub diff_mode: Option<DiffMode>,  // 可选值明确
    pub exit_condition: ExitCondition,  // 枚举保证有效性
}
```

### 5.2 异步编程

**Rust 解决方案**：使用 tokio 异步运行时
```rust
pub async fn execute(&self, command: &[String]) -> Result<CommandOutput, ExecuteError> {
    let output = tokio::process::Command::new(&command[0])
        .args(&command[1..])
        .output()
        .await?;
    // 非阻塞执行
}
```

### 5.3 内存安全

**Rust 保证**：
- 所有权系统防止悬垂指针
- 借用检查器防止数据竞争
- 无需手动内存管理

### 5.4 错误处理

**Rust 解决方案**：使用 `Result` 类型
```rust
pub enum WatchError {
    ExecuteError(String),
    DisplayError(String),
    TerminalError(String),
    ConfigError(String),
}

impl std::error::Error for WatchError {}
```

## 6. 性能优化

### 6.1 高效的差异检测

- 使用增量比较算法
- 缓存上一次输出
- 仅比较变化的行

### 6.2 异步 I/O

- 命令执行不阻塞主线程
- 并发处理用户输入和命令执行
- 高效的事件循环

### 6.3 终端优化

- 最小化终端操作
- 批量更新屏幕内容
- 使用终端缓冲区

## 7. 测试策略

### 7.1 单元测试

```rust
#[test]
fn test_diff_no_changes() {
    let differ = OutputDiffer::new(DiffMode::Temporary);
    let old = "line1\nline2\n";
    let new = "line1\nline2\n";
    assert!(!differ.has_changes(old, new));
}

#[test]
fn test_diff_with_changes() {
    let differ = OutputDiffer::new(DiffMode::Temporary);
    let old = "line1\nline2\n";
    let new = "line1\nline3\n";
    assert!(differ.has_changes(old, new));
}
```

### 7.2 集成测试

- 执行简单命令并验证输出
- 测试各种退出条件
- 测试颜色和高亮功能

### 7.3 兼容性测试

```bash
# 比较输出格式
diff <(watch -n 1 -t date) <(target/release/watch -n 1 -t date)
```

## 8. 使用示例

### 8.1 基本监控

```bash
# 监控磁盘使用情况
watch df -h

# 监控进程
watch "ps aux | grep nginx"

# 监控日志文件
watch tail /var/log/syslog
```

### 8.2 高级用法

```bash
# 高亮变化，每秒更新
watch -d -n 1 "netstat -an | grep ESTABLISHED | wc -l"

# 输出变化时退出
watch -g "cat /tmp/status"

# 精确时间间隔
watch -p -n 0.5 date +%s.%N
```

## 9. 依赖关系

### 9.1 Cargo.toml

```toml
[package]
name = "watch"
version = "0.1.0"
edition = "2021"
license = "GPL-2.0-or-later"

[dependencies]
tokio = { version = "1.0", features = ["full"] }
crossterm = "0.27"
libc = "0.2"
```

### 9.2 依赖说明

- **tokio**：异步运行时（命令执行、时间控制）
- **crossterm**：跨平台终端操作（显示、输入处理）
- **libc**：系统调用接口（进程管理）

## 10. 实现计划

### Phase 0: 项目初始化（1 天）
- 创建项目结构
- 配置依赖
- 编写基础文档

### Phase 1: 核心类型定义（1 天）
- 实现 Config 结构
- 实现枚举类型
- 编写类型测试

### Phase 2: 命令执行（2 天）
- 实现 CommandExecutor
- 支持 shell 和 direct 模式
- 输出捕获和错误处理

### Phase 3: 终端控制（2 天）
- 实现 DisplayManager
- 终端初始化和清理
- 全屏显示和标题栏

### Phase 4: 差异检测（2 天）
- 实现 OutputDiffer
- 差异算法
- 高亮逻辑

### Phase 5: 主循环（2 天）
- 实现 WatchRunner
- 事件循环
- 退出条件处理

### Phase 6: CLI 和集成（1 天）
- 命令行解析
- 配置构建
- 集成测试

**预计总工时**: 11 天
**核心代码量**: ~2,000 行
**测试代码量**: ~800 行

## 11. 验收标准

✅ **功能完整性**
- 支持所有命令行选项
- 正确的退出条件处理
- 完整的颜色和高亮支持

✅ **兼容性**
- 与 procps-ng 输出一致
- 退出码一致
- 行为特性一致

✅ **质量标准**
- 测试覆盖率 > 80%
- 无 clippy 警告
- 通过所有集成测试

## 12. 总结

### 12.1 架构优势

1. **类型安全**：编译时捕获错误
2. **异步高效**：非阻塞执行，精确时间控制
3. **内存安全**：无内存泄漏、无数据竞争
4. **可维护**：清晰的模块划分，易于扩展
5. **跨平台**：使用 crossterm 支持多平台

### 12.2 Rust 特性利用

- ✅ 异步编程（tokio）
- ✅ 枚举和模式匹配
- ✅ Result 类型错误处理
- ✅ 所有权系统
- ✅ 零成本抽象
- ✅ Trait 系统

### 12.3 代码质量

- **简洁性**：~2,000 行核心代码
- **可读性**：清晰的命名和结构
- **可维护性**：低耦合高内聚
- **可扩展性**：易于添加新功能

---

**文档版本**: 1.0  
**最后更新**: 2024-12-01  
**状态**: ✅ 设计完成，待实现