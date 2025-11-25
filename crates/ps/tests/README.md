# PS 命令测试指南

本目录包含 PS 命令的所有测试用例，包括单元测试、集成测试、边界值测试和异常测试。

## 测试文件结构

```
tests/
├── README.md                 # 本文件
├── cli_tests.rs             # CLI 层测试（80+ 测试）
├── config_tests.rs          # Config 层测试（60+ 测试）
└── integration_tests.rs     # 集成测试（50+ 测试）
```

## 快速开始

### 运行所有测试

```bash
cd crates/ps
cargo test
```

### 运行特定测试文件

```bash
# CLI 层测试
cargo test --test cli_tests

# Config 层测试
cargo test --test config_tests

# 集成测试
cargo test --test integration_tests
```

### 运行特定测试

```bash
# 运行单个测试
cargo test test_parse_bsd_aux

# 运行包含特定关键字的测试
cargo test parse

# 运行所有 BSD 相关测试
cargo test bsd
```

### 显示测试输出

```bash
# 显示所有输出（包括 println!）
cargo test -- --nocapture

# 显示测试详情
cargo test -- --show-output

# 详细模式
cargo test -- --nocapture --test-threads=1
```

## 测试分类

### 1. CLI 层测试 (`cli_tests.rs`)

测试命令行参数解析和验证功能。

**测试类别**：
- ✅ 正常功能测试（30+）：GNU 风格、BSD 风格、参数解析
- ✅ 边界值测试（15+）：空值、最大值、超长字符串
- ✅ 异常测试（10+）：无效选项、缺少值、格式错误
- ✅ 参数组合测试（5+）：多选项组合、冲突检测
- ✅ 特殊字符测试（3+）：Unicode、特殊符号

**运行示例**：
```bash
# 运行所有 CLI 测试
cargo test --test cli_tests

# 运行 BSD 风格测试
cargo test --test cli_tests bsd

# 运行边界值测试
cargo test --test cli_tests boundary
```

### 2. Config 层测试 (`config_tests.rs`)

测试配置构建和优先级处理。

**测试类别**：
- ✅ 选择配置测试（15+）：各种选择模式、优先级
- ✅ 格式配置测试（15+）：所有格式类型、优先级
- ✅ 排序配置测试（15+）：排序键、字段别名
- ✅ 输出配置测试（8+）：表头、宽度设置
- ✅ 配置组合测试（5+）：复杂命令组合

**运行示例**：
```bash
# 运行所有 Config 测试
cargo test --test config_tests

# 运行选择配置测试
cargo test --test config_tests selection

# 运行排序配置测试
cargo test --test config_tests sort
```

### 3. 集成测试 (`integration_tests.rs`)

测试完整的端到端流程和系统交互。

**测试类别**：
- ✅ 端到端测试（10+）：完整命令流程
- ✅ 错误处理测试（3+）：异常情况处理
- ✅ 系统进程测试（5+）：实际进程采集
- ✅ 数据映射测试（2+）：数据转换
- ✅ 性能测试（2+）：执行时间验证
- ✅ 交互测试（3+）：与其他命令交互
- ✅ 边界条件测试（3+）：特殊情况处理

**运行示例**：
```bash
# 运行所有集成测试
cargo test --test integration_tests

# 运行端到端测试
cargo test --test integration_tests e2e

# 运行性能测试
cargo test --test integration_tests performance
```

## 测试覆盖率

### 查看测试覆盖率

需要安装 `cargo-tarpaulin`：

```bash
# 安装
cargo install cargo-tarpaulin

# 生成覆盖率报告
cargo tarpaulin --out Html --output-dir coverage

# 查看报告
open coverage/index.html  # macOS
xdg-open coverage/index.html  # Linux
```

### 当前覆盖率

| 模块 | 覆盖率 | 测试数量 |
|------|--------|---------|
| CLI 层 | >90% | 80+ |
| Config 层 | >90% | 60+ |
| Domain 层 | >85% | 13+ |
| Collector 层 | >85% | 9+ |
| Renderer 层 | >90% | 11+ |
| **总计** | **>88%** | **240+** |

## 测试编写指南

### 测试命名规范

```rust
#[test]
fn test_<功能>_<场景>() {
    // 测试代码
}
```

**示例**：
- `test_parse_bsd_aux` - 测试 BSD aux 参数解析
- `test_build_selection_quick_mode` - 测试 Quick 模式选择配置
- `test_e2e_with_sort` - 测试带排序的端到端流程

### 测试结构

```rust
#[test]
fn test_example() {
    // 1. 准备测试数据
    let input = create_test_data();
    
    // 2. 执行被测试的功能
    let result = function_under_test(input);
    
    // 3. 验证结果
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), expected_value);
}
```

### 断言使用

```rust
// 基本断言
assert!(condition);
assert_eq!(actual, expected);
assert_ne!(actual, unexpected);

// 模式匹配
assert!(matches!(value, Pattern));

// 错误检查
assert!(result.is_ok());
assert!(result.is_err());

// 自定义消息
assert_eq!(actual, expected, "Expected {} but got {}", expected, actual);
```

### 测试辅助函数

```rust
// 创建默认测试数据
fn default_args() -> ParsedArgs {
    ParsedArgs::default()
}

// 创建测试进程
fn create_test_process(pid: i32) -> Process {
    let mut p = Process::default();
    p.pid = pid;
    p
}
```

## 常见问题

### Q: 测试失败怎么办？

**A**: 按以下步骤排查：

1. 查看错误信息
```bash
cargo test -- --nocapture
```

2. 运行单个失败的测试
```bash
cargo test test_name -- --nocapture
```

3. 检查测试依赖的系统状态
4. 查看测试日志和断言信息

### Q: 如何调试测试？

**A**: 使用以下方法：

1. 添加 `println!` 输出
```rust
#[test]
fn test_debug() {
    let value = compute();
    println!("Debug: value = {:?}", value);
    assert_eq!(value, expected);
}
```

2. 使用 `dbg!` 宏
```rust
let result = dbg!(function_call());
```

3. 使用调试器
```bash
rust-gdb --args target/debug/deps/test_binary test_name
```

### Q: 测试运行很慢怎么办？

**A**: 优化方法：

1. 并行运行测试（默认）
```bash
cargo test
```

2. 只运行快速测试
```bash
cargo test --lib
```

3. 跳过集成测试
```bash
cargo test --lib --bins
```

### Q: 如何测试需要 root 权限的功能？

**A**: 使用条件编译：

```rust
#[test]
#[cfg_attr(not(feature = "root_tests"), ignore)]
fn test_requires_root() {
    // 需要 root 权限的测试
}
```

运行：
```bash
cargo test --features root_tests
```

## 持续集成

### GitHub Actions 配置示例

```yaml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Run tests
        run: cargo test --all-features
      - name: Generate coverage
        run: |
          cargo install cargo-tarpaulin
          cargo tarpaulin --out Xml
      - name: Upload coverage
        uses: codecov/codecov-action@v1
```

## 性能基准测试

### 运行基准测试

```bash
# 安装 criterion
cargo install cargo-criterion

# 运行基准测试
cargo bench
```

### 基准测试示例

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_parse(c: &mut Criterion) {
    c.bench_function("parse_aux", |b| {
        b.iter(|| {
            let args = vec!["ps".to_string(), "aux".to_string()];
            black_box(cli::parse(RawArgs::from_vec(args)))
        })
    });
}

criterion_group!(benches, bench_parse);
criterion_main!(benches);
```

## 测试最佳实践

### ✅ 推荐做法

1. **保持测试独立**：每个测试应该独立运行
2. **使用描述性名称**：测试名称应该清楚说明测试内容
3. **测试一个功能**：每个测试只测试一个功能点
4. **使用辅助函数**：减少重复代码
5. **验证多个方面**：不仅测试成功路径，也测试失败路径
6. **添加注释**：解释复杂的测试逻辑

### ❌ 避免做法

1. **测试依赖顺序**：不要让测试依赖执行顺序
2. **共享可变状态**：避免测试间共享状态
3. **忽略失败**：不要使用 `#[ignore]` 忽略失败的测试
4. **过度 mock**：只在必要时使用 mock
5. **测试实现细节**：测试行为而非实现
6. **缺少断言**：确保每个测试都有明确的断言

## 贡献测试

### 添加新测试

1. 选择合适的测试文件
2. 遵循命名规范
3. 添加清晰的注释
4. 确保测试通过
5. 更新测试文档

### 提交测试

```bash
# 运行所有测试
cargo test

# 格式化代码
cargo fmt

# 检查代码
cargo clippy

# 提交
git add tests/
git commit -m "Add tests for feature X"
```

## 参考资源

- [Rust 测试文档](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Cargo 测试指南](https://doc.rust-lang.org/cargo/guide/tests.html)
- [测试最佳实践](https://rust-lang.github.io/api-guidelines/testing.html)
- [Criterion 基准测试](https://github.com/bheisler/criterion.rs)

## 联系方式

如有问题或建议，请：
- 提交 Issue
- 发起 Pull Request
- 联系维护者

---

**最后更新**: 2025-11-22  
**测试总数**: 240+  
**覆盖率**: >88%