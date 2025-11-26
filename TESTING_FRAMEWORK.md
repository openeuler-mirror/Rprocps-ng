# Rprocps-ng 测试验证框架

## 概述

本项目实现了一个全面的测试验证框架，用于确保 Rust 实现的 procps-ng 工具与原生 procps-ng 的输出**完全一致**。

## 设计目标

1. **完全复刻原生输出**：包括数值格式、空白字符、对齐方式等所有细节
2. **自动化验证**：无需手动对比，自动检测差异
3. **详细报告**：提供清晰的测试报告和差异分析
4. **灵活扩展**：支持多种验证策略和自定义测试

## 快速开始

### 1. 编译工具

```bash
cargo build
```

### 2. 运行测试

```bash
# 测试所有命令
cargo test test_all_commands_compatibility --test compatibility_tests -- --ignored --nocapture

# 测试单个命令
cargo test test_free_compatibility --test compatibility_tests -- --ignored --nocapture
cargo test test_uptime_compatibility --test compatibility_tests -- --ignored --nocapture
cargo test test_ps_compatibility --test compatibility_tests -- --ignored --nocapture
```

### 3. 查看报告

测试完成后，HTML 报告保存在 `test-results/` 目录：

```bash
firefox test-results/free_compatibility.html
```

## 框架架构

```
测试框架
├── 测试执行器 (TestExecutor)
│   ├── 命令执行
│   ├── 输出捕获
│   └── 超时控制
│
├── 验证器 (Validators)
│   ├── BasicValidator - 基本字符串比较
│   ├── LineValidator - 逐行比较
│   └── RegexValidator - 正则表达式验证
│
├── 比较器 (Comparators)
│   ├── ByteLevelComparator - 字节级精确比较
│   └── StructuredComparator - 结构化比较
│
└── 报告器 (Reporter)
    ├── 文本报告
    ├── HTML 报告
    └── JSON 报告
```

## 主要特性

### ✅ 已实现功能

- **多种验证策略**
  - 字节级精确验证
  - 逐行比较（忽略空白差异）
  - 正则表达式验证（忽略动态数据）

- **灵活的比较方式**
  - 精确比较（字节级）
  - 结构化比较（忽略格式差异）

- **丰富的报告格式**
  - 文本报告（控制台输出）
  - HTML 报告（可视化展示）
  - JSON 报告（机器可读）

- **预定义测试套件**
  - free 命令测试（7种参数组合）
  - uptime 命令测试（3种参数组合）
  - ps 命令测试（基础参数）
  - pidof 命令测试
  - pwdx 命令测试

### 🔄 计划中功能

- **数值验证器**：处理浮点数精度、单位转换
- **格式验证器**：验证列对齐、表格结构
- **动态数据处理**：自动处理时间戳、PID 等动态字段
- **命令特定验证器**：针对特定命令的专用验证逻辑

## 测试覆盖

| 命令 | 测试用例数 | 参数覆盖 | 状态 |
|------|-----------|---------|------|
| free | 7 | -b, -k, -m, -g, -h, -w, -t | ✅ |
| uptime | 3 | 默认, -p, -s | ✅ |
| ps | 5+ | 基础参数 | ✅ |
| pidof | 4 | -s, -x, -o | ✅ |
| pwdx | 2 | 基础功能 | ✅ |

## 使用示例

### 基础使用

```rust
use framework::{TestExecutor, TestConfig, TestSuite, TestCase};

// 1. 创建配置
let config = TestConfig::new()
    .native_binary(PathBuf::from("/usr/bin"))
    .rust_binary(PathBuf::from("./target/debug"));

// 2. 创建执行器
let executor = TestExecutor::new(config);

// 3. 创建测试套件
let suite = TestSuite::new("Free Tests")
    .add_test(TestCase::new("free_default").command("free"))
    .add_test(TestCase::new("free_human").command("free -h"));

// 4. 运行测试
let result = executor.run_suite(&suite)?;

// 5. 生成报告
let reporter = TestReporter::html();
let report = reporter.generate_suite_report(&result);
```

### 使用预定义测试套件

```rust
use framework::{create_free_test_suite, create_all_test_suites};

// 使用单个命令的测试套件
let suite = create_free_test_suite();
let result = executor.run_suite(&suite)?;

// 使用所有命令的测试套件
let all_suites = create_all_test_suites();
for suite in all_suites {
    let result = executor.run_suite(&suite)?;
    // 处理结果...
}
```

### 自定义验证器

```rust
use framework::{LineValidator, RegexValidator};

// 逐行验证，忽略空白差异
let validator = LineValidator::new();

// 使用正则表达式忽略动态数据
let validator = RegexValidator::new()
    .ignore_pattern(r"\d{2}:\d{2}:\d{2}")  // 忽略时间
    .ignore_pattern(r"PID:\s*\d+");        // 忽略 PID
```

## 测试报告示例

### 控制台输出

```
========================================
Free Command Compatibility Test Results
========================================
Total:  7
Passed: 7 (100.0%)
Failed: 0
Duration: 145ms

HTML report saved to: test-results/free_compatibility.html
```

### HTML 报告

HTML 报告包含：
- 测试概览（通过率、总数、失败数）
- 每个测试的详细结果
- 失败测试的差异对比
- 执行时间统计
- 可视化图表

## 目录结构

```
tests/
├── framework/                      # 测试框架核心代码
│   ├── mod.rs                     # 模块定义和数据结构
│   ├── config.rs                  # 测试配置
│   ├── executor.rs                # 测试执行器
│   ├── validator.rs               # 输出验证器
│   ├── comparator.rs              # 输出比较器
│   ├── reporter.rs                # 测试报告生成器
│   ├── helpers.rs                 # 辅助函数和预定义测试套件
│   ├── numeric/                   # 数值验证（Phase 2）
│   │   └── mod.rs
│   ├── README.md                  # 详细使用文档
│   ├── QUICKSTART.md              # 快速开始指南
│   ├── PHASE1_SUMMARY.md          # Phase 1 完成总结
│   ├── PHASE2_IMPLEMENTATION_GUIDE.md  # Phase 2 实现指南
│   └── IMPLEMENTATION_STATUS.md   # 实现状态文档
│
├── compatibility_tests.rs         # 实际兼容性测试
├── example_test.rs                # 框架使用示例
└── test-results/                  # 测试报告输出目录
    ├── free_compatibility.html
    ├── uptime_compatibility.html
    └── ...
```

## 文档资源

- **[快速开始指南](tests/framework/QUICKSTART.md)** - 5分钟上手
- **[详细使用文档](tests/framework/README.md)** - 完整功能说明
- **[实现状态](tests/framework/IMPLEMENTATION_STATUS.md)** - 当前进度和计划
- **[设计文档](TESTING_FRAMEWORK_DESIGN.md)** - 架构设计和原理

## 与原有测试方法对比

### 原有方法（Bash + diff）

```bash
# scripts/free.sh
/usr/bin/free -h > native.txt
./target/debug/free -h > rust.txt
diff native.txt rust.txt
```

**局限性**：
- ❌ 无法处理动态数据（时间戳、PID）
- ❌ 对空白字符敏感
- ❌ 缺少详细的差异分析
- ❌ 难以批量测试
- ❌ 报告不够直观

### 新框架

```rust
let suite = create_free_test_suite();
let result = executor.run_suite(&suite)?;
```

**优势**：
- ✅ 智能处理动态数据
- ✅ 灵活的验证策略
- ✅ 详细的差异分析
- ✅ 批量测试支持
- ✅ 可视化报告
- ✅ 易于扩展和维护

## 最佳实践

### 1. 选择合适的验证器

```rust
// 对于静态输出，使用字节级比较
let validator = BasicValidator::new();

// 对于有空白差异的输出，使用行级比较
let validator = LineValidator::new();

// 对于包含动态数据的输出，使用正则验证
let validator = RegexValidator::new()
    .ignore_pattern(r"\d{2}:\d{2}:\d{2}");
```

### 2. 组织测试用例

```rust
// 按功能分组
let suite = TestSuite::new("Free Memory Tests")
    .add_test(TestCase::new("default").command("free"))
    .add_test(TestCase::new("human").command("free -h"));

let suite = TestSuite::new("Free Unit Tests")
    .add_test(TestCase::new("bytes").command("free -b"))
    .add_test(TestCase::new("kilo").command("free -k"));
```

### 3. 处理测试失败

```rust
if result.has_failures() {
    for test_result in &result.results {
        if test_result.failed() {
            println!("Failed: {}", test_result.test_name);
            println!("Reason: {}", test_result.comparison);
            // 分析失败原因，调整验证策略
        }
    }
}
```

## 常见问题

### Q: 测试失败显示 "Binary not found"

**A**: 确保已编译对应的工具：
```bash
cargo build -p free
cargo build -p uptime
cargo build -p ps
```

### Q: 如何忽略动态数据？

**A**: 使用 `RegexValidator`：
```rust
let validator = RegexValidator::new()
    .ignore_pattern(r"\d{2}:\d{2}:\d{2}")  // 时间
    .ignore_pattern(r"PID:\s*\d+");        // PID
```

### Q: 如何调试失败的测试？

**A**: 
1. 查看 HTML 报告中的详细差异
2. 使用 `--nocapture` 查看完整输出
3. 手动运行命令对比

### Q: 测试通过但有细微差异？

**A**: 根据差异类型选择合适的验证器：
- 空白差异 → `LineValidator`
- 动态数据 → `RegexValidator`
- 数值精度 → 等待 Phase 2 或手动实现

## 贡献

欢迎贡献：
- 报告 bug 和测试失败案例
- 提交新的测试用例
- 改进验证器和比较器
- 完善文档

## 许可

与主项目保持一致。

---

**维护者**: Rprocps-ng 团队  
**版本**: 1.0.0  
**最后更新**: 2025-11-26