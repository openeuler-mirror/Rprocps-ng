# 兼容性测试框架

为 procps-ng 工具提供的全面兼容性测试框架，用于测试重新实现的工具与系统原生工具之间的兼容性。

## 目录

- [特性](#特性)
- [快速开始](#快速开始)
  - [静态命令测试](#静态命令测试)
  - [动态命令测试](#动态命令测试)
- [架构设计](#架构设计)
- [使用示例](#使用示例)
  - [静态命令示例](#静态命令示例)
  - [动态命令示例](#动态命令示例)
- [动态命令测试详解](#动态命令测试详解)
- [配置选项](#配置选项)
- [常见问题解答](#常见问题解答)
- [最佳实践](#最佳实践)
- [集成指南](#集成指南)

## 特性

### 静态命令测试

- **通用命令运行器**：执行我们的实现和系统命令
- **灵活的对比模式**：支持精确匹配和过滤匹配的 stdout、stderr、退出码对比
- **过滤规则系统**：内置和自定义过滤规则，用于处理动态值
- **Builder 模式**：流畅的 API 用于构建对比器
- **详细的错误消息**：清晰的兼容性问题报告

### 动态命令测试

- **持续输出捕获**：捕获动态命令（如 watch、top）的多次输出迭代
- **迭代解析**：自动检测和解析输出迭代边界（清屏、光标home等）
- **ANSI 序列处理**：正确处理终端控制序列和屏幕更新
- **灵活配置**：支持时长限制、迭代次数限制和超时控制
- **智能比较**：迭代对应比较，支持时间戳规范化和自定义规范化函数
- **资源管理**：自动清理子进程和文件描述符
- **PTY 支持**：使用伪终端捕获完整的终端输出

## 快速开始

### 静态命令测试

#### 基础用法

```rust
use compat_test::{CommandRunner, Comparator, CompareMode};

// 为你的工具创建命令运行器
let runner = CommandRunner::new("w");

// 运行两个实现
let our_result = runner.run_our(&["-h"]);
let system_result = runner.run_system(&["-h"]).expect("未找到系统命令");

// 创建带过滤规则的对比器
let comparator = Comparator::builder()
    .with_load_average()
    .with_uptime()
    .with_user_count()
    .build();

// 对比结果
let result = comparator.compare(
    &our_result,
    &system_result,
    &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
);

assert!(result.is_success(), "{}", result.error_message("test_name", &["-h"]));
```

### 使用预定义过滤规则

框架提供了常用的过滤规则：

```rust
let comparator = Comparator::builder()
    .with_load_average()    // 过滤 "load average: X.XX, X.XX, X.XX"
    .with_uptime()          // 过滤 "up X days, H:MM"
    .with_user_count()      // 过滤 "N users"
    .with_time_rules()      // 过滤时间和日期模式
    .build();
```

### 自定义过滤规则

添加工具特定的过滤规则：

```rust
use compat_test::{Comparator, FilterRule};

let custom_rule = FilterRule::new(
    "pid",
    r"\b\d+\b",  // 匹配任何数字
    "<PID>",     // 替换文本
).expect("无效模式");

let comparator = Comparator::builder()
    .with_load_average()
    .add_rule(custom_rule)
    .build();
```

### 对比模式

四种对比模式可用：

- `CompareMode::ExitCode`: 对比退出码
- `CompareMode::StdoutExact`: 精确对比标准输出
- `CompareMode::StdoutFiltered`: 过滤对比标准输出（应用过滤规则）
- `CompareMode::StderrExact`: 精确对比标准错误

### 动态命令测试

#### 基础用法

动态命令测试用于测试持续输出并更新显示的命令（如 watch、top、vmstat 等）：

```rust
use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};
use std::time::Duration;

#[test]
fn test_watch_command() {
    let mut comparator = DynamicComparator::new("watch");
    
    // 配置捕获参数
    let config = CaptureConfig {
        max_duration: Duration::from_secs(3),      // 最多捕获3秒
        max_iterations: Some(5),                    // 最多捕获5次迭代
        timeout: Duration::from_secs(10),           // 总超时10秒
        iteration_timeout: Duration::from_secs(2),  // 迭代间隔超时2秒
    };
    
    // 配置比较选项
    let options = ComparisonOptions {
        ignore_timestamps: true,        // 忽略时间戳差异
        normalize_whitespace: false,    // 不规范化空白字符
        custom_normalizer: None,        // 无自定义规范化函数
    };
    
    // 执行动态命令比较
    comparator.compare_dynamic(
        "test_watch",
        &["-n", "1", "date"],
        &config,
        &options,
    );
}
```

#### 使用默认配置

```rust
use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};

#[test]
fn test_with_defaults() {
    let mut comparator = DynamicComparator::new("watch");
    
    // 使用默认配置：
    // - max_duration: 5秒
    // - max_iterations: 10次
    // - timeout: 10秒
    // - iteration_timeout: 2秒
    // - ignore_timestamps: true
    comparator.compare_dynamic(
        "test_default",
        &["-n", "1", "echo", "hello"],
        &CaptureConfig::default(),
        &ComparisonOptions::default(),
    );
}
```

#### 自定义规范化函数

对于包含动态数据的输出，可以使用自定义规范化函数：

```rust
use compat_test::{DynamicComparator, CaptureConfig};

#[test]
fn test_with_normalizer() {
    let mut comparator = DynamicComparator::new("watch");
    
    // 使用自定义规范化函数移除所有数字
    comparator.compare_dynamic_with_normalizer(
        "test_normalized",
        &["-n", "1", "date"],
        &CaptureConfig::default(),
        |output| {
            output.chars()
                .map(|c| if c.is_numeric() { 'X' } else { c })
                .collect()
        },
    );
}
```

### 动态命令示例

#### 示例 1：测试 watch 命令

```rust
use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};
use std::time::Duration;

#[test]
fn test_watch_basic() {
    let mut comparator = DynamicComparator::new("watch");
    
    let config = CaptureConfig {
        max_duration: Duration::from_secs(3),
        max_iterations: Some(5),
        timeout: Duration::from_secs(10),
        iteration_timeout: Duration::from_secs(2),
    };
    
    let options = ComparisonOptions::default();
    
    comparator.compare_dynamic(
        "test_watch_basic",
        &["-n", "1", "echo", "hello"],
        &config,
        &options,
    );
}
```

#### 示例 2：测试 vmstat 命令

```rust
use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};
use std::time::Duration;

#[test]
fn test_vmstat() {
    let mut comparator = DynamicComparator::new("vmstat");
    
    // vmstat 输出包含动态数据，需要规范化
    let config = CaptureConfig {
        max_duration: Duration::from_secs(2),
        max_iterations: Some(3),
        ..Default::default()
    };
    
    comparator.compare_dynamic_with_normalizer(
        "test_vmstat",
        &["1", "3"],  // 每秒输出一次，共3次
        &config,
        |output| {
            // 规范化数字列（保留标题行）
            output.lines()
                .enumerate()
                .map(|(i, line)| {
                    if i < 2 {
                        line.to_string()  // 保留标题行
                    } else {
                        // 替换数字为占位符
                        line.split_whitespace()
                            .map(|s| if s.chars().all(|c| c.is_numeric()) { "N" } else { s })
                            .collect::<Vec<_>>()
                            .join(" ")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        },
    );
}
```

#### 示例 3：处理 ANSI 转义序列

```rust
use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};

#[test]
fn test_with_ansi_sequences() {
    let mut comparator = DynamicComparator::new("watch");
    
    // watch 命令使用 ANSI 序列清屏和定位光标
    // 框架会自动解析这些序列并重建屏幕状态
    let config = CaptureConfig::default();
    let options = ComparisonOptions {
        ignore_timestamps: true,  // 忽略时间戳
        ..Default::default()
    };
    
    comparator.compare_dynamic(
        "test_ansi",
        &["-n", "1", "ls", "-l"],
        &config,
        &options,
    );
}
```

#### 示例 4：自定义迭代限制

```rust
use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};
use std::time::Duration;

#[test]
fn test_custom_limits() {
    let mut comparator = DynamicComparator::new("watch");
    
    // 只捕获前3次迭代
    let config = CaptureConfig {
        max_iterations: Some(3),
        max_duration: Duration::from_secs(10),  // 但最多等待10秒
        ..Default::default()
    };
    
    comparator.compare_dynamic(
        "test_limits",
        &["-n", "0.5", "date"],  // 每0.5秒更新一次
        &config,
        &ComparisonOptions::default(),
    );
}
```

#### 示例 5：错误处理

```rust
use compat_test::{DynamicComparator, CaptureConfig};

#[test]
fn test_command_not_found() {
    let mut comparator = DynamicComparator::new("nonexistent");
    
    // 如果命令不存在，两个实现都应该失败
    // 框架会捕获错误并进行比较
    comparator.compare_dynamic(
        "test_error",
        &["arg"],
        &CaptureConfig::default(),
        &Default::default(),
    );
}
```

## 动态命令测试详解

### 工作原理

动态命令测试框架通过以下步骤工作：

1. **PTY 创建**：为命令创建伪终端（PTY），以捕获完整的终端输出
2. **命令执行**：在 PTY 中启动命令
3. **输出捕获**：使用非阻塞 I/O 持续读取输出
4. **迭代检测**：检测迭代边界（清屏序列、光标 home 等）
5. **ANSI 解析**：解析 ANSI 转义序列并重建屏幕状态
6. **迭代存储**：将每次迭代的原始输出和解析后的输出存储
7. **终止控制**：达到限制时优雅终止命令（SIGTERM -> SIGKILL）
8. **结果比较**：对应比较两个实现的每次迭代

### 迭代边界检测

框架自动检测以下迭代边界：

- **清屏序列**：`ESC[2J`（清除整个屏幕）
- **光标 home**：`ESC[H` 或 `ESC[1;1H`（光标移动到左上角）
- **超时**：一段时间没有新输出（可配置）

### ANSI 序列处理

框架处理常见的 ANSI 转义序列：

- `ESC[2J` - 清屏
- `ESC[H` 或 `ESC[1;1H` - 光标移动到 home
- `ESC[<row>;<col>H` - 光标定位
- `ESC[K` - 清除当前行
- `ESC[<n>A/B/C/D` - 光标上/下/右/左移动

解析后的输出不包含这些序列，只包含最终的屏幕内容。

### 资源管理

框架确保正确的资源清理：

- **子进程**：使用 SIGTERM 优雅终止，必要时使用 SIGKILL
- **文件描述符**：自动关闭 PTY 主端和从端
- **内存**：及时释放输出缓冲区
- **僵尸进程**：确保所有子进程被正确等待

## 配置选项

### CaptureConfig

控制动态命令的捕获行为：

```rust
pub struct CaptureConfig {
    /// 最大捕获时长（从第一次输出开始计时）
    pub max_duration: Duration,
    
    /// 最大迭代次数（None 表示无限制）
    pub max_iterations: Option<usize>,
    
    /// 总超时时间（包括启动和捕获）
    pub timeout: Duration,
    
    /// 迭代间隔超时（多久没有新输出视为完成）
    pub iteration_timeout: Duration,
}
```

默认值：
- `max_duration`: 5秒
- `max_iterations`: 10次
- `timeout`: 10秒
- `iteration_timeout`: 2秒

### ComparisonOptions

控制输出比较行为：

```rust
pub struct ComparisonOptions {
    /// 是否忽略时间戳差异
    pub ignore_timestamps: bool,
    
    /// 是否规范化空白字符
    pub normalize_whitespace: bool,
    
    /// 是否规范化环境特定数据（主机名、用户名、PID等）
    pub normalize_environment_data: bool,
    
    /// 自定义规范化函数
    pub custom_normalizer: Option<Box<dyn Fn(&str) -> String>>,
}
```

默认值：
- `ignore_timestamps`: true
- `normalize_whitespace`: false
- `normalize_environment_data`: false
- `custom_normalizer`: None

## 常见问题解答

### Q: 何时使用动态命令测试？

A: 当测试的命令满足以下条件时使用动态命令测试：
- 持续运行并定期更新输出（如 watch、top、vmstat）
- 使用 ANSI 转义序列清屏或更新显示
- 需要捕获多次输出迭代进行比较

### Q: 如何处理时间戳和动态数据？

A: 有三种方法：
1. 使用 `ignore_timestamps: true`（默认）忽略时间戳
2. 使用 `custom_normalizer` 自定义规范化函数
3. 使用 `compare_dynamic_with_normalizer` 方法

### Q: 为什么我的测试超时？

A: 可能的原因：
- 命令启动失败或挂起
- `max_duration` 或 `timeout` 设置过短
- 命令输出速度慢于预期
- 迭代边界检测失败（命令不使用标准清屏序列）

解决方法：
- 增加 `timeout` 值
- 检查命令是否正常运行
- 查看日志文件了解详细信息

### Q: 如何调试失败的测试？

A: 框架提供详细的日志：
1. 查看 `target/compat-logs/{tool_name}_compat.log`
2. 日志包含每次迭代的原始输出和解析后的输出
3. 日志显示差异的具体位置
4. 使用 `RUST_LOG=debug` 环境变量获取更多信息

### Q: 框架如何处理命令崩溃？

A: 框架会：
1. 捕获已完成的迭代
2. 记录退出码和错误信息
3. 返回 `DynamicCommandError::UnexpectedExit`
4. 保留部分输出供调试

### Q: 可以并发运行多个动态命令测试吗？

A: 可以。框架确保：
- 每个测试使用独立的 PTY
- 资源完全隔离
- 不会相互干扰

### Q: 如何测试不使用 ANSI 序列的命令？

A: 对于不使用清屏序列的命令：
- 框架依赖 `iteration_timeout` 检测迭代边界
- 每次输出后等待 `iteration_timeout`，无新输出则视为一次迭代完成
- 可能需要调整 `iteration_timeout` 值

### Q: 测试结果不稳定怎么办？

A: 可能的原因和解决方法：
- **时间相关数据**：使用 `ignore_timestamps` 或自定义规范化
- **系统负载影响**：增加 `iteration_timeout` 容差
- **输出顺序不确定**：考虑是否需要排序或规范化
- **环境差异**：确保测试环境一致（时区、语言等）



### 设计目标

1. **可复用性**：单一框架适用于所有 procps-ng 工具
2. **灵活性**：支持多种对比策略
3. **可扩展性**：易于添加工具特定规则
4. **清晰性**：清楚的错误消息和测试结果
5. **可维护性**：清晰的关注点分离

### 架构层次

#### 静态命令架构

##### 第 1 层：命令执行

**组件**：`CommandRunner`

- 执行我们的实现和系统命令
- 处理环境设置（LANG, LC_ALL）
- 提供系统命令可用性检查
- 跨所有工具通用

**关键方法**：
- `run_our(args)`: 执行我们的实现
- `run_system(args)`: 执行系统命令
- `has_system_command()`: 检查可用性

##### 第 2 层：数据表示

**组件**：`CommandResult`

- 捕获 stdout、stderr 和退出码
- 从 `std::process::Output` 转换
- 不可变数据结构

##### 第 3 层：过滤系统

**组件**：`FilterRule`、`FilterRules`

**FilterRule**：
- 名称-模式-替换三元组
- 基于正则表达式的转换
- 可组合和可复用

**FilterRules**：
- 预定义规则集合
- 常见模式（时间、负载、运行时间等）
- 静态方法用于规则创建

#### 动态命令架构

##### 第 1 层：命令执行

**组件**：`DynamicCommandRunner`

- 创建和管理 PTY（伪终端）
- 执行动态命令并捕获持续输出
- 使用非阻塞 I/O 读取输出
- 监控超时和迭代计数
- 优雅终止命令（SIGTERM -> SIGKILL）

**关键方法**：
- `run_our_dynamic(args, config)`: 执行我们的实现
- `run_system_dynamic(args, config)`: 执行系统命令
- 返回 `DynamicCommandResult` 或 `DynamicCommandError`

##### 第 2 层：输出解析

**组件**：`IterationParser`

- 检测迭代边界（清屏、光标 home、超时）
- 解析 ANSI 转义序列
- 重建屏幕状态
- 处理部分更新和覆盖写入

**关键功能**：
- 维护虚拟屏幕缓冲区
- 跟踪光标位置
- 识别常见 ANSI 序列
- 生成解析后的输出

##### 第 3 层：数据表示

**组件**：`DynamicCommandResult`、`OutputIteration`

**OutputIteration**：
- 单次输出迭代的数据
- 包含索引、时间戳、原始输出、解析后的输出

**DynamicCommandResult**：
- 所有捕获的迭代集合
- 退出码、超时标志、终止原因
- 总捕获时长

##### 第 4 层：比较引擎

**组件**：`DynamicComparator`

- 执行两个实现的动态命令
- 应用规范化函数
- 对应比较每次迭代
- 生成详细的比较结果

**比较逻辑**：
- 迭代次数匹配检查
- 逐迭代内容比较
- 时间戳规范化（可选）
- 自定义规范化支持

##### 第 5 层：结果聚合

**组件**：`DynamicCompareResult`、`IterationComparison`

**IterationComparison**：
- 单次迭代的比较结果
- 包含索引、匹配状态、两个实现的输出

**DynamicCompareResult**：
- 所有迭代比较的聚合
- 迭代次数匹配状态
- 退出码比较
- 成功/失败判定
- 格式化的错误消息

**设计模式**：策略模式
- 每个规则是文本转换的策略
- 规则可以组合和复用

#### 第 4 层：对比引擎

**组件**：`Comparator`

**职责**：
- 对输出应用过滤规则
- 在不同模式下执行对比
- 生成详细的对比结果

**对比模式**：
1. `ExitCode`: 对比退出码
2. `StdoutExact`: 精确对比标准输出
3. `StdoutFiltered`: 过滤对比标准输出
4. `StderrExact`: 精确对比标准错误

**设计模式**：模板方法
- 基础对比逻辑固定
- 具体对比策略因模式而异

#### 第 5 层：结果聚合

**组件**：`SingleCompareResult`、`CompareResult`

**SingleCompareResult**：
- 单个对比模式的结果
- 包含：模式、匹配状态、差异、值

**CompareResult**：
- 聚合多个单一结果
- 提供成功/失败状态
- 生成格式化的错误消息

#### 第 6 层：构建器接口

**组件**：`ComparatorBuilder`

**目的**：用于构建对比器的流畅 API

**设计模式**：构建器模式
- 逐步构建
- 方法链
- 不可变的最终产品

**优势**：
- 意图清晰
- 易于扩展
- 类型安全的构建

### 扩展机制

工具通过 trait 扩展框架：

```rust
pub trait ToolComparatorExt {
    fn with_tool_rules() -> Self;
}

impl ToolComparatorExt for Comparator {
    fn with_tool_rules() -> Self {
        Comparator::builder()
            .with_common_rules()
            .add_tool_specific_rules()
            .build()
    }
}
```

**优势**：
- 无需修改核心框架
- 工具特定逻辑保留在工具测试中
- 复用核心基础设施

### 数据流

```
测试代码
    ↓
CommandRunner.run_our() / run_system()
    ↓
CommandResult (stdout, stderr, exit_code)
    ↓
Comparator.compare(our, system, modes)
    ↓
对于每个模式：
    - 应用过滤规则（如果是过滤模式）
    - 对比值
    - 创建 SingleCompareResult
    ↓
CompareResult（聚合结果）
    ↓
使用 error_message() 进行测试断言
```

## 使用示例

### 静态命令示例

#### 示例 1：简单工具测试

测试没有动态输出的简单命令：

```rust
use compat_test::{CommandRunner, Comparator, CompareMode};

#[test]
fn test_version() {
    let runner = CommandRunner::new("mytool");
    
    if !runner.has_system_command() {
        eprintln!("跳过：系统命令不可用");
        return;
    }

    let our = runner.run_our(&["--version"]);
    let system = runner.run_system(&["--version"]).unwrap();

    // 版本输出不需要过滤
    let comparator = Comparator::exact();
    let result = comparator.compare(
        &our,
        &system,
        &[CompareMode::ExitCode, CompareMode::StdoutExact],
    );

    assert!(result.is_success(), "{}", result.error_message("test_version", &["--version"]));
}
```

### 示例 2：带动态输出的工具

测试 `w` 命令，它有时间戳和负载平均值：

```rust
// 在 tests/common/mod.rs 中
pub use compat_test::*;

pub trait WComparatorExt {
    fn with_w_rules() -> Self;
}

impl WComparatorExt for Comparator {
    fn with_w_rules() -> Self {
        Comparator::builder()
            .with_load_average()
            .with_uptime()
            .with_user_count()
            .add_rule(FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>").unwrap())
            .build()
    }
}

pub mod prelude {
    pub use super::WComparatorExt;
}

// 在测试文件中
use common::{prelude::*, *};

#[test]
fn test_w_default() {
    let runner = CommandRunner::new("w");
    let our = runner.run_our(&[]);
    let system = runner.run_system(&[]).unwrap();

    let comparator = Comparator::with_w_rules();
    let result = comparator.compare(
        &our,
        &system,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    assert!(result.is_success());
}
```

### 示例 3：多个测试场景

```rust
#[test]
fn test_kill_signals() {
    let runner = CommandRunner::new("kill");
    
    // 测试 1：列出信号
    let our = runner.run_our(&["-l"]);
    let system = runner.run_system(&["-l"]).unwrap();
    
    let comparator = Comparator::exact();
    let result = comparator.compare(&our, &system, &[CompareMode::StdoutExact]);
    assert!(result.is_success());
    
    // 测试 2：信号名称查找
    let our = runner.run_our(&["-l", "TERM"]);
    let system = runner.run_system(&["-l", "TERM"]).unwrap();
    
    let result = comparator.compare(&our, &system, &[CompareMode::StdoutExact]);
    assert!(result.is_success());
}
```

### 示例 4：自定义对比逻辑

```rust
#[test]
fn test_ps_output() {
    let runner = CommandRunner::new("ps");
    let our = runner.run_our(&["aux"]);
    let system = runner.run_system(&["aux"]).unwrap();

    // 为 PID、CPU%、MEM%、TIME 自定义过滤
    let comparator = Comparator::builder()
        .add_rule(FilterRule::new("pid", r"\b\d+\b", "<PID>").unwrap())
        .add_rule(FilterRule::new("cpu", r"\d+\.\d+", "<NUM>").unwrap())
        .add_rule(FilterRule::new("time", r"\d+:\d{2}", "<TIME>").unwrap())
        .build();

    let result = comparator.compare(
        &our,
        &system,
        &[CompareMode::StdoutFiltered],
    );

    assert!(result.is_success());
}
```

### 示例 5：错误处理

```rust
#[test]
fn test_invalid_option() {
    let runner = CommandRunner::new("mytool");
    let our = runner.run_our(&["--invalid-option"]);
    let system = runner.run_system(&["--invalid-option"]).unwrap();

    let comparator = Comparator::exact();
    let result = comparator.compare(
        &our,
        &system,
        &[
            CompareMode::ExitCode,      // 两者都应该失败
            CompareMode::StderrExact,   // 错误消息应该匹配
        ],
    );

    assert!(result.is_success(), "错误处理应该匹配系统行为");
}
```

### 示例 6：条件测试

```rust
#[test]
fn test_with_system_check() {
    let runner = CommandRunner::new("mytool");
    
    // 如果系统命令不可用则跳过
    if !runner.has_system_command() {
        eprintln!("跳过兼容性测试：未找到系统命令");
        return;
    }

    let our = runner.run_our(&[]);
    let system = runner.run_system(&[]).unwrap();

    let comparator = Comparator::with_my_rules();
    let result = comparator.compare(&our, &system, &[CompareMode::StdoutFiltered]);

    assert!(result.is_success());
}
```

### 示例 7：详细失败分析

```rust
#[test]
fn test_with_detailed_errors() {
    let runner = CommandRunner::new("mytool");
    let our = runner.run_our(&["-v"]);
    let system = runner.run_system(&["-v"]).unwrap();

    let comparator = Comparator::with_my_rules();
    let result = comparator.compare(
        &our,
        &system,
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );

    if !result.is_success() {
        // 打印详细失败信息
        eprintln!("\n{}", result.error_message("test_with_detailed_errors", &["-v"]));
        
        // 分析具体失败
        for failure in result.failures() {
            eprintln!("\n失败模式: {}", failure.mode);
            eprintln!("我们的值: {}", failure.our_value);
            eprintln!("系统值: {}", failure.system_value);
            if let Some(diff) = &failure.diff {
                eprintln!("差异: {}", diff);
            }
        }
        
        panic!("测试失败，共 {} 个失败", result.failures().len());
    }
}
```

## 最佳实践

### 静态命令测试

#### 1. 使用 Builder 模式

优先使用 `Comparator::builder()` 而不是 `Comparator::new()` 以提高清晰度：

```rust
// 推荐
let comparator = Comparator::builder()
    .with_load_average()
    .with_uptime()
    .build();

// 不推荐
let rules = vec![
    FilterRules::load_average_rule(),
    FilterRules::uptime_rule(),
];
let comparator = Comparator::new(rules);
```

### 2. 复用过滤规则

定义一次通用规则并复用：

```rust
// 在 common/mod.rs 中
pub trait MyToolExt {
    fn with_my_tool_rules() -> Self;
}

impl MyToolExt for Comparator {
    fn with_my_tool_rules() -> Self {
        Comparator::builder()
            .with_load_average()
            .add_rule(my_custom_rule())
            .build()
    }
}

// 在测试中
let comparator = Comparator::with_my_tool_rules();
```

### 3. 工具特定 Trait

为工具特定功能创建扩展 trait：

```rust
pub mod prelude {
    pub use super::MyToolExt;
}

// 在测试文件中
use common::{prelude::*, *};
```

### 4. 详细错误消息

在断言中始终使用 `result.error_message()`：

```rust
assert!(
    result.is_success(),
    "{}",
    result.error_message("test_name", &args)
);
```

### 5. 检查系统可用性

在测试前使用 `runner.has_system_command()`：

```rust
if !runner.has_system_command() {
    eprintln!("跳过：系统命令不可用");
    return;
}
```

### 6. 分组相关测试

将相关测试放在同一文件中：

```rust
// compat_help.rs - 所有帮助相关测试
// compat_list.rs - 所有列表相关测试
// compat_error.rs - 所有错误处理测试
```

### 7. 文档化预期行为

在测试名称和注释中记录预期行为：

```rust
/// 测试 -h 选项应该隐藏标题行
#[test]
fn test_no_header_option_hides_header() {
    // ...
}
```

### 动态命令测试

#### 1. 选择合适的配置

根据命令特性选择配置：

```rust
// 快速更新的命令（如 watch -n 0.1）
let config = CaptureConfig {
    max_duration: Duration::from_secs(2),
    max_iterations: Some(10),
    ..Default::default()
};

// 慢速更新的命令（如 vmstat 5）
let config = CaptureConfig {
    max_duration: Duration::from_secs(30),
    max_iterations: Some(5),
    iteration_timeout: Duration::from_secs(6),
    ..Default::default()
};
```

#### 2. 使用规范化处理动态数据

对于包含时间戳、PID、内存使用等动态数据的输出：

```rust
// 推荐：使用自定义规范化
comparator.compare_dynamic_with_normalizer(
    "test_name",
    &args,
    &config,
    |output| {
        // 规范化时间戳
        let re = regex::Regex::new(r"\d{2}:\d{2}:\d{2}").unwrap();
        re.replace_all(output, "HH:MM:SS").to_string()
    },
);

// 或使用内置选项
let options = ComparisonOptions {
    ignore_timestamps: true,
    ..Default::default()
};
```

#### 3. 设置合理的超时

避免测试挂起：

```rust
let config = CaptureConfig {
    timeout: Duration::from_secs(10),  // 总超时
    iteration_timeout: Duration::from_secs(2),  // 迭代超时
    ..Default::default()
};
```

#### 4. 处理命令不可用的情况

```rust
#[test]
fn test_dynamic_command() {
    let mut comparator = DynamicComparator::new("watch");
    
    // 检查系统命令是否可用
    let runner = DynamicCommandRunner::new("watch");
    if runner.run_system_dynamic(&["--version"], &CaptureConfig::default()).is_none() {
        eprintln!("跳过：系统 watch 命令不可用");
        return;
    }
    
    comparator.compare_dynamic(/* ... */);
}
```

#### 5. 限制迭代次数

避免捕获过多迭代：

```rust
// 推荐：限制迭代次数
let config = CaptureConfig {
    max_iterations: Some(5),  // 只捕获前5次
    ..Default::default()
};

// 不推荐：无限制
let config = CaptureConfig {
    max_iterations: None,  // 可能捕获过多
    ..Default::default()
};
```

#### 6. 测试错误情况

测试命令失败的情况：

```rust
#[test]
fn test_invalid_arguments() {
    let mut comparator = DynamicComparator::new("watch");
    
    // 两个实现都应该失败
    comparator.compare_dynamic(
        "test_error",
        &["--invalid-option"],
        &CaptureConfig::default(),
        &ComparisonOptions::default(),
    );
}
```

#### 7. 查看日志进行调试

测试失败时查看详细日志：

```bash
# 查看日志文件
cat target/compat-logs/watch_compat.log

# 使用调试模式运行
RUST_LOG=debug cargo test test_name
```

#### 8. 分组相关测试

将相关的动态命令测试放在一起：

```rust
// tests/compat_watch_basic.rs - 基础功能测试
// tests/compat_watch_options.rs - 选项测试
// tests/compat_watch_errors.rs - 错误处理测试
```

#### 9. 文档化特殊行为

记录命令的特殊行为和测试假设：

```rust
/// 测试 watch 命令的基本功能
/// 
/// 注意：watch 使用 ANSI 序列清屏，框架会自动处理
/// 时间戳会被忽略以确保测试稳定性
#[test]
fn test_watch_basic() {
    // ...
}
```

#### 10. 使用默认配置作为起点

从默认配置开始，只在需要时调整：

```rust
// 推荐：使用默认配置
let config = CaptureConfig::default();

// 只在需要时调整
let config = CaptureConfig {
    max_iterations: Some(3),  // 只改变需要的字段
    ..Default::default()
};
```

## 集成指南

### 为现有测试集成框架

#### 步骤 1：添加依赖

在 `Cargo.toml` 中：

```toml
[dev-dependencies]
compat-test = { path = "../compat-test" }
```

#### 步骤 2：更新 `tests/common/mod.rs`

```rust
// 重新导出框架
pub use compat_test::*;

// 创建工具特定扩展
pub trait MyToolExt {
    fn with_my_tool_rules() -> Self;
}

impl MyToolExt for Comparator {
    fn with_my_tool_rules() -> Self {
        Comparator::builder()
            .with_load_average()
            // 添加工具特定规则
            .add_rule(my_custom_rule())
            .build()
    }
}

// 导出 prelude
pub mod prelude {
    pub use super::MyToolExt;
}

// 工具特定辅助函数
pub fn run_my_tool(args: &[&str]) -> CommandResult {
    CommandRunner::new("mytool").run_our(args)
}

pub fn run_system_my_tool(args: &[&str]) -> Option<CommandResult> {
    CommandRunner::new("mytool").run_system(args)
}
```

#### 步骤 3：更新测试文件

```rust
use common::{prelude::*, *};

#[test]
fn test_my_feature() {
    let runner = CommandRunner::new("mytool");
    
    if !runner.has_system_command() {
        eprintln!("跳过：系统命令不可用");
        return;
    }

    let our = runner.run_our(&["--option"]);
    let system = runner.run_system(&["--option"]).unwrap();

    let comparator = Comparator::with_my_tool_rules();
    let result = comparator.compare(
        &our,
        &system,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    assert!(result.is_success(), "{}", result.error_message("test_my_feature", &["--option"]));
}
```

### 迁移现有测试

#### 从旧框架迁移

**旧代码**：
```rust
let our_result = run_command(&["-h"]);
let system_result = run_system_command(&["-h"]).unwrap();
assert_eq!(our_result.stdout, system_result.stdout);
```

**新代码**：
```rust
let runner = CommandRunner::new("mytool");
let our = runner.run_our(&["-h"]);
let system = runner.run_system(&["-h"]).unwrap();

let comparator = Comparator::with_my_tool_rules();
let result = comparator.compare(&our, &system, &[CompareMode::StdoutFiltered]);
assert!(result.is_success());
```

### 集成动态命令测试

#### 步骤 1：添加动态命令测试

在测试文件中添加动态命令测试：

```rust
use compat_test::{DynamicComparator, CaptureConfig, ComparisonOptions};
use std::time::Duration;

#[test]
fn test_watch_command() {
    let mut comparator = DynamicComparator::new("watch");
    
    let config = CaptureConfig {
        max_duration: Duration::from_secs(3),
        max_iterations: Some(5),
        ..Default::default()
    };
    
    comparator.compare_dynamic(
        "test_watch",
        &["-n", "1", "echo", "hello"],
        &config,
        &ComparisonOptions::default(),
    );
}
```

#### 步骤 2：创建辅助函数

在 `tests/common/mod.rs` 中添加动态命令辅助函数：

```rust
use compat_test::*;
use std::time::Duration;

// 为工具创建默认的动态命令配置
pub fn default_dynamic_config() -> CaptureConfig {
    CaptureConfig {
        max_duration: Duration::from_secs(3),
        max_iterations: Some(5),
        timeout: Duration::from_secs(10),
        iteration_timeout: Duration::from_secs(2),
    }
}

// 为工具创建默认的比较选项
pub fn default_comparison_options() -> ComparisonOptions {
    ComparisonOptions {
        ignore_timestamps: true,
        normalize_whitespace: false,
        custom_normalizer: None,
    }
}

// 工具特定的规范化函数
pub fn normalize_tool_output(output: &str) -> String {
    // 自定义规范化逻辑
    output.to_string()
}
```

#### 步骤 3：使用辅助函数

在测试中使用辅助函数：

```rust
use common::*;

#[test]
fn test_my_dynamic_tool() {
    let mut comparator = DynamicComparator::new("mytool");
    
    comparator.compare_dynamic_with_normalizer(
        "test_name",
        &["arg1", "arg2"],
        &default_dynamic_config(),
        normalize_tool_output,
    );
}
```

## 核心组件

### 静态命令组件

#### CommandRunner

```rust
let runner = CommandRunner::new("w");
let our = runner.run_our(&["-h"]);
let system = runner.run_system(&["-h"]);
let available = runner.has_system_command();
```

#### Comparator

```rust
let comparator = Comparator::builder()
    .with_load_average()
    .add_rule(custom_rule)
    .build();
```

#### CompareResult

```rust
let result = comparator.compare(&our, &system, &modes);
if !result.is_success() {
    eprintln!("{}", result.error_message("test", &args));
    for failure in result.failures() {
        // 处理失败
    }
}
```

### 动态命令组件

#### DynamicCommandRunner

```rust
let runner = DynamicCommandRunner::new("watch");
let config = CaptureConfig::default();

// 运行我们的实现
let our_result = runner.run_our_dynamic(&["-n", "1", "date"], &config);

// 运行系统实现
let system_result = runner.run_system_dynamic(&["-n", "1", "date"], &config);
```

#### DynamicComparator

```rust
let mut comparator = DynamicComparator::new("watch");

// 基本比较
comparator.compare_dynamic(
    "test_name",
    &args,
    &CaptureConfig::default(),
    &ComparisonOptions::default(),
);

// 使用自定义规范化
comparator.compare_dynamic_with_normalizer(
    "test_name",
    &args,
    &CaptureConfig::default(),
    |output| normalize(output),
);
```

#### DynamicCommandResult

```rust
let result: DynamicCommandResult = runner.run_our_dynamic(&args, &config)?;

// 访问迭代
for iteration in &result.iterations {
    println!("迭代 {}: {}", iteration.index, iteration.parsed_output);
}

// 检查终止原因
if result.timed_out {
    println!("命令超时");
} else if result.max_iterations_reached {
    println!("达到最大迭代次数");
}
```

#### CaptureConfig

```rust
use std::time::Duration;

let config = CaptureConfig {
    max_duration: Duration::from_secs(5),
    max_iterations: Some(10),
    timeout: Duration::from_secs(10),
    iteration_timeout: Duration::from_secs(2),
};

// 或使用默认值
let config = CaptureConfig::default();

// 或使用 defaults 模块
use compat_test::defaults;
let config = CaptureConfig {
    max_duration: defaults::MAX_DURATION,
    ..Default::default()
};
```

#### ComparisonOptions

```rust
let options = ComparisonOptions {
    ignore_timestamps: true,
    normalize_whitespace: false,
    normalize_environment_data: false,
    custom_normalizer: Some(Box::new(|s| s.to_uppercase())),
};

// 或使用默认值
let options = ComparisonOptions::default();
```

### 输出规范化功能

框架提供多种输出规范化选项，用于处理环境特定和时间相关的数据差异：

#### 1. 时间戳规范化

自动识别和规范化常见的时间戳格式：

```rust
let options = ComparisonOptions {
    ignore_timestamps: true,  // 默认启用
    ..Default::default()
};
```

支持的时间戳格式：
- `HH:MM:SS` → `XX:XX:XX`
- `HH:MM` → `XX:XX`
- `YYYY-MM-DD` → `XXXX-XX-XX`

#### 2. 环境数据规范化

规范化环境特定的数据，确保测试在不同环境下的可重复性：

```rust
let options = ComparisonOptions {
    normalize_environment_data: true,
    ..Default::default()
};
```

支持的环境数据类型：
- **主机名**：`myserver.local` → `hostname.local`
- **用户名**：`user: john_doe` → `user: USERNAME`
- **进程ID**：`PID: 12345` → `PID: XXXXX`
- **内存地址**：`0x7fff5fbff8a0` → `0xADDRESS`
- **临时文件路径**：`/tmp/test123.txt` → `/tmp/TEMPFILE`

#### 3. 空白字符规范化

规范化行首和行尾的空白字符：

```rust
let options = ComparisonOptions {
    normalize_whitespace: true,
    ..Default::default()
};
```

#### 4. 自定义规范化函数

对于特殊需求，可以提供自定义规范化函数：

```rust
fn custom_normalizer(output: &str) -> String {
    // 移除所有数字
    output.chars()
        .map(|c| if c.is_numeric() { 'X' } else { c })
        .collect()
}

let options = ComparisonOptions {
    custom_normalizer: Some(custom_normalizer),
    ..Default::default()
};
```

#### 5. 组合使用多种规范化

可以同时启用多种规范化选项：

```rust
let options = ComparisonOptions {
    ignore_timestamps: true,
    normalize_whitespace: true,
    normalize_environment_data: true,
    custom_normalizer: Some(my_normalizer),
};
```

规范化顺序：
1. 自定义规范化函数（如果提供）
2. 空白字符规范化（如果启用）
3. 时间戳规范化（如果启用）
4. 环境数据规范化（如果启用）

#### 使用示例

```rust
#[test]
fn test_with_full_normalization() {
    let mut comparator = DynamicComparator::new("watch");
    
    let config = CaptureConfig::default();
    let options = ComparisonOptions {
        ignore_timestamps: true,
        normalize_environment_data: true,
        ..Default::default()
    };
    
    // 即使输出包含不同的时间戳、主机名、PID等，测试也能通过
    comparator.compare_dynamic(
        "test_normalized",
        &["-n", "1", "ps", "aux"],
        &config,
        &options,
    );
}
```

## 许可证

与父项目相同。
