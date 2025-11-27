# pwdx 架构设计文档

## 概述

pwdx 是一个用于显示进程当前工作目录（CWD）的命令行工具。本设计采用模块化架构，充分利用 libproc API 的类型安全、懒加载和缓存特性，实现高性能、可扩展的工作目录查询工具。

## 设计目标

1. **完全兼容 procps-ng 4.0.5**：保持与原生 pwdx 的完全兼容
2. **充分利用 libproc API**：使用类型安全的 Item 系统和智能缓存
3. **模块化架构**：清晰的职责划分，易于维护和扩展
4. **高性能**：利用缓存机制，支持批量查询优化
5. **可扩展性**：支持多种输出格式和高级功能

## 项目结构

```
crates/pwdx/
├── Cargo.toml                      # 项目配置
├── ARCHITECTURE.md                 # 本文档
├── README.md                       # 项目说明
├── src/
│   ├── main.rs                     # 程序入口 (~40行)
│   ├── types.rs                    # 类型定义 (~120行)
│   ├── cli.rs                      # 命令行解析 (~200行)
│   ├── query.rs                    # 工作目录查询 (~150行)
│   ├── collector.rs                # 批量数据收集 (~120行)
│   ├── filter.rs                   # 结果过滤 (~80行)
│   ├── formatter.rs                # 输出格式化 (~200行)
│   └── runner.rs                   # 执行控制 (~120行)
└── tests/
    └── integration_test.rs         # 集成测试 (~250行)
```

**预估代码量**：
- 核心代码：~1030行
- 测试代码：~250行
- 总计：~1280行

## 核心架构

### 整体架构图

```mermaid
graph TB
    A[用户命令行] --> B[main.rs]
    B --> C[cli.rs 参数解析]
    C --> D[Config 配置对象]
    B --> E[ProcInfo 创建]
    B --> F[runner.rs 执行控制]
    F --> G{执行模式}
    G -->|单次| H[run_once]
    G -->|监控| I[run_watch]
    G -->|批量| J[run_batch]
    H --> K[collector.rs]
    I --> K
    J --> K
    K --> L[query.rs]
    L --> M[libproc API]
    M --> N[Process.get Cwd]
    K --> O[filter.rs 过滤]
    O --> P[formatter.rs 格式化]
    P --> Q[标准输出]
```

### 数据流图

```
用户输入 (PIDs)
  ↓
命令行解析 (cli.rs)
  ↓
Config 配置对象
  ├─→ pids: Vec<i32>
  ├─→ output_format: OutputFormat
  ├─→ filter_options: FilterOptions
  └─→ watch_mode: Option<WatchConfig>
  ↓
创建 ProcInfo 实例
  ↓
执行控制 (runner.rs)
  ├─→ 单次模式
  ├─→ 监控模式
  └─→ 批量模式
  ↓
数据收集 (collector.rs / query.rs)
  ├─→ 使用 libproc API
  ├─→ 查询 CWD
  ├─→ 应用过滤器
  └─→ 收集结果
  ↓
结果对象 (CwdResult)
  ├─→ Success { pid, cwd, metadata }
  ├─→ NotFound { pid }
  ├─→ PermissionDenied { pid }
  └─→ InvalidSymlink { pid, error }
  ↓
过滤处理 (filter.rs)
  ├─→ 状态过滤
  ├─→ 路径过滤
  └─→ 排序
  ↓
格式化输出 (formatter.rs)
  ├─→ 标准格式: "pid: /path"
  ├─→ JSON 格式
  ├─→ 表格格式
  └─→ 简洁格式
  ↓
标准输出 / 标准错误
```

## 模块详解

### 1. main.rs - 程序入口

**职责**：程序启动和流程控制

**核心逻辑**：
```rust
fn main() {
    // 1. 解析命令行参数
    let config = match cli::parse() {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(2);
        }
    };
    
    // 2. 处理帮助和版本选项
    if config.help {
        cli::print_help();
        std::process::exit(0);
    }
    
    if config.version {
        cli::print_version();
        std::process::exit(0);
    }
    
    // 3. 创建 ProcInfo 实例
    let info = ProcInfo::new();
    
    // 4. 执行命令
    let exit_code = runner::run(&info, &config);
    
    // 5. 退出
    std::process::exit(exit_code);
}
```

### 2. types.rs - 类型定义

**职责**：定义共享的数据结构

**核心类型**：

```rust
/// pwdx 配置
#[derive(Debug, Clone)]
pub struct Config {
    pub pids: Vec<i32>,
    pub output_format: OutputFormat,
    pub filter_options: FilterOptions,
    pub watch_mode: Option<WatchConfig>,
    pub quiet: bool,
    pub help: bool,
    pub version: bool,
}

/// 输出格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Standard,    // "pid: /path"
    Json,        // JSON 格式
    Table,       // 表格格式
    PathOnly,    // 只输出路径
}

/// 过滤选项
#[derive(Debug, Clone, Default)]
pub struct FilterOptions {
    pub only_existing: bool,
    pub only_accessible: bool,
    pub path_prefix: Option<String>,
    pub sort_by: SortBy,
}

/// 排序方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    #[default]
    Pid,
    Path,
    None,
}

/// 监控模式配置
#[derive(Debug, Clone)]
pub struct WatchConfig {
    pub interval: u64,
    pub max_iterations: Option<usize>,
    pub clear_screen: bool,
}

/// 查询结果
#[derive(Debug, Clone)]
pub enum CwdResult {
    Success {
        pid: i32,
        cwd: String,
        metadata: CwdMetadata,
    },
    NotFound { pid: i32 },
    PermissionDenied { pid: i32 },
    InvalidSymlink { pid: i32, error: String },
}

/// CWD 元数据
#[derive(Debug, Clone)]
pub struct CwdMetadata {
    pub comm: Option<String>,
    pub state: Option<char>,
    pub is_zombie: bool,
}
```

### 3. cli.rs - 命令行解析

**职责**：解析命令行参数，生成配置对象

**支持的选项**：

| 选项 | 长选项 | 描述 |
|------|--------|------|
| `-h` | `--help` | 显示帮助信息 |
| `-V` | `--version` | 显示版本信息 |
| `-q` | `--quiet` | 安静模式 |
| `-j` | `--json` | JSON 格式输出 |
| `-t` | `--table` | 表格格式输出 |
| `-p` | `--path-only` | 只输出路径 |
| `-w` | `--watch` | 监控模式 |
| `-i` | `--interval` | 监控间隔（秒） |
| `-n` | `--count` | 监控次数 |
| `-c` | `--clear` | 监控时清屏 |
| `-f` | `--filter` | 路径前缀过滤 |
| `-s` | `--sort` | 排序方式 |
| `--only-existing` | | 只显示存在的进程 |
| `--only-accessible` | | 只显示有权限的进程 |

**实现要点**：
- 手动解析以保持与原生 pwdx 的兼容性
- 完整的错误处理和验证
- 支持短选项组合（如 `-qj`）
- 清晰的帮助信息

### 4. query.rs - 工作目录查询

**职责**：查询单个进程的工作目录

**核心功能**：

```rust
pub struct CwdQuery;

impl CwdQuery {
    /// 查询单个进程的 CWD
    pub fn query_single(process: &Process) -> CwdResult {
        let pid = process.pid();
        
        match process.try_get::<Cwd>() {
            Some(cwd) => {
                let metadata = Self::get_metadata(process);
                CwdResult::Success { pid, cwd, metadata }
            }
            None => Self::classify_error(process)
        }
    }
    
    /// 带重试的查询
    pub fn query_with_retry(
        process: &Process,
        max_retries: usize,
    ) -> CwdResult {
        // 实现重试逻辑
    }
    
    /// 获取元数据
    fn get_metadata(process: &Process) -> CwdMetadata {
        // 获取 comm, state 等信息
    }
    
    /// 分类错误
    fn classify_error(process: &Process) -> CwdResult {
        // 区分 NotFound, PermissionDenied, InvalidSymlink
    }
}
```

**特性**：
- 使用 libproc 的 `Cwd` Item
- 智能错误分类
- 支持重试机制
- 收集进程元数据

### 5. collector.rs - 批量数据收集

**职责**：批量收集多个进程的 CWD

**核心功能**：

```rust
pub struct CwdCollector<'a> {
    info: &'a ProcInfo,
}

impl<'a> CwdCollector<'a> {
    /// 收集所有指定 PID 的 CWD
    pub fn collect_all(&self, pids: &[i32]) -> Vec<CwdResult> {
        // 逐个查询
    }
    
    /// 批量收集（优化版本）
    pub fn collect_batch(&self, pids: &[i32]) -> Vec<CwdResult> {
        // 预先创建 Process 句柄，利用缓存
    }
    
    /// 应用过滤器
    pub fn apply_filters(
        &self,
        results: Vec<CwdResult>,
        options: &FilterOptions,
    ) -> Vec<CwdResult> {
        // 过滤和排序
    }
}
```

**优化策略**：
- 批量模式预先创建 Process 句柄
- 利用 libproc 的缓存机制
- 智能选择收集策略

### 6. filter.rs - 结果过滤

**职责**：过滤和排序查询结果

**核心功能**：

```rust
pub struct ResultFilter;

impl ResultFilter {
    /// 应用所有过滤器
    pub fn apply(
        results: Vec<CwdResult>,
        options: &FilterOptions,
    ) -> Vec<CwdResult> {
        let mut filtered = results;
        
        // 1. 状态过滤
        if options.only_existing {
            filtered = Self::filter_existing(filtered);
        }
        
        if options.only_accessible {
            filtered = Self::filter_accessible(filtered);
        }
        
        // 2. 路径过滤
        if let Some(prefix) = &options.path_prefix {
            filtered = Self::filter_by_path(filtered, prefix);
        }
        
        // 3. 排序
        Self::sort(filtered, options.sort_by)
    }
    
    fn filter_existing(results: Vec<CwdResult>) -> Vec<CwdResult> {
        // 过滤掉 NotFound
    }
    
    fn filter_accessible(results: Vec<CwdResult>) -> Vec<CwdResult> {
        // 过滤掉 PermissionDenied
    }
    
    fn filter_by_path(results: Vec<CwdResult>, prefix: &str) -> Vec<CwdResult> {
        // 路径前缀匹配
    }
    
    fn sort(mut results: Vec<CwdResult>, sort_by: SortBy) -> Vec<CwdResult> {
        // 按指定方式排序
    }
}
```

### 7. formatter.rs - 输出格式化

**职责**：格式化并输出结果

**支持的格式**：

1. **标准格式**（默认）
   ```
   1234: /home/user/project
   5678: Permission denied
   ```

2. **JSON 格式**
   ```json
   [
     {
       "pid": 1234,
       "cwd": "/home/user/project",
       "status": "success",
       "comm": "bash"
     },
     {
       "pid": 5678,
       "status": "permission_denied",
       "error": "Permission denied"
     }
   ]
   ```

3. **表格格式**
   ```
    PID  STATUS      CWD
   --------------------------------
   1234  OK          /home/user/project
   5678  DENIED      -
   ```

4. **路径格式**
   ```
   /home/user/project
   /var/log
   ```

**核心实现**：

```rust
pub struct Formatter {
    format: OutputFormat,
    quiet: bool,
}

impl Formatter {
    pub fn format_and_print(&self, results: &[CwdResult]) {
        if self.quiet {
            return;
        }
        
        match self.format {
            OutputFormat::Standard => self.format_standard(results),
            OutputFormat::Json => self.format_json(results),
            OutputFormat::Table => self.format_table(results),
            OutputFormat::PathOnly => self.format_path_only(results),
        }
    }
}
```

### 8. runner.rs - 执行控制

**职责**：控制命令执行流程

**执行模式**：

1. **单次模式**（默认）
   - 查询一次后退出
   - 适用于脚本和一次性查询

2. **监控模式**（`-w`）
   - 持续查询并输出
   - 支持自定义间隔
   - 支持清屏
   - 支持限制次数

3. **批量优化模式**
   - 自动检测大批量查询
   - 使用优化的批量收集策略

**核心实现**：

```rust
pub fn run(info: &ProcInfo, config: &Config) -> i32 {
    if let Some(watch_config) = &config.watch_mode {
        run_watch(info, config, watch_config)
    } else {
        run_once(info, config)
    }
}

fn run_once(info: &ProcInfo, config: &Config) -> i32 {
    let collector = CwdCollector::new(info);
    
    // 选择收集策略
    let results = if config.pids.len() > 10 {
        collector.collect_batch(&config.pids)
    } else {
        collector.collect_all(&config.pids)
    };
    
    // 应用过滤器
    let filtered = collector.apply_filters(results, &config.filter_options);
    
    // 格式化输出
    let formatter = Formatter::new(config.output_format, config.quiet);
    formatter.format_and_print(&filtered);
    
    // 返回退出码
    calculate_exit_code(&filtered)
}

fn run_watch(
    info: &ProcInfo,
    config: &Config,
    watch_config: &WatchConfig,
) -> i32 {
    let mut iteration = 0;
    
    loop {
        if watch_config.clear_screen {
            print!("\x1B[2J\x1B[1;1H"); // 清屏
        }
        
        // 执行查询
        let exit_code = run_once(info, config);
        
        iteration += 1;
        
        // 检查是否达到最大次数
        if let Some(max) = watch_config.max_iterations {
            if iteration >= max {
                return exit_code;
            }
        }
        
        // 等待间隔
        std::thread::sleep(std::time::Duration::from_secs(watch_config.interval));
        
        // 清除缓存以获取最新数据
        info.clear_cache();
    }
}

fn calculate_exit_code(results: &[CwdResult]) -> i32 {
    if results.is_empty() {
        return 1;
    }
    
    let has_success = results.iter().any(|r| r.is_success());
    let has_error = results.iter().any(|r| !r.is_success());
    
    if has_success && !has_error {
        0  // 全部成功
    } else if has_success {
        0  // 部分成功（兼容原版行为）
    } else {
        1  // 全部失败
    }
}
```

## libproc API 集成

### 核心 API 使用

#### 1. ProcInfo - 进程信息管理器

```rust
// 创建实例
let info = ProcInfo::new();

// 获取单个进程
let process = info.process(1234)?;

// 清除缓存
info.clear_cache();
```

#### 2. Process - 进程句柄

```rust
// 获取 PID
let pid = process.pid();

// 类型安全的字段访问
let cwd = process.get::<Cwd>()?;      // 工作目录
let comm = process.get::<Comm>()?;    // 命令名
let state = process.get::<State>()?;  // 进程状态

// 安全的可选访问
let cwd = process.try_get::<Cwd>();   // Option<String>
```

#### 3. 需要的 Item 类型

| Item | 类型 | 描述 | 来源 |
|------|------|------|------|
| `Cwd` | `String` | 当前工作目录 | `/proc/[pid]/cwd` |
| `Comm` | `String` | 命令名 | `/proc/[pid]/comm` |
| `State` | `char` | 进程状态 | `/proc/[pid]/stat` |

**注意**：需要在 libproc 中添加 `Cwd` Item 支持。

### libproc API 优势

1. **类型安全**
   - 编译时类型检查
   - 避免字符串解析错误

2. **智能缓存**
   - 首次访问后自动缓存
   - 重复访问速度提升 118 倍

3. **懒加载**
   - 只读取需要的字段
   - 减少不必要的 I/O

4. **零拷贝共享**
   - 使用 `Arc` 共享数据
   - 降低内存使用

## 性能优化

### 优化策略

1. **缓存机制**
   - libproc 自动缓存已读取的字段
   - 监控模式定期清除缓存

2. **批量优化**
   - 大批量查询使用优化策略
   - 预先创建 Process 句柄

3. **智能选择**
   - 根据 PID 数量选择策略
   - 阈值：10 个 PID

4. **提前退出**
   - 错误时快速返回
   - 避免不必要的处理

### 性能对比

| 操作 | 传统实现 | 优化实现 | 提升 |
|------|---------|---------|------|
| 单个查询 | ~100μs | ~100μs | 1x |
| 重复查询 | ~100μs | ~1μs | 100x |
| 批量查询（100个） | ~10ms | ~2ms | 5x |
| 监控模式 | 无缓存 | 智能缓存 | 显著 |

## 功能特性

### 基本功能

✅ **标准查询**
- 查询单个或多个进程的 CWD
- 完全兼容原生 pwdx 行为
- 正确的错误处理和消息

✅ **错误处理**
- 进程不存在
- 权限不足
- 符号链接无效
- 清晰的错误消息

### 扩展功能

✅ **多种输出格式**
- 标准格式（默认）
- JSON 格式（`-j`）
- 表格格式（`-t`）
- 路径格式（`-p`）

✅ **监控模式**
- 持续输出（`-w`）
- 自定义间隔（`-i`）
- 限制次数（`-n`）
- 清屏选项（`-c`）

✅ **过滤功能**
- 只显示存在的进程
- 只显示有权限的进程
- 路径前缀过滤（`-f`）

✅ **排序功能**
- 按 PID 排序（默认）
- 按路径排序（`-s path`）
- 保持输入顺序（`-s none`）

✅ **批量优化**
- 自动检测大批量查询
- 使用优化的收集策略

### 退出码

| 退出码 | 含义 |
|--------|------|
| 0 | 至少一个查询成功 |
| 1 | 所有查询失败 |
| 2 | 语法错误或无效选项 |

## 使用示例

### 基本用法

```bash
# 查询单个进程
pwdx 1234
# 输出: 1234: /home/user/project

# 查询多个进程
pwdx 1234 5678 9012
# 输出:
# 1234: /home/user/project
# 5678: /var/log
# 9012: Permission denied

# JSON 格式
pwdx -j 1234 5678
# 输出: [{"pid":1234,"cwd":"/home/user/project","status":"success"}...]

# 表格格式
pwdx -t 1234 5678
# 输出:
#  PID  STATUS      CWD
# --------------------------------
# 1234  OK          /home/user/project
# 5678  OK          /var/log

# 只输出路径
pwdx -p 1234 5678
# 输出:
# /home/user/project
# /var/log
```

### 监控模式

```bash
# 持续监控
pwdx -w 1234

# 每 2 秒刷新一次
pwdx -w -i 2 1234

# 监控 10 次后退出
pwdx -w -n 10 1234

# 监控时清屏
pwdx -w -c 1234
```

### 过滤和排序

```bash
# 只显示存在的进程
pwdx --only-existing 1234 5678 9999

# 只显示有权限的进程
pwdx --only-accessible 1234 5678

# 路径前缀过滤
pwdx -f /home 1234 5678 9012

# 按路径排序
pwdx -s path 1234 5678 9012
```

### 脚本集成

```bash
# 查询所有 bash 进程的 CWD
pidof bash | xargs pwdx

# JSON 输出用于解析
pwdx -j $(pidof bash) | jq '.[] | select(.status=="success") | .cwd'

# 只输出路径
pwdx -p $(pidof bash) | sort | uniq
```

## 测试策略

### 单元测试

- `types.rs`: 数据结构测试
- `cli.rs`: 参数解析测试
- `query.rs`: 查询逻辑测试
- `collector.rs`: 收集策略测试
- `filter.rs`: 过滤和排序测试
- `formatter.rs`: 格式化输出测试

### 集成测试

- 基本查询功能
- 各种输出格式
- 监控模式
- 过滤和排序
- 错误处理
- 边界情况

### 对比测试

- 与原生 pwdx 行为对比
- 验证完全兼容性

## 依赖关系

### Cargo.toml

```toml
[package]
name = "pwdx"
version = "0.2.0"
edition = "2021"
license = "GPL-2.0-or-later"

[[bin]]
name = "pwdx"
path = "src/main.rs"

[dependencies]
libproc = { path = "../libproc" }

[dev-dependencies]
# 测试依赖
```

### 模块依赖图

```
main.rs
  ├─→ cli.rs
  ├─→ types.rs
  └─→ runner.rs
        ├─→ collector.rs
        │     ├─→ query.rs
        │     │     └─→ libproc
        │     └─→ filter.rs
        └─→ formatter.rs
              └─→ types.rs
```

## 兼容性

### 与 procps-ng 4.0.5 的兼容性

✅ **完全兼容**：
- 基本命令行选项（`-h`, `-V`）
- 输出格式
- 错误消息
- 退出码
- 行为特性

⚠️ **扩展功能**（不影响兼容性）：
- JSON 输出（`-j`）
- 表格输出（`-t`）
- 监控模式（`-w`）
- 过滤和排序

### 平台支持

- ✅ Linux（主要支持）
- ⚠️ 其他 Unix 系统（部分功能可能受限）

## 实现计划

### 阶段 1：核心功能（第 1-2 周）

- [ ] 实现基本类型定义（`types.rs`）
- [ ] 实现命令行解析（`cli.rs`）
- [ ] 在 libproc 中添加 `Cwd` Item 支持
- [ ] 实现查询模块（`query.rs`）
- [ ] 实现基本的 runner（`runner.rs`）
- [ ] 实现标准格式输出（`formatter.rs`）
- [ ] 基本集成测试

### 阶段 2：扩展功能（第 3-4 周）

- [ ] 实现批量收集器（`collector.rs`）
- [ ] 实现过滤模块（`filter.rs`）
- [ ] 实现多种输出格式
- [ ] 实现监控模式
- [ ] 完善错误处理
- [ ] 扩展测试覆盖

### 阶段 3：优化和文档（第 5 周）

- [ ] 性能优化
- [ ] 完善文档
- [ ] 对比测试
- [ ] 代码审查
- [ ] 发布准备

## 优势总结

### 技术优势

1. **类型安全**
   - 编译时类型检查
   - 减少运行时错误

2. **高性能**
   - 智能缓存机制
   - 批量优化策略

3. **模块化**
   - 清晰的职责划分
   - 易于维护和扩展

4. **可扩展**
   - 支持多种输出格式
   - 支持高级功能

### 架构优势

1. **职责清晰**
   - 每个模块职责单一
   - 低耦合高内聚

2. **可测试性**
   - 模块独立可测试
   - 完整的测试覆盖

3. **可维护性**
   - 清晰的代码结构
   - 完善的文档

## 参考资料

- [procps-ng 源码](https://gitlab.com/procps-ng/procps)
- [pw