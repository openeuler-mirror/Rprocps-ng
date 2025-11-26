# Rprocps-ng 集成测试

本目录包含 Rprocps-ng 项目的集成测试和兼容性验证框架。

## 目录结构

```
tests/
├── README.md                    # 本文件
├── framework/                   # 测试框架核心代码
│   ├── mod.rs                  # 模块定义和数据结构
│   ├── config.rs               # 测试配置
│   ├── executor.rs             # 测试执行器
│   ├── validator.rs            # 输出验证器
│   ├── comparator.rs           # 输出比较器
│   ├── reporter.rs             # 测试报告生成器
│   ├── helpers.rs              # 辅助函数和预定义测试套件
│   ├── numeric/                # 数值验证（Phase 2）
│   │   └── mod.rs
│   ├── README.md               # 框架详细文档
│   ├── QUICKSTART.md           # 快速开始指南
│   ├── IMPLEMENTATION_STATUS.md # 实现状态
│   ├── PHASE1_SUMMARY.md       # Phase 1 总结
│   ├── PHASE2_IMPLEMENTATION_GUIDE.md # Phase 2 指南
│   └── FINAL_SUMMARY.md        # 完成总结
│
├── compatibility_tests.rs       # 兼容性测试
└── example_test.rs             # 框架使用示例
```

## 测试框架

测试框架用于验证 Rust 实现的 procps-ng 工具与原生 procps-ng 的输出完全一致。

### 主要特性

- ✅ **自动化执行** - 自动运行原生和 Rust 命令并对比
- ✅ **多种验证策略** - 字节级、行级、正则表达式验证
- ✅ **灵活的比较方式** - 精确比较、结构化比较
- ✅ **丰富的报告格式** - 文本、HTML、JSON 报告
- ✅ **预定义测试套件** - 覆盖常用命令和参数组合

### 快速开始

```bash
# 运行所有兼容性测试
cargo test --test compatibility_tests -- --ignored --nocapture

# 运行特定命令的测试
cargo test --test compatibility_tests test_free_compatibility -- --ignored --nocapture
cargo test --test compatibility_tests test_uptime_compatibility -- --ignored --nocapture
cargo test --test compatibility_tests test_ps_compatibility -- --ignored --nocapture
```

### 查看测试报告

测试完成后，HTML 报告会保存在项目根目录的 `test-results/` 目录：

```bash
firefox test-results/free_compatibility.html
```

## 文档

- **[快速开始](framework/QUICKSTART.md)** - 5分钟上手指南
- **[详细文档](framework/README.md)** - 完整功能说明和使用方法
- **[实现状态](framework/IMPLEMENTATION_STATUS.md)** - 当前进度和计划
- **[完成总结](framework/FINAL_SUMMARY.md)** - 项目成果总结

## 测试覆盖

| 命令 | 测试用例数 | 参数覆盖 | 状态 |
|------|-----------|---------|------|
| free | 11 | -b, -k, -m, -g, -h, -w, -t, -l | ✅ |
| uptime | 3 | 默认, -p, -s | ✅ |
| ps | 5+ | 基础参数 | ✅ |
| pidof | 4 | -s, -x, -o | ✅ |
| pwdx | 2 | 基础功能 | ✅ |

## 添加新测试

### 1. 使用预定义测试套件

```rust
use framework::{TestExecutor, TestConfig, create_free_test_suite};

let config = TestConfig::new()
    .native_binary(PathBuf::from("/usr/bin"))
    .rust_binary(PathBuf::from("./target/debug"));

let executor = TestExecutor::new(config);
let suite = create_free_test_suite();
let result = executor.run_suite(&suite)?;
```

### 2. 创建自定义测试

```rust
use framework::{TestSuite, TestCase};

let suite = TestSuite::new("My Custom Tests")
    .add_test(
        TestCase::new("test1")
            .command("free -h")
    )
    .add_test(
        TestCase::new("test2")
            .command("free -m")
    );
```

## 与项目其他测试的关系

### 单元测试

各个 crate 的单元测试位于各自的 `crates/*/tests/` 目录：

- `crates/free/tests/` - free 命令的单元测试
- `crates/uptime/tests/` - uptime 命令的单元测试
- `crates/ps/tests/` - ps 命令的单元测试
- 等等

### 集成测试（本目录）

本目录的测试是**跨 crate 的集成测试**，用于：

1. 验证 Rust 实现与原生工具的兼容性
2. 端到端测试完整的命令执行流程
3. 对比输出格式和数值的完全一致性

### 测试层次

```
┌─────────────────────────────────────┐
│   集成测试 (tests/)                  │
│   - 兼容性验证                       │
│   - 端到端测试                       │
│   - 输出对比                         │
└─────────────────────────────────────┘
              ↑
┌─────────────────────────────────────┐
│   单元测试 (crates/*/tests/)         │
│   - 功能测试                         │
│   - 模块测试                         │
│   - 边界条件测试                     │
└─────────────────────────────────────┘
              ↑
┌─────────────────────────────────────┐
│   实现代码 (crates/*/src/)           │
└─────────────────────────────────────┘
```

## 常见问题

### Q: 测试失败显示 "Binary not found"

**A**: 确保已编译对应的工具：

```bash
cargo build
# 或编译特定工具
cargo build -p free
cargo build -p uptime
```

### Q: 如何调试失败的测试？

**A**: 

1. 查看 HTML 报告中的详细差异
2. 使用 `--nocapture` 查看完整输出
3. 手动运行命令对比：

```bash
/usr/bin/free -h
./target/debug/free -h
```

### Q: 动态数据导致测试失败怎么办？

**A**: 参考 [`TEST_FAILURE_ANALYSIS.md`](../TEST_FAILURE_ANALYSIS.md) 了解动态数据问题的处理方案。

## 贡献

欢迎贡献：

- 添加新的测试用例
- 改进验证器和比较器
- 完善文档和示例
- 报告 bug 和问题

## 许可

与主项目保持一致。