# W 命令兼容性测试框架

本文档介绍 w 命令的兼容性测试框架的使用方法和 API。

## 目录

- [概述](#概述)
- [核心概念](#核心概念)
- [快速开始](#快速开始)
- [API 参考](#api-参考)
- [使用示例](#使用示例)
- [最佳实践](#最佳实践)

## 概述

兼容性测试框架提供了一套标准化的工具，用于比较重构版本的 w 命令与系统原生 w 命令的输出。框架支持四种对比模式：

1. **标准输出完全对比** - 逐字节比较 stdout
2. **标准输出过滤对比** - 先过滤动态值（如时间、负载）再比较 stdout
3. **标准错误完全对比** - 逐字节比较 stderr
4. **退出码对比** - 比较命令退出码

## 核心概念

### CompareMode（对比模式）

```rust
pub enum CompareMode {
    StdoutExact,      // 标准输出完全对比
    StdoutFiltered,   // 标准输出过滤对比
    StderrExact,      // 标准错误完全对比
    ExitCode,         // 退出码对比
}
```

### Comparator（对比器）

对比器是执行对比操作的核心组件，内置了 w 命令的过滤规则。

```rust
let comparator = Comparator::with_w_rules();
```

### CompareResult（对比结果）

包含多个对比模式的执行结果，提供统一的成功/失败判断。

```rust
pub struct CompareResult {
    pub results: Vec<SingleCompareResult>,
    pub all_matched: bool,
}
```

## 快速开始

### 基本用法

```rust
use crate::common::*;

#[test]
fn test_w_help() {
    // 跳过测试如果系统没有 w 命令
    if !has_system_w() {
        eprintln!("跳过兼容性测试：系统没有 w 命令");
        return;
    }

    // 运行两个版本的命令
    let our_result = run_w_command(&["-h"]);
    let system_result = run_system_w_command(&["-h"]).unwrap();

    // 创建对比器
    let comparator = Comparator::with_w_rules();

    // 执行对比（退出码 + 过滤后的标准输出）
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    // 断言对比成功
    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_w_help", &["-h"])
    );
}
```

### 使用便捷宏

```rust
use crate::common::*;

// 兼容性测试宏（自动跳过如果系统没有 w 命令）
compat_test!(test_w_version, || {
    let our_result = run_w_command(&["--version"]);
    let system_result = run_system_w_command(&["--version"]).unwrap();

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode],
    );

    assert!(compare_result.is_success());
});
```

## API 参考

### 命令执行

#### `run_w_command(args: &[&str]) -> CommandResult`

运行重构版本的 w 命令。

```rust
let result = run_w_command(&["-s"]);
assert_eq!(result.exit_code, 0);
```

#### `run_system_w_command(args: &[&str]) -> Option<CommandResult>`

运行系统原生的 w 命令。如果系统没有 w 命令，返回 `None`。

```rust
if let Some(result) = run_system_w_command(&["-s"]) {
    println!("系统 w 命令输出: {}", result.stdout);
}
```

#### `has_system_w() -> bool`

检查系统是否有 w 命令可用。

```rust
if has_system_w() {
    // 执行兼容性测试
}
```

### 对比器 API

#### `Comparator::with_w_rules() -> Self`

创建使用 w 命令默认过滤规则的对比器。

```rust
let comparator = Comparator::with_w_rules();
```

#### `Comparator::new(filter_rules: Vec<FilterRule>) -> Self`

创建使用自定义过滤规则的对比器。

```rust
let custom_rules = vec![
    FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>").unwrap(),
];
let comparator = Comparator::new(custom_rules);
```

#### `Comparator::compare(...) -> CompareResult`

执行多模式对比。

```rust
let result = comparator.compare(
    &our_result,
    &system_result,
    &[
        CompareMode::ExitCode,
        CompareMode::StdoutFiltered,
        CompareMode::StderrExact,
    ],
);
```

#### 单项对比方法

```rust
// 标准输出完全对比
let result = comparator.compare_stdout_exact(&our_result, &system_result);

// 标准输出过滤对比
let result = comparator.compare_stdout_filtered(&our_result, &system_result);

// 标准错误完全对比
let result = comparator.compare_stderr_exact(&our_result, &system_result);

// 退出码对比
let result = comparator.compare_exit_code(&our_result, &system_result);
```

### 过滤规则

#### `FilterRules::w_rules() -> Vec<FilterRule>`

获取 w 命令的预定义过滤规则集，包括：

- 负载平均值过滤
- 用户数量过滤
- 运行时间过滤
- 当前时间过滤
- 登录时间过滤
- CPU 时间过滤
- 空闲时间过滤

```rust
let rules = FilterRules::w_rules();
```

#### `FilterRule::new(name: &str, pattern: &str, replacement: &str)`

创建自定义过滤规则。

```rust
let rule = FilterRule::new(
    "custom_time",
    r"\d{2}:\d{2}:\d{2}",
    "<TIME>"
).unwrap();
```

#### `FilterRules::apply_all(rules: &[FilterRule], input: &str) -> String`

应用所有过滤规则到输入字符串。

```rust
let filtered = FilterRules::apply_all(&rules, &output);
```

### 结果检查

#### `CompareResult::is_success() -> bool`

检查所有对比是否都成功。

```rust
if compare_result.is_success() {
    println!("所有对比都通过");
}
```

#### `CompareResult::failures() -> Vec<&SingleCompareResult>`

获取所有失败的对比结果。

```rust
for failure in compare_result.failures() {
    println!("失败的对比: {}", failure.mode);
}
```

#### `CompareResult::get_result(mode: CompareMode) -> Option<&SingleCompareResult>`

获取指定模式的对比结果。

```rust
if let Some(result) = compare_result.get_result(CompareMode::ExitCode) {
    println!("退出码对比: {}", result.is_matched());
}
```

#### `CompareResult::error_message(test_name: &str, args: &[&str]) -> String`

生成详细的错误消息。

```rust
let msg = compare_result.error_message("test_example", &["-s"]);
```

## 使用示例

### 示例 1：基本兼容性测试

测试 `-h` 选项（不显示标题行）：

```rust
#[test]
fn test_no_header() {
    if !has_system_w() {
        return;
    }

    let our_result = run_w_command(&["-h"]);
    let system_result = run_system_w_command(&["-h"]).unwrap();

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_no_header", &["-h"])
    );
}
```

### 示例 2：错误处理测试

测试无效选项的错误输出：

```rust
#[test]
fn test_invalid_option() {
    if !has_system_w() {
        return;
    }

    let our_result = run_w_command(&["--invalid"]);
    let system_result = run_system_w_command(&["--invalid"]).unwrap();

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[
            CompareMode::ExitCode,      // 退出码应该非零
            CompareMode::StderrExact,   // 错误消息应该完全匹配
        ],
    );

    assert!(compare_result.is_success());
}
```

### 示例 3：使用自定义过滤规则

```rust
#[test]
fn test_with_custom_filter() {
    if !has_system_w() {
        return;
    }

    // 创建自定义过滤规则
    let custom_rules = vec![
        FilterRule::new("pid", r"\b\d{1,6}\b", "<PID>").unwrap(),
        FilterRule::new("time", r"\d{2}:\d{2}:\d{2}", "<TIME>").unwrap(),
    ];

    let comparator = Comparator::new(custom_rules);

    let our_result = run_w_command(&[]);
    let system_result = run_system_w_command(&[]).unwrap();

    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::StdoutFiltered],
    );

    assert!(compare_result.is_success());
}
```

### 示例 4：检查特定对比结果

```rust
#[test]
fn test_check_specific_result() {
    if !has_system_w() {
        return;
    }

    let our_result = run_w_command(&["-s"]);
    let system_result = run_system_w_command(&["-s"]).unwrap();

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    // 检查退出码对比
    if let Some(exit_result) = compare_result.get_result(CompareMode::ExitCode) {
        assert!(exit_result.is_matched(), "退出码不匹配");
    }

    // 检查标准输出对比
    if let Some(stdout_result) = compare_result.get_result(CompareMode::StdoutFiltered) {
        assert!(stdout_result.is_matched(), "标准输出不匹配");
    }
}
```

### 示例 5：向后兼容的旧 API

框架保留了向后兼容的 API，现有测试可以继续使用：

```rust
#[test]
fn test_legacy_api() {
    if !has_system_w() {
        return;
    }

    let our_result = run_w_command(&["-s"]);
    let system_result = run_system_w_command(&["-s"]).unwrap();

    // 使用旧的断言函数
    assert_results_compatible_with_log(
        "test_legacy_api",
        &["-s"],
        &our_result,
        &system_result,
    );
}
```

## 最佳实践

### 1. 选择合适的对比模式

- **完全对比** (`StdoutExact`, `StderrExact`)：用于静态输出，如帮助信息、版本信息
- **过滤对比** (`StdoutFiltered`)：用于包含动态值的输出，如 w 命令的主输出
- **退出码对比** (`ExitCode`)：几乎所有测试都应该包含

### 2. 组合多个对比模式

```rust
// 推荐：同时检查退出码和输出
let compare_result = comparator.compare(
    &our_result,
    &system_result,
    &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
);
```

### 3. 使用兼容性测试宏

```rust
// 推荐：使用宏自动处理系统 w 命令不存在的情况
compat_test!(test_name, || {
    // 测试代码
});
```

### 4. 提供清晰的错误消息

```rust
assert!(
    compare_result.is_success(),
    "{}",
    compare_result.error_message("test_name", &args)
);
```

### 5. 日志记录

所有对比结果会自动记录到 `target/test-logs/w/` 目录，包括：
- 命令参数
- 两个版本的完整输出
- 对比结果和差异详情
- 过滤前后的输出（如果使用过滤对比）

### 6. 测试组织

```rust
// 按功能组织测试
mod basic_options {
    use super::*;

    compat_test!(test_help, || { /* ... */ });
    compat_test!(test_version, || { /* ... */ });
}

mod output_format {
    use super::*;

    compat_test!(test_short_format, || { /* ... */ });
    compat_test!(test_no_header, || { /* ... */ });
}
```

## 测试统计

当前框架包含 **69 个单元测试**，覆盖：

- CompareMode: 3 个测试
- SingleCompareResult: 2 个测试
- CompareResult: 6 个测试
- FilterRule: 5 个测试
- FilterRules: 8 个测试
- Comparator: 15 个测试
- 属性测试: 13 个测试
- 其他辅助函数: 17 个测试

所有测试均已通过 ✅

## 故障排查

### 问题：系统没有 w 命令

**解决方案**：测试会自动跳过，或者安装 procps-ng 包：

```bash
# Debian/Ubuntu
sudo apt-get install procps

# RHEL/CentOS
sudo yum install procps-ng
```

### 问题：过滤对比失败

**解决方案**：检查日志文件 `target/test-logs/w/*.log`，查看过滤前后的输出，确认过滤规则是否正确。

### 问题：测试不稳定

**解决方案**：
1. 使用 `StdoutFiltered` 而不是 `StdoutExact`
2. 添加更多过滤规则来处理动态值
3. 检查是否有时区、语言环境等环境因素影响

## 参考资料

- [测试框架实现任务清单](../../../.kiro/specs/compat-test-framework/tasks.md)
- [common/mod.rs](common/mod.rs) - 完整的 API 实现
- [现有测试示例](.) - 查看其他测试文件获取更多示例

## 贡献

欢迎贡献新的过滤规则、测试用例或改进建议！