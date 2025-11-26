# 测试框架快速开始指南

## 概述

本测试框架用于验证 Rust 实现的 procps-ng 工具与原生 procps-ng 的输出完全一致。

## 前置条件

1. 已编译 Rust 版本的工具到 `target/debug/` 目录
2. 系统已安装原生 procps-ng 工具（通常在 `/usr/bin/`）

## 快速开始

### 1. 运行单个命令测试

```bash
# 测试 free 命令
cargo test test_free_compatibility --test compatibility_tests -- --ignored --nocapture

# 测试 uptime 命令
cargo test test_uptime_compatibility --test compatibility_tests -- --ignored --nocapture

# 测试 ps 命令
cargo test test_ps_compatibility --test compatibility_tests -- --ignored --nocapture
```

### 2. 运行所有兼容性测试

```bash
cargo test test_all_commands_compatibility --test compatibility_tests -- --ignored --nocapture
```

### 3. 查看测试报告

测试完成后，HTML 报告会保存在 `test-results/` 目录：

```bash
# 在浏览器中打开报告
firefox test-results/free_compatibility.html
firefox test-results/uptime_compatibility.html
firefox test-results/ps_compatibility.html
```

## 测试结果说明

### 控制台输出

```
========================================
Free Command Compatibility Test Results
========================================
Total:  5
Passed: 5 (100.0%)
Failed: 0
Duration: 123ms

HTML report saved to: test-results/free_compatibility.html
```

### HTML 报告内容

- **测试概览**：通过率、总测试数、失败数
- **详细结果**：每个测试用例的执行情况
- **失败详情**：如果有失败，显示差异对比
- **执行时间**：每个测试的耗时

## 自定义测试

### 创建新的测试套件

```rust
use framework::{TestSuite, TestCase};

let suite = TestSuite::new("My Custom Tests")
    .add_test(
        TestCase::new("test1")
            .command("free -h")
            .description("Test free with human-readable output")
    )
    .add_test(
        TestCase::new("test2")
            .command("free -m")
            .description("Test free with MB units")
    );
```

### 使用不同的验证器

```rust
use framework::{LineValidator, RegexValidator};

// 逐行验证（忽略空白差异）
let validator = LineValidator::new();

// 正则表达式验证（忽略动态数据）
let validator = RegexValidator::new()
    .ignore_pattern(r"\d{2}:\d{2}:\d{2}"); // 忽略时间戳
```

### 使用不同的比较器

```rust
use framework::{ByteLevelComparator, StructuredComparator};

// 字节级精确比较
let comparator = ByteLevelComparator::new();

// 结构化比较（忽略空白差异）
let comparator = StructuredComparator::new();
```

## 测试配置

### 修改二进制文件路径

编辑 `tests/compatibility_tests.rs` 中的 `test_config()` 函数：

```rust
fn test_config() -> TestConfig {
    TestConfig::new()
        .native_binary(PathBuf::from("/usr/bin"))  // 原生工具路径
        .rust_binary(PathBuf::from("./target/debug"))  // Rust 工具路径
}
```

### 添加超时设置

```rust
fn test_config() -> TestConfig {
    TestConfig::new()
        .native_binary(PathBuf::from("/usr/bin"))
        .rust_binary(PathBuf::from("./target/debug"))
        .timeout(std::time::Duration::from_secs(5))  // 5秒超时
}
```

## 常见问题

### Q: 测试失败，显示 "Binary not found"

**A:** 确保已编译对应的工具：

```bash
# 编译所有工具
cargo build

# 或编译特定工具
cargo build -p free
cargo build -p uptime
cargo build -p ps
```

### Q: 如何只测试特定的测试用例？

**A:** 使用 Rust 的测试过滤：

```bash
cargo test test_free -- --ignored --nocapture
```

### Q: 如何调试失败的测试？

**A:** 

1. 查看 HTML 报告中的详细差异
2. 使用 `--nocapture` 查看完整输出
3. 手动运行命令对比：

```bash
/usr/bin/free -h
./target/debug/free -h
```

### Q: 测试通过但输出有细微差异怎么办？

**A:** 根据差异类型选择合适的验证器：

- **空白差异**：使用 `LineValidator` 或 `StructuredComparator`
- **动态数据**（时间、PID）：使用 `RegexValidator` 忽略这些字段
- **数值精度**：等待 Phase 2 的 `NumericValidator`（或手动实现）

## 进阶使用

### 批量测试多个参数组合

```rust
let suite = TestSuite::new("Free Comprehensive Tests");

for unit in &["-b", "-k", "-m", "-g", "-h"] {
    suite.add_test(
        TestCase::new(&format!("free_{}", unit))
            .command(&format!("free {}", unit))
    );
}
```

### 生成 JSON 报告

```rust
use framework::{TestReporter, ReportFormat};

let reporter = TestReporter::json();
let report = reporter.generate_suite_report(&result);
std::fs::write("test-results/report.json", report)?;
```

### 并行执行测试

测试框架默认使用 Rust 的并行测试执行。如需串行执行：

```bash
cargo test -- --test-threads=1 --ignored --nocapture
```

## 下一步

- 查看 [README.md](README.md) 了解框架详细设计
- 查看 [PHASE2_IMPLEMENTATION_GUIDE.md](PHASE2_IMPLEMENTATION_GUIDE.md) 了解高级功能
- 查看 `tests/example_test.rs` 了解更多示例

## 贡献

如果发现测试框架的问题或有改进建议，请：

1. 在项目中创建 issue
2. 提交 pull request
3. 更新相关文档

## 许可

与主项目保持一致。