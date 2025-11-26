# free 命令测试套件

## 概述

这是 `free` 命令的完整测试套件，包含 **100+ 个测试用例**，全面覆盖命令的各个方面。

## 快速开始

```bash
# 运行所有测试
cd crates/free
cargo test

# 运行特定测试文件
cargo test --test integration_test
cargo test --test units_test
```

## 测试文件

| 文件 | 用途 | 测试数量 |
|------|------|---------|
| [`integration_test.rs`](integration_test.rs:1) | 功能集成测试 | 60+ |
| [`units_test.rs`](units_test.rs:1) | 单位转换集成测试 | 15 |
| [`TEST_GUIDE.md`](TEST_GUIDE.md:1) | 详细测试指南 | - |

## 测试覆盖

### 功能测试 ([`integration_test.rs`](integration_test.rs:1))

1. **正常功能** (14个) - 所有命令行选项
2. **边界值** (9个) - 零值、最大值、极端参数
3. **错误处理** (7个) - 负数、无效输入
4. **选项组合** (10个) - 复杂场景
5. **数据模型** (3个) - 结构验证
6. **收集器** (5个) - 内存信息收集
7. **格式化器** (4个) - 输出格式
8. **单位转换** (2个) - 格式化集成
9. **系统测试** (3个) - 真实环境
10. **回归测试** (4个) - 防止退化

### 单位转换测试 ([`units_test.rs`](units_test.rs:1))

- CLI 集成测试 - 验证 UnitConverter 与命令行参数的集成
- 所有单位类型 - 二进制单位（KiB, MiB, GiB）和十进制单位（KB, MB, GB）
- 人类可读格式 - 自动单位选择和格式化
- 边界情况 - 零值、大值、溢出处理

> **注意**：[`units.rs`](../src/units.rs:269) 中还包含单元测试（内部实现测试）

## 测试结果

```
✅ 集成测试: 60+/60+ 通过
✅ 单位测试: 15/15 通过
✅ 总计: 100+/100+ 通过
```

## 运行特定测试

```bash
# 按模块运行
cargo test normal_functionality
cargo test boundary_tests
cargo test unit_conversion_tests

# 运行单个测试
cargo test test_default_output
cargo test test_human_readable
cargo test test_unit_converter_from_cli_bytes
```

## 详细文档

📖 **[TEST_GUIDE.md](TEST_GUIDE.md)** - 完整的测试指南，包含：
- 每个测试模块的详细说明
- 运行测试的各种方法
- 添加新测试的指南
- 故障排除

## 测试层次

```
集成测试 (tests/)
  ├─ integration_test.rs  ← 功能完整性测试
  └─ units_test.rs        ← 单位转换集成测试
       ↓
单元测试 (src/)
  └─ units.rs (mod tests) ← 单位转换内部测试
```

## 贡献指南

添加新测试时：

1. **功能测试** → 添加到 [`integration_test.rs`](integration_test.rs:1) 的相应模块
2. **单位转换集成** → 添加到 [`units_test.rs`](units_test.rs:1)
3. **单位转换内部** → 添加到 [`units.rs`](../src/units.rs:269) 的 tests 模块

### 测试命名规范

```rust
#[test]
fn test_<功能>_<场景>() {
    // 测试代码
}
```

## 相关链接

- [free 命令架构文档](../ARCHITECTURE.md)
- [项目集成测试](../../../tests/README.md)
- [procps-ng 项目](https://gitlab.com/procps-ng/procps)

---

**最后更新**: 2025-11-26  
**测试状态**: ✅ 全部通过  
**测试数量**: 100+