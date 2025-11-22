# PS 新架构代码结构示例

本文档展示新架构的核心代码结构和接口定义，作为实现的参考。

## 1. 目录结构

```
crates/ps/
├── Cargo.toml
├── ARCHITECTURE.md           # 架构设计文档
├── IMPLEMENTATION_PLAN.md    # 实现计划
├── NEW_STRUCTURE.md          # 本文档
├── src/
│   ├── main.rs              # 程序入口
│   ├── lib.rs               # 库入口（用于测试）
│   │
│   ├── cli/                 # CLI 层
│   │   ├── mod.rs
│   │   ├── args.rs          # 参数定义
│   │   ├── parser.rs        # 参数解析
│   │   ├── validator.rs     # 参数验证
│   │   └── help.rs          # 帮助信息
│   │
│   ├── config/              # 配置层
│   │   ├── mod.rs
│   │   ├── builder.rs       # 配置构建器
│   │   ├── selection.rs     # 选择配置
│   │   ├── format.rs        # 格式配置
│   │   ├── sort.rs          # 排序配置
│   │   └── output.rs        # 输出配置
│   │
│   ├── domain/              # 领域层
│   │   ├── mod.rs
│   │   ├── process.rs       # 进程模型
│   │   ├── selector.rs      # 选择器
│   │   ├── sorter.rs        # 排序器
│   │   ├── formatter.rs     # 格式化器
│   │   └── filter.rs        # 过滤器
│   │
│   ├── collector/           # 数据采集层
│   │   ├── mod.rs
│   │   ├── process.rs       # 进程收集器
│   │   ├── thread.rs        # 线程收集器
│   │   ├── mapper.rs        # 数据映射器
│   │   └── cache.rs         # 数据缓存
│   │
│   ├── renderer/            # 渲染层
│   │   ├── mod.rs
│   │   ├── table.rs         # 表格渲染器
│   │   ├── column.rs        # 列定义
│   │   ├── layout.rs        # 布局管理
│   │   └── style.rs         # 样式定义
│   │
│   └── app/                 # 应用层
│       ├── mod.rs
│       ├── runner.rs        # 应用运行器
│       ├── pipeline.rs      # 处理管道
│       └── error.rs         # 错误处理
│
└── tests/                   # 集成测试
    ├── cli_tests.rs
    ├── compatibility_tests.rs
    └── performance_tests.rs
```

## 2. 核心类型定义

### 2.1 CLI 层 (`cli/args.rs`)

```rust
/// 原始命令行参数
#[derive(Debug, Clone)]
pub struct RawArgs {
    pub args: Vec<String>,
}

/// 解析后的参数
#[derive(Debug, Clone)]
pub struct ParsedArgs {
    /// 选择相关参数
    pub selection: SelectionArgs,
    /// 格式相关参数
    pub format: FormatArgs,
    /// 排序相关参数
    pub sort: SortArgs,
    /// 输出相关参数
    pub output: OutputArgs,
    /// 特殊命令
    pub special: Option<SpecialCommand>,
}

/// 选择参数
#[derive(Debug, Clone, Default)]
pub struct SelectionArgs {
    pub all: bool,              // -A, -e
    pub all_with_tty: bool,     // -a
    pub all_no_leaders: bool,   // -d
    pub deselect: bool,         // -N, --deselect
    pub pids: Vec<i32>,         // -p, --pid
    pub ppids: Vec<i32>,        // --ppid
    pub quick_pids: Vec<i32>,   // -q, --quick-pid
    pub sids: Vec<i32>,         // -s, --sid
    pub ttys: Vec<String>,      // -t, --tty
    pub users: Vec<String>,     // -u, --user
    pub real_users: Vec<String>,// -U, --User
    pub groups: Vec<String>,    // -g, --group
    pub real_groups: Vec<String>,// -G, --Group
    pub commands: Vec<String>,  // -C
    pub bsd_flags: BsdFlags,    // a, x, r, t 等
}

/// BSD 风格标志
#[derive(Debug, Clone, Default)]
pub struct BsdFlags {
    pub a: bool,  // 所有有 TTY 的进程
    pub x: bool,  // 所有进程
    pub r: bool,  // 只显示运行中的进程
    pub t: bool,  // 当前 TTY 的进程
}

/// 格式参数
#[derive(Debug, Clone, Default)]
pub struct FormatArgs {
    pub long: bool,             // -l
    pub full: bool,             // -f
    pub extra_full: bool,       // -F
    pub user_oriented: bool,    // -u
    pub jobs: bool,             // -j
    pub signal: bool,           // -s
    pub vm: bool,               // -v
    pub threads: ThreadsFormat, // -L, -m, -T
    pub custom_format: Option<String>, // -o, --format
    pub bsd_personality: bool,  // BSD 风格格式
}

/// 线程格式
#[derive(Debug, Clone, Default)]
pub enum ThreadsFormat {
    #[default]
    None,
    ShowLwp,      // -L
    ShowThreads,  // -m
    ShowSpid,     // -T
}

/// 排序参数
#[derive(Debug, Clone, Default)]
pub struct SortArgs {
    pub keys: Vec<SortKey>,
}

#[derive(Debug, Clone)]
pub struct SortKey {
    pub field: String,
    pub descending: bool,
}

/// 输出参数
#[derive(Debug, Clone, Default)]
pub struct OutputArgs {
    pub no_header: bool,        // --no-headers
    pub width: Option<usize>,   // --width
    pub columns: Option<usize>, // --cols
}

/// 特殊命令
#[derive(Debug, Clone)]
pub enum SpecialCommand {
    Help(Option<String>),       // --help [section]
    Version,                    // --version
    ShowFormatSpecifiers,       // L
}
```

### 2.2 Config 层 (`config/mod.rs`)

```rust
/// PS 完整配置
#[derive(Debug, Clone)]
pub struct PsConfig {
    pub selection: SelectionConfig,
    pub format: FormatConfig,
    pub sort: SortConfig,
    pub output: OutputConfig,
}

/// 选择配置
#[derive(Debug, Clone)]
pub struct SelectionConfig {
    pub mode: SelectionMode,
    pub filters: Vec<Box<dyn Filter>>,
    pub negate: bool,
}

/// 选择模式
#[derive(Debug, Clone, PartialEq)]
pub enum SelectionMode {
    /// 默认：当前 TTY 的进程
    CurrentTty,
    /// 所有进程
    All,
    /// 所有有 TTY 的进程
    AllWithTty,
    /// 所有非会话领导者的进程
    AllNoLeaders,
    /// 快速模式（指定 PID）
    Quick(Vec<i32>),
    /// 自定义过滤
    Custom,
}

/// 格式配置
#[derive(Debug, Clone)]
pub struct FormatConfig {
    pub style: FormatStyle,
    pub columns: Vec<ColumnSpec>,
    pub show_threads: bool,
    pub thread_format: ThreadsFormat,
}

/// 格式风格
#[derive(Debug, Clone, PartialEq)]
pub enum FormatStyle {
    Default,
    BsdShort,
    BsdLong,
    SysVLong,
    User,
    Jobs,
    Custom,
}

/// 列规格
#[derive(Debug, Clone)]
pub struct ColumnSpec {
    pub name: String,
    pub header: String,
    pub width: ColumnWidth,
    pub align: Alignment,
    pub extractor: ColumnExtractor,
}

#[derive(Debug, Clone)]
pub enum ColumnWidth {
    Fixed(usize),
    Auto,
    Flexible { min: usize, max: usize },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Alignment {
    Left,
    Right,
}

/// 列提取器（从 Process 提取值）
pub type ColumnExtractor = fn(&Process) -> String;

/// 排序配置
#[derive(Debug, Clone)]
pub struct SortConfig {
    pub keys: Vec<SortSpec>,
}

#[derive(Debug, Clone)]
pub struct SortSpec {
    pub field: SortField,
    pub descending: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SortField {
    Pid,
    Ppid,
    Cpu,
    Memory,
    Time,
    Command,
    User,
    Custom(String),
}

/// 输出配置
#[derive(Debug, Clone)]
pub struct OutputConfig {
    pub show_header: bool,
    pub terminal_width: Option<usize>,
    pub truncate_command: bool,
}
```

### 2.3 Domain 层 (`domain/process.rs`)

```rust
/// 进程领域模型
#[derive(Debug, Clone)]
pub struct Process {
    // 基本信息
    pub pid: i32,
    pub ppid: i32,
    pub pgid: i32,
    pub sid: i32,
    
    // 用户和组
    pub uid: u32,
    pub euid: u32,
    pub gid: u32,
    pub egid: u32,
    pub user: String,
    pub group: String,
    
    // 状态
    pub state: ProcessState,
    pub nice: i32,
    pub priority: i32,
    
    // 时间
    pub start_time: u64,
    pub cpu_time: u64,
    pub cpu_percent: f64,
    
    // 内存
    pub vsize: u64,
    pub rss: u64,
    pub mem_percent: f64,
    
    // TTY
    pub tty_nr: i32,
    pub tty_name: Option<String>,
    
    // 命令
    pub comm: String,
    pub cmdline: Vec<String>,
    pub exe: Option<String>,
    
    // 线程
    pub num_threads: i32,
    pub is_thread: bool,
    pub lwp: Option<i32>,
    
    // 其他
    pub wchan: Option<String>,
    pub flags: u32,
}

/// 进程状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Running,
    Sleeping,
    DiskSleep,
    Zombie,
    Stopped,
    TracingStop,
    Dead,
    Unknown,
}

impl Process {
    /// 是否有 TTY
    pub fn has_tty(&self) -> bool {
        self.tty_nr != 0 || self.tty_name.is_some()
    }
    
    /// 是否是会话领导者
    pub fn is_session_leader(&self) -> bool {
        self.pid == self.sid
    }
    
    /// 是否正在运行
    pub fn is_running(&self) -> bool {
        self.state == ProcessState::Running
    }
    
    /// 获取显示的命令
    pub fn display_command(&self, full: bool) -> String {
        if full && !self.cmdline.is_empty() {
            self.cmdline.join(" ")
        } else {
            self.comm.clone()
        }
    }
}
```

### 2.4 Domain 层 - 选择器 (`domain/selector.rs`)

```rust
/// 进程选择器 trait
pub trait ProcessSelector: Send + Sync {
    fn should_select(&self, process: &Process) -> bool;
    fn name(&self) -> &str;
}

/// 选择所有进程
pub struct AllSelector;

impl ProcessSelector for AllSelector {
    fn should_select(&self, _process: &Process) -> bool {
        true
    }
    
    fn name(&self) -> &str {
        "all"
    }
}

/// 按 TTY 选择
pub struct TtySelector {
    tty_nr: i32,
    tty_name: Option<String>,
}

impl ProcessSelector for TtySelector {
    fn should_select(&self, process: &Process) -> bool {
        if self.tty_nr != 0 && process.tty_nr == self.tty_nr {
            return true;
        }
        if let (Some(ref expected), Some(ref actual)) = (&self.tty_name, &process.tty_name) {
            return expected == actual;
        }
        false
    }
    
    fn name(&self) -> &str {
        "tty"
    }
}

/// 按用户选择
pub struct UserSelector {
    uids: Vec<u32>,
    effective: bool,
}

impl ProcessSelector for UserSelector {
    fn should_select(&self, process: &Process) -> bool {
        let uid = if self.effective { process.euid } else { process.uid };
        self.uids.contains(&uid)
    }
    
    fn name(&self) -> &str {
        if self.effective { "euser" } else { "ruser" }
    }
}

/// 按 PID 选择
pub struct PidSelector {
    pids: Vec<i32>,
}

impl ProcessSelector for PidSelector {
    fn should_select(&self, process: &Process) -> bool {
        self.pids.contains(&process.pid)
    }
    
    fn name(&self) -> &str {
        "pid"
    }
}

/// 组合选择器（OR 逻辑）
pub struct CompositeSelector {
    selectors: Vec<Box<dyn ProcessSelector>>,
}

impl ProcessSelector for CompositeSelector {
    fn should_select(&self, process: &Process) -> bool {
        self.selectors.iter().any(|s| s.should_select(process))
    }
    
    fn name(&self) -> &str {
        "composite"
    }
}

/// 取反选择器
pub struct NegateSelector {
    inner: Box<dyn ProcessSelector>,
}

impl ProcessSelector for NegateSelector {
    fn should_select(&self, process: &Process) -> bool {
        !self.inner.should_select(process)
    }
    
    fn name(&self) -> &str {
        "negate"
    }
}
```

### 2.5 Domain 层 - 排序器 (`domain/sorter.rs`)

```rust
use std::cmp::Ordering;

/// 进程排序器 trait
pub trait ProcessSorter: Send + Sync {
    fn compare(&self, a: &Process, b: &Process) -> Ordering;
}

/// 按 PID 排序
pub struct PidSorter {
    descending: bool,
}

impl ProcessSorter for PidSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.pid.cmp(&b.pid);
        if self.descending { ord.reverse() } else { ord }
    }
}

/// 按 CPU 使用率排序
pub struct CpuSorter {
    descending: bool,
}

impl ProcessSorter for CpuSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        let ord = a.cpu_percent.partial_cmp(&b.cpu_percent)
            .unwrap_or(Ordering::Equal);
        if self.descending { ord.reverse() } else { ord }
    }
}

/// 组合排序器
pub struct CompositeSorter {
    sorters: Vec<Box<dyn ProcessSorter>>,
}

impl ProcessSorter for CompositeSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering {
        for sorter in &self.sorters {
            match sorter.compare(a, b) {
                Ordering::Equal => continue,
                other => return other,
            }
        }
        Ordering::Equal
    }
}
```

### 2.6 Application 层 (`app/pipeline.rs`)

```rust
/// 处理管道
pub struct Pipeline {
    config: PsConfig,
}

impl Pipeline {
    pub fn new(config: PsConfig) -> Self {
        Self { config }
    }
    
    /// 执行完整的处理流程
    pub fn execute(&self) -> Result<(), PsError> {
        // 1. 收集进程数据
        let raw_data = self.collect_processes()?;
        
        // 2. 映射到领域模型
        let processes = self.map_to_domain(raw_data)?;
        
        // 3. 选择进程
        let selected = self.select_processes(processes)?;
        
        // 4. 排序进程
        let sorted = self.sort_processes(selected)?;
        
        // 5. 格式化输出
        let formatted = self.format_processes(&sorted)?;
        
        // 6. 渲染输出
        self.render_output(formatted)?;
        
        Ok(())
    }
    
    fn collect_processes(&self) -> Result<Vec<ProcessData>, PsError> {
        // 使用 Collector 收集数据
        todo!()
    }
    
    fn map_to_domain(&self, data: Vec<ProcessData>) -> Result<Vec<Process>, PsError> {
        // 使用 Mapper 映射数据
        todo!()
    }
    
    fn select_processes(&self, processes: Vec<Process>) -> Result<Vec<Process>, PsError> {
        // 使用 Selector 选择进程
        todo!()
    }
    
    fn sort_processes(&self, processes: Vec<Process>) -> Result<Vec<Process>, PsError> {
        // 使用 Sorter 排序进程
        todo!()
    }
    
    fn format_processes(&self, processes: &[Process]) -> Result<Vec<FormattedRow>, PsError> {
        // 使用 Formatter 格式化进程
        todo!()
    }
    
    fn render_output(&self, rows: Vec<FormattedRow>) -> Result<(), PsError> {
        // 使用 Renderer 渲染输出
        todo!()
    }
}
```

### 2.7 主程序 (`main.rs`)

```rust
use ps::cli;
use ps::config;
use ps::app;

fn main() {
    // 初始化
    libproc::init();
    
    // 解析命令行参数
    let raw_args = cli::RawArgs::from_env();
    let parsed_args = match cli::parse(raw_args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };
    
    // 处理特殊命令
    if let Some(special) = parsed_args.special {
        handle_special_command(special);
        return;
    }
    
    // 验证参数
    if let Err(e) = cli::validate(&parsed_args) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
    
    // 构建配置
    let config = match config::build(parsed_args) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };
    
    // 运行应用
    let app = app::PsApp::new(config);
    if let Err(e) = app.run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn handle_special_command(cmd: cli::SpecialCommand) {
    match cmd {
        cli::SpecialCommand::Help(section) => {
            cli::print_help(section.as_deref());
        }
        cli::SpecialCommand::Version => {
            cli::print_version();
        }
        cli::SpecialCommand::ShowFormatSpecifiers => {
            cli::print_format_specifiers();
        }
    }
}
```

## 3. 关键设计模式

### 3.1 Builder 模式

用于构建复杂的配置对象：

```rust
pub struct ConfigBuilder {
    selection: SelectionConfigBuilder,
    format: FormatConfigBuilder,
    sort: SortConfigBuilder,
    output: OutputConfigBuilder,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn with_selection(mut self, builder: SelectionConfigBuilder) -> Self {
        self.selection = builder;
        self
    }
    
    pub fn build(self) -> Result<PsConfig, ConfigError> {
        Ok(PsConfig {
            selection: self.selection.build()?,
            format: self.format.build()?,
            sort: self.sort.build()?,
            output: self.output.build()?,
        })
    }
}
```

### 3.2 Strategy 模式

用于实现不同的选择、排序和格式化策略：

```rust
// 选择策略
pub trait ProcessSelector {
    fn should_select(&self, process: &Process) -> bool;
}

// 排序策略
pub trait ProcessSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering;
}

// 格式化策略
pub trait ProcessFormatter {
    fn format(&self, process: &Process) -> FormattedRow;
}
```

### 3.3 Pipeline 模式

用于编排处理流程：

```rust
pub struct Pipeline {
    stages: Vec<Box<dyn PipelineStage>>,
}

pub trait PipelineStage {
    fn execute(&self, input: PipelineData) -> Result<PipelineData, PsError>;
}
```

## 4. 测试示例

### 4.1 单元测试

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_pid_selector() {
        let selector = PidSelector { pids: vec![1, 2, 3] };
        let process = Process { pid: 2, ..Default::default() };
        assert!(selector.should_select(&process));
    }
    
    #[test]
    fn test_cpu_sorter() {
        let sorter = CpuSorter { descending: true };
        let p1 = Process { cpu_percent: 10.0, ..Default::default() };
        let p2 = Process { cpu_percent: 20.0, ..Default::default() };
        assert_eq!(sorter.compare(&p1, &p2), Ordering::Greater);
    }
}
```

### 4.2 集成测试

```rust
#[test]
fn test_ps_aux() {
    let args = cli::parse_from_str("ps aux").unwrap();
    let config = config::build(args).unwrap();
    let app = app::PsApp::new(config);
    assert!(app.run().is_ok());
}
```

## 5. 优势总结

1. **清晰的职责分离**：每个模块职责单一
2. **高度可测试**：每个组件都可以独立测试
3. **易于扩展**：添加新功能只需实现相应的 trait
4. **类型安全**：充分利用 Rust 类型系统
5. **性能优化空间大**：清晰的数据流便于优化
6. **代码可读性强**：结构清晰，命名规范
7. **维护成本低**：低耦合高内聚