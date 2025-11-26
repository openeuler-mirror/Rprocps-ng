# free 命令测试套件

## 概述

这是 `free` 命令的完整测试套件，包含 **100 个测试用例**，全面覆盖了命令的各个方面。

## 快速开始

### 运行所有测试

```bash
cd crates/free
cargo test
```

### 运行特定测试

```bash
# 单元测试
cargo test --lib

# 集成测试
cargo test --test integration_test

# 单位转换测试
cargo test --test units_test
```

## 测试文件

| 文件 | 描述 | 测试数量 |
|------|------|---------|
| `integration_test.rs` | 集成测试，覆盖所有功能场景 | 62 |
| `units_test.rs` | 单位转换专项测试 | 4 |
| `TEST_GUIDE.md` | 详细的测试指南和文档 | - |
| `TEST_SUMMARY.md` | 测试执行结果总结 | - |
| `README.md` | 本文档 | - |

## 测试覆盖范围

### 1. 正常功能测试 (14 个)

- ✅ 所有命令行选项
- ✅ 各种单位格式
- ✅ 显示模式（宽模式、单行模式等）
- ✅ 帮助和版本信息

### 2. 边界值测试 (9 个)

- ✅ 零值和最大值
- ✅ 极端参数值
- ✅ 所有单位的边界情况

### 3. 异常和错误测试 (7 个)

- ✅ 负数参数
- ✅ 无效输入
- ✅ 错误处理

### 4. 交互测试 (10 个)

- ✅ 选项组合
- ✅ 复杂场景
- ✅ 选项冲突处理

### 5. 其他测试 (60 个)

- ✅ 数据模型测试
- ✅ 收集器测试
- ✅ 格式化器测试
- ✅ 单位转换测试
- ✅ 实际系统测试
- ✅ 回归测试

## 测试结果

```
✅ 单元测试: 34/34 通过
✅ 集成测试: 62/62 通过
✅ 单位测试: 4/4 通过
✅ 总计: 100/100 通过
```

## 文档

- **[TEST_GUIDE.md](TEST_GUIDE.md)** - 完整的测试指南，包含：
  - 测试概述和结构
  - 运行测试的各种方法
  - 每个测试模块的详细说明
  - 添加新测试的指南
  - 故障排除

- **[TEST_SUMMARY.md](../TEST_SUMMARY.md)** - 测试执行总结，包含：
  - 测试统计信息
  - 覆盖范围详情
  - 测试质量指标
  - 已知限制和未来改进

## 测试模块

### integration_test.rs

包含 10 个测试模块：

1. **normal_functionality** - 正常功能测试
2. **boundary_tests** - 边界值测试
3. **error_tests** - 错误处理测试
4. **interaction_tests** - 交互测试
5. **model_tests** - 数据模型测试
6. **collector_tests** - 收集器测试
7. **formatter_tests** - 格式化器测试
8. **unit_conversion_tests** - 单位转换测试
9. **system_tests** - 实际系统测试
10. **regression_tests** - 回归测试

### units_test.rs

专门测试单位转换功能：

- 基本转换测试
- KiB/MiB/GiB 转换
- 单位转换器创建

## 示例

### 运行特定测试模块

```bash
# 运行正常功能测试
cargo test normal_functionality

# 运行边界值测试
cargo test boundary_tests

# 运行错误测试
cargo test error_tests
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

### 并行运行测试

```bash
cargo test -- --test-threads=4
```

## 贡献

添加新测试时，请：

1. 在适当的测试模块中添加测试
2. 使用描述性的测试名称
3. 添加清晰的注释
4. 更新相关文档
5. 确保所有测试通过

## 测试命名规范

```rust
#[test]
fn test_<功能>_<场景>() {
    // 测试代码
}
```

例如：
- `test_human_readable_with_large_values`
- `test_wide_mode_with_total`
- `test_negative_interval`

## 维护

测试套件由 Rprocps-ng 项目团队维护。

如有问题或建议，请：
- 提交 Issue
- 创建 Pull Request
- 联系维护者

## 相关链接

- [free 命令架构文档](../ARCHITECTURE.md)
- [procps-ng 项目](https://gitlab.com/procps-ng/procps)
- [free 命令手册](https://man7.org/linux/man-pages/man1/free.1.html)

---

**最后更新**: 2025-11-26  
**测试状态**: ✅ 全部通过  
**测试数量**: 100