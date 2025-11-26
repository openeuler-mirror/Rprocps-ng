# 测试验证框架使用指南

## 概述

本测试框架用于对比 Rust 重构的 procps-ng 工具与原生实现的输出，确保完全一致性。

## 快速开始

### 1. 基本使用

```rust
use framework::{TestExecutor, TestCase, TestConfig};
use std::path::PathBuf;

// 创建测试配置
let config = TestConfig::new()
    .native_binary(PathBuf::from("/usr/bin"))
    .rust_binary(PathBuf::from("./target/debug"));

// 创建测试执行器
let executor = TestExecutor::new(config);

// 创建并执行测试
let test = TestCase::new("free -h test")
    .command("free -h");

let result = executor.run_test(&test).unwrap();
assert!(result.passed());
```

### 2. 测试套件

```rust
use framework::{TestSuite, TestCase, TestExecutor};

// 创建测试套件
let suite = TestSuite::new("free tests")
    .add_test(TestCase::new("test1").command("free"))
    .add_test(TestCase::new("test2").command("free -h"))
    .add_test(TestCase::new("test3").command("free -m"));

// 执行套件
let executor = TestExecutor::with_default_config();
let result = executor.run_suite(&suite).unwrap();

println!("Passed: {}/{}", result.passed_count(), result.total_count());
```

### 4. 使用容差验证器（Phase 2 新功能）

对于包含动态数据（如内存值）的命令，使用 `ToleranceValidator` 来允许合理的数值波动：

```rust
use framework::{OutputValidator, ToleranceValidator};

// 创建容差验证器
let validator = ToleranceValidator::new()
    .absolute_tolerance(5000.0)  // 允许 5000 KB 的绝对差异
    .relative_tolerance(0.02)    // 允许 2% 的相对差异
    .ignore_whitespace(true);    // 忽略空白字符差异

// 验证输出
match validator.validate(native_output, rust_output) {
    Ok(()) => println!("✓ 输出一致（在容差范围内）"),
    Err(e) => println!("✗ 输出不一致: {}", e),
}
```

**适用场景**:
- `free` 命令：内存值会随时间变化
- `uptime` 命令：负载平均值会波动
- `ps` 命令：进程状态可能变化

**示例：重新验证失败的测试**

```rust
let executor = TestExecutor::with_default_config();
let result = executor.run_suite(&suite).unwrap();

// 对失败的测试使用容差验证
let validator = ToleranceValidator::new()
    .absolute_tolerance(5000.0);

for test_result in &result.results {
    if test_result.failed() {
        if validator.validate(
            &test_result.native_output,
            &test_result.rust_output
        ).is_ok() {
            println!("✓ {} 通过容差验证", test_result.test_name);
        }
    }

### 5. 使用格式验证器（Phase 2 新功能）

验证输出的格式一致性，包括列对齐、表格结构等：

```rust
use framework::{OutputValidator, FormatValidator};

// 创建格式验证器
let validator = FormatValidator::new()
    .check_alignment(true)           // 检查列对齐
    .check_table_structure(true)     // 检查表格结构
    .whitespace_tolerance(2);        // 允许2个字符的对齐差异

// 验证输出
validator.validate(native_output, rust_output)?;
```

**适用场景**:
- 验证表格输出的列对齐
- 检查字段数量一致性
- 验证空白字符的精确性

### 6. 使用标准化器（Phase 2 新功能）

处理动态数据，如时间戳、PID等，使其可以进行一致性比较：

```rust
use framework::Normalizer;

// 创建标准化器
let normalizer = Normalizer::new()
    .normalize_timestamps(true)  // 标准化时间戳
    .normalize_pids(false)       // 不标准化 PID
    .normalize_addresses(true);  // 标准化内存地址

// 标准化并比较
let native_norm = normalizer.normalize(native_output);
let rust_norm = normalizer.normalize(rust_output);

assert_eq!(native_norm, rust_norm);
```

**适用场景**:
- `uptime` 命令：时间戳会变化
- `ps` 命令：进程 ID 和时间戳
- 任何包含动态数据的输出

**PID 映射器**:

```rust
use framework::PidMapper;

let mut mapper = PidMapper::new();

// 自动建立 PID 映射
mapper.build_mapping(native_output, rust_output);

// 使用映射标准化输出
let normalized = mapper.map_pids(rust_output);
```

}
```

### 3. 生成报告

```rust
use framework::{TestReporter, ReportFormat};

// 文本报告
let reporter = TestReporter::text();
let report = reporter.generate_report(&result);
println!("{}", report);

// HTML 报告
let reporter = TestReporter::html();
let report = reporter.generate_suite_report(&suite_result);
std::fs::write("report.html", report).unwrap();

// JSON 报告
let reporter = TestReporter::json();
let report = reporter.generate_suite_report(&suite_result);
std::fs::write("report.json", report).unwrap();
```

## 核心组件

### TestConfig

测试配置，用于指定二进制文件路径和执行参数。

```rust
let config = TestConfig::new()
    .native_binary(PathBuf::from("/usr/bin"))
    .rust_binary(PathBuf::from("./target/debug"))
    .timeout(Duration::from_secs(30))
    .fail_fast(false)
    .retry_count(3);
```

**配置选项**：
- `native_binary`: 原生二进制文件目录
- `rust_binary`: Rust 实现二进制文件目录
- `timeout`: 命令执行超时时间
- `fail_fast`: 遇到失败时是否立即停止
- `retry_count`: 失败重试次数
- `retry_delay`: 重试延迟时间

### TestCase

单个测试用例。

```rust
let test = TestCase::new("test name")
    .command("free -h")
    .args(vec!["-h".to_string()]);
```

**方法**：
- `new(name)`: 创建测试用例
- `command(cmd)`: 设置命令（自动解析参数）
- `args(args)`: 手动设置参数

### TestSuite

测试套件，包含多个测试用例。

```rust
let suite = TestSuite::new("suite name")
    .add_test(test1)
    .add_test(test2)
    .add_tests(vec![test3, test4]);
```

### TestExecutor

测试执行器，负责执行测试并对比输出。

```rust
let executor = TestExecutor::new(config);

// 执行单个测试
let result = executor.run_test(&test)?;

// 执行测试套件
let suite_result = executor.run_suite(&suite)?;
```

### TestResult

测试结果，包含执行信息和对比结果。

```rust
pub struct TestResult {
    pub test_id: String,
    pub test_name: String,
    pub passed: bool,
    pub duration_ms: u64,
    pub native_output: String,
    pub rust_output: String,
    pub comparison: ComparisonResult,
    pub error: Option<String>,
}
```

**方法**：
- `passed()`: 测试是否通过
- `failed()`: 测试是否失败

### TestSuiteResult

测试套件结果。

```rust
pub struct TestSuiteResult {
    pub suite_name: String,
    pub results: Vec<TestResult>,
    pub total_duration_ms: u64,
}
```

**方法**：
- `passed_count()`: 通过的测试数量
- `failed_count()`: 失败的测试数量
- `total_count()`: 总测试数量
- `has_failures()`: 是否有失败的测试
- `pass_rate()`: 通过率（0.0-1.0）

## 验证器

### BasicValidator

基本验证器，进行简单的字符串对比。

```rust
use framework::validator::BasicValidator;

let validator = BasicValidator::new();
validator.validate(native_output, rust_output)?;
```

### LineValidator

行级验证器，逐行对比输出。

```rust
use framework::validator::LineValidator;

let validator = LineValidator::new()
    .ignore_empty_lines(true)
    .trim_lines(true);

validator.validate(native_output, rust_output)?;
```

### RegexValidator

正则表达式验证器，检查输出是否匹配模式。

```rust
use framework::validator::RegexValidator;

let validator = RegexValidator::new(r"\d+\.\d+");
validator.validate(native_output, rust_output)?;
```

## 对比器

### ByteLevelComparator

字节级对比器，逐字节对比输出。

```rust
use framework::ByteLevelComparator;

let comparator = ByteLevelComparator::new();
let result = comparator.compare(left, right);

match result {
    ComparisonResult::Identical => println!("完全一致"),
    ComparisonResult::Different { differences } => {
        println!("发现差异:");
        for diff in differences {
            println!("  - {}", diff);
        }
    }
    _ => {}
}
```

### StructuredComparator

结构化对比器，解析输出后进行对比。

```rust
use framework::StructuredComparator;

let comparator = StructuredComparator::new();
let result = comparator.compare("free", left, right);
```

## 报告生成

### 文本报告

```rust
let reporter = TestReporter::text();
let report = reporter.generate_report(&result);
println!("{}", report);
```

输出示例：
```
Test: free -h test
ID: test_free_h_test
Status: ✓ PASSED
Duration: 45ms
Comparison: ✓ Identical
```

### HTML 报告

```rust
let reporter = TestReporter::html();
let report = reporter.generate_suite_report(&suite_result);
std::fs::write("report.html", report)?;
```

生成交互式 HTML 报告，包含：
- 测试摘要
- 通过/失败统计
- 详细的测试结果
- 差异高亮显示

### JSON 报告

```rust
let reporter = TestReporter::json();
let report = reporter.generate_suite_report(&suite_result);
std::fs::write("report.json", report)?;
```

生成机器可读的 JSON 格式报告，便于集成到其他工具。

## 最佳实践

### 1. 组织测试

按命令组织测试套件：

```rust
fn create_free_tests() -> TestSuite {
    TestSuite::new("free command tests")
        .add_test(TestCase::new("default").command("free"))
        .add_test(TestCase::new("human readable").command("free -h"))
        .add_test(TestCase::new("megabytes").command("free -m"))
        .add_test(TestCase::new("gigabytes").command("free -g"))
}

fn create_uptime_tests() -> TestSuite {
    TestSuite::new("uptime command tests")
        .add_test(TestCase::new("default").command("uptime"))
        .add_test(TestCase::new("pretty").command("uptime -p"))
        .add_test(TestCase::new("since").command("uptime -s"))
}
```

### 2. 使用配置文件

创建可重用的配置：

```rust
fn test_config() -> TestConfig {
    TestConfig::new()
        .native_binary(PathBuf::from("/usr/bin"))
        .rust_binary(PathBuf::from("./target/debug"))
        .timeout(Duration::from_secs(30))
        .retry_count(3)
}
```

### 3. 错误处理

妥善处理测试错误：

```rust
match executor.run_test(&test) {
    Ok(result) => {
        if !result.passed() {
            eprintln!("Test failed: {}", result.test_name);
            eprintln!("Comparison: {}", result.comparison);
        }
    }
    Err(e) => {
        eprintln!("Execution error: {}", e);
    }
}
```

### 4. 生成报告

始终生成报告以便分析：

```rust
let reporter = TestReporter::html();
let report = reporter.generate_suite_report(&result);

// 确保目录存在
std::fs::create_dir_all("test-results")?;
std::fs::write("test-results/report.html", report)?;

println!("Report saved to: test-results/report.html");
```

## 运行测试

### 运行所有测试

```bash
cargo test
```

### 运行特定测试

```bash
cargo test example_free_test
```

### 运行测试套件

```bash
cargo test example_test_suite
```

### 显示输出

```bash
cargo test -- --nocapture
```

### 运行被忽略的测试

```bash
cargo test -- --ignored
```

## 故障排查

### 问题：找不到二进制文件

**解决方案**：确保二进制文件已编译并且路径正确

```bash
# 编译 Rust 实现
cargo build --all

# 检查文件是否存在
ls -la ./target/debug/free
ls -la /usr/bin/free
```

### 问题：测试超时

**解决方案**：增加超时时间

```rust
let config = TestConfig::new()
    .timeout(Duration::from_secs(60));
```

### 问题：输出不一致

**解决方案**：
1. 检查环境变量（如 `LC_ALL`）
2. 确保系统状态稳定
3. 使用重试机制

```rust
let config = TestConfig::new()
    .retry_count(5)
    .retry_delay(Duration::from_millis(200));
```

## 示例

完整示例请参考 [`tests/example_test.rs`](../example_test.rs)。

## 下一步

- 查看 [TESTING_FRAMEWORK_DESIGN.md](../../TESTING_FRAMEWORK_DESIGN.md) 了解框架设计
- 实现第二阶段：高级验证器
- 添加更多命令特定的测试

## 贡献

欢迎贡献代码和改进建议！