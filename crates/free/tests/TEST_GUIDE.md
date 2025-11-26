# free 命令测试详细指南

> 💡 **快速开始**：请先阅读 [README.md](README.md) 了解测试概览

本文档提供详细的测试说明、最佳实践和故障排除指南。

## 测试架构

### 三层测试结构

```
┌─────────────────────────────────────────┐
│ 集成测试 (tests/)                        │
│ - integration_test.rs: 功能完整性        │
│ - units_test.rs: 单位转换集成            │
└─────────────────────────────────────────┘
              ↓ 测试
┌─────────────────────────────────────────┐
│ 实现代码 (src/)                          │
│ - cli.rs, collector.rs, formatter.rs    │
│ - units.rs (含内部单元测试)              │
└─────────────────────────────────────────┘
```

### 测试职责划分

- **integration_test.rs**: 端到端功能测试，验证各模块协同工作
- **units_test.rs**: UnitConverter 与 CLI 的集成测试
- **units.rs (mod tests)**: UnitConverter 内部实现的单元测试

## 运行测试

### 运行所有测试

```bash
cd crates/free
cargo test
```

### 运行特定测试模块

```bash
# 运行正常功能测试
cargo test normal_functionality

# 运行边界值测试
cargo test boundary_tests

# 运行错误测试
cargo test error_tests

# 运行交互测试
cargo test interaction_tests

# 运行单位转换测试
cargo test unit_conversion_tests

# 运行系统测试
cargo test system_tests

# 运行回归测试
cargo test regression_tests
```

### 运行单个测试

```bash
cargo test test_default_output
cargo test test_human_readable
cargo test test_wide_mode
```

### 显示测试输出

```bash
cargo test -- --nocapture
```

### 运行测试并显示详细信息

```bash
cargo test -- --nocapture --test-threads=1
```

## 测试模块详解

### integration_test.rs 模块

| 模块 | 测试数 | 用途 |
|------|--------|------|
| `normal_functionality` | 14 | 基本命令行选项验证 |
| `boundary_tests` | 9 | 极端值和边界条件 |
| `error_tests` | 7 | 错误处理和异常情况 |
| `interaction_tests` | 10 | 选项组合和复杂场景 |
| `model_tests` | 3 | 数据结构验证 |
| `collector_tests` | 5 | 内存信息收集 |
| `formatter_tests` | 4 | 输出格式化 |
| `unit_conversion_tests` | 2 | 格式化集成（简化版） |
| `system_tests` | 3 | 真实系统环境 |
| `regression_tests` | 4 | 防止已知问题 |

### units_test.rs 测试

专注于 UnitConverter 与 CLI 的集成：

- **CLI 集成**: 验证命令行参数正确传递给转换器
- **所有单位**: 测试所有二进制和十进制单位
- **人类可读**: 自动单位选择和格式化
- **边界情况**: 零值、大值、溢出处理
- **组合场景**: SI + 二进制单位等复杂情况

> 💡 **提示**: 详细的测试列表请参考 [README.md](README.md)

## 添加新测试

当添加新功能时，请确保：

1. 在相应的测试模块中添加测试
2. 更新本文档
3. 确保所有测试通过
4. 检查代码覆盖率

### 测试命名规范

- 使用描述性名称：`test_<功能>_<场景>`
- 例如：`test_human_readable_with_large_values`

### 测试结构

```rust
#[test]
fn test_feature_name() {
    // 1. 准备 (Arrange)
    let cli = Cli::parse_from(["free", "-h"]);
    
    // 2. 执行 (Act)
    let result = some_function(&cli);
    
    // 3. 断言 (Assert)
    assert!(result.is_ok());
}
```

## 已知限制

1. 某些测试依赖于真实系统状态
2. Low/High 内存测试在 64 位系统上可能显示为 0
3. 刷新间隔测试可能受系统负载影响

## 故障排除

### 测试失败

如果测试失败：

1. 检查错误消息
2. 使用 `--nocapture` 查看详细输出
3. 单独运行失败的测试
4. 检查系统状态（内存、权限等）

### 性能问题

如果测试运行缓慢：

1. 使用 `--test-threads=1` 串行运行
2. 检查是否有死循环或长时间等待
3. 考虑使用 mock 数据而不是真实系统数据

## 参考资料

- [Rust 测试文档](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [procps-ng free 源码](https://gitlab.com/procps-ng/procps)
- [free 命令手册](https://man7.org/linux/man-pages/man1/free.1.html)

## 维护者

测试套件由 Rprocps-ng 项目团队维护。

如有问题或建议，请提交 Issue 或 Pull Request。