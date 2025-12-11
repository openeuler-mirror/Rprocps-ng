# 兼容性测试框架

为 procps-ng 工具提供的全面兼容性测试框架，用于测试重新实现的工具与系统原生工具之间的兼容性。

## 目录

- [特性](#特性)
- [快速开始](#快速开始)
- [架构设计](#架构设计)
- [使用示例](#使用示例)
- [最佳实践](#最佳实践)
- [集成指南](#集成指南)

## 特性

- **通用命令运行器**：执行我们的实现和系统命令
- **灵活的对比模式**：支持精确匹配和过滤匹配的 stdout、stderr、退出码对比
- **过滤规则系统**：内置和自定义过滤规则，用于处理动态值
- **Builder 模式**：流畅的 API 用于构建对比器
- **详细的错误消息**：清晰的兼容性问题报告

## 快速开始

### 基础用法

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

## 架构设计

### 设计目标

1. **可复用性**：单一框架适用于所有 procps-ng 工具
2. **灵活性**：支持多种对比策略
3. **可扩展性**：易于添加工具特定规则
4. **清晰性**：清楚的错误消息和测试结果
5. **可维护性**：清晰的关注点分离

### 架构层次

#### 第 1 层：命令执行

**组件**：`CommandRunner`

- 执行我们的实现和系统命令
- 处理环境设置（LANG, LC_ALL）
- 提供系统命令可用性检查
- 跨所有工具通用

**关键方法**：
- `run_our(args)`: 执行我们的实现
- `run_system(args)`: 执行系统命令
- `has_system_command()`: 检查可用性

#### 第 2 层：数据表示

**组件**：`CommandResult`

- 捕获 stdout、stderr 和退出码
- 从 `std::process::Output` 转换
- 不可变数据结构

#### 第 3 层：过滤系统

**组件**：`FilterRule`、`FilterRules`

**FilterRule**：
- 名称-模式-替换三元组
- 基于正则表达式的转换
- 可组合和可复用

**FilterRules**：
- 预定义规则集合
- 常见模式（时间、负载、运行时间等）
- 静态方法用于规则创建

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

### 示例 1：简单工具测试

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

### 1. 使用 Builder 模式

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

## 核心组件

### CommandRunner

```rust
let runner = CommandRunner::new("w");
let our = runner.run_our(&["-h"]);
let system = runner.run_system(&["-h"]);
let available = runner.has_system_command();
```

### Comparator

```rust
let comparator = Comparator::builder()
    .with_load_average()
    .add_rule(custom_rule)
    .build();
```

### CompareResult

```rust
let result = comparator.compare(&our, &system, &modes);
if !result.is_success() {
    eprintln!("{}", result.error_message("test", &args));
    for failure in result.failures() {
        // 处理失败
    }
}
```

## 许可证

与父项目相同。
