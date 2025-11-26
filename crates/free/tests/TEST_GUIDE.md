# free 命令测试指南

## 测试概述

本测试套件为 `free` 命令提供全面的测试覆盖，包括：

1. **正常功能测试** - 验证各种命令行选项的基本功能
2. **边界值测试** - 测试极端值和边界条件
3. **异常和错误测试** - 验证错误处理和异常情况
4. **交互测试** - 测试选项组合和复杂场景
5. **数据模型测试** - 验证数据结构的正确性
6. **收集器测试** - 测试内存信息收集功能
7. **格式化器测试** - 测试输出格式化功能
8. **单位转换测试** - 验证各种单位转换的正确性
9. **实际系统测试** - 在真实系统上测试
10. **回归测试** - 防止已知问题再次出现

## 测试文件结构

```
crates/free/tests/
├── integration_test.rs  # 主集成测试文件
├── units_test.rs        # 单位转换专项测试
└── TEST_GUIDE.md        # 本文档
```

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

## 测试覆盖详情

### 1. 正常功能测试 (normal_functionality)

测试所有基本命令行选项：

- ✅ `test_default_output` - 默认输出
- ✅ `test_bytes_unit` - 字节单位 (-b)
- ✅ `test_kibi_unit` - KiB 单位 (-k)
- ✅ `test_mebi_unit` - MiB 单位 (-m)
- ✅ `test_gibi_unit` - GiB 单位 (-g)
- ✅ `test_human_readable` - 人类可读格式 (-h)
- ✅ `test_si_units` - SI 单位 (--si)
- ✅ `test_wide_mode` - 宽模式 (-w)
- ✅ `test_total_mode` - 总计模式 (-t)
- ✅ `test_lohi_mode` - Low/High 内存 (-l)
- ✅ `test_committed_mode` - 提交内存 (-v)
- ✅ `test_line_mode` - 单行模式 (-L)
- ✅ `test_help_flag` - 帮助信息 (--help)
- ✅ `test_version_flag` - 版本信息 (-V)

### 2. 边界值测试 (boundary_tests)

测试极端情况：

- ✅ `test_zero_memory` - 零内存值
- ✅ `test_max_memory_values` - 最大内存值
- ✅ `test_human_readable_with_zero` - 零值的人类可读格式
- ✅ `test_human_readable_with_large_values` - 大值的人类可读格式
- ✅ `test_very_small_interval` - 极小的刷新间隔
- ✅ `test_very_large_count` - 极大的计数值
- ✅ `test_decimal_units_with_si` - 十进制单位
- ✅ `test_all_decimal_units` - 所有十进制单位
- ✅ `test_all_binary_units` - 所有二进制单位

### 3. 异常和错误测试 (error_tests)

测试错误处理：

- ✅ `test_negative_interval` - 负数刷新间隔
- ✅ `test_negative_count` - 负数计数
- ✅ `test_zero_interval` - 零刷新间隔
- ✅ `test_zero_count` - 零计数
- ✅ `test_conflicting_units_prevented_by_clap` - 冲突的单位选项
- ✅ `test_invalid_float_handled_by_clap` - 无效的浮点数
- ✅ `test_memory_stats_saturation` - 内存统计饱和算术

### 4. 交互测试 (interaction_tests)

测试选项组合：

- ✅ `test_human_readable_with_si` - 人类可读 + SI 单位
- ✅ `test_wide_with_total` - 宽模式 + 总计
- ✅ `test_lohi_with_committed` - Low/High + 提交内存
- ✅ `test_all_display_options` - 所有显示选项组合
- ✅ `test_human_readable_with_wide` - 人类可读 + 宽模式
- ✅ `test_line_mode_ignores_other_options` - 单行模式忽略其他选项
- ✅ `test_interval_with_count` - 间隔 + 计数
- ✅ `test_unit_with_human_readable` - 单位 + 人类可读
- ✅ `test_si_with_binary_unit` - SI + 二进制单位
- ✅ `test_complex_combination` - 复杂选项组合

### 5. 数据模型测试 (model_tests)

测试数据结构：

- ✅ `test_memory_info_builder` - MemoryInfo 构建器模式
- ✅ `test_memory_stats_clone` - MemoryStats 克隆
- ✅ `test_memory_stats_default` - MemoryStats 默认值

### 6. 收集器测试 (collector_tests)

测试内存信息收集：

- ✅ `test_collector_creation` - 收集器创建
- ✅ `test_collector_default` - 收集器默认构造
- ✅ `test_collect_basic` - 基本收集
- ✅ `test_collect_with_options` - 带选项的收集
- ✅ `test_clear_cache` - 清除缓存

### 7. 格式化器测试 (formatter_tests)

测试输出格式化：

- ✅ `test_formatter_creation` - 格式化器创建
- ✅ `test_format_table_output_structure` - 表格输出结构
- ✅ `test_format_line_output_structure` - 单行输出结构
- ✅ `test_format_with_different_units` - 不同单位的格式化

### 8. 单位转换测试 (unit_conversion_tests)

测试单位转换：

- ✅ `test_bytes_conversion` - 字节转换
- ✅ `test_kibi_to_mebi_conversion` - KiB 到 MiB 转换
- ✅ `test_si_vs_binary_units` - SI 单位 vs 二进制单位

### 9. 实际系统测试 (system_tests)

在真实系统上测试：

- ✅ `test_real_system_collection` - 真实系统数据收集
- ✅ `test_real_system_all_options` - 真实系统所有选项
- ✅ `test_real_system_formatting` - 真实系统格式化

### 10. 回归测试 (regression_tests)

防止已知问题：

- ✅ `test_swap_calculation` - Swap 计算正确性
- ✅ `test_available_memory_logic` - 可用内存逻辑
- ✅ `test_buff_cache_calculation` - buff/cache 计算
- ✅ `test_total_row_calculation` - Total 行计算

## 测试统计

- **总测试数**: 70+
- **测试模块**: 10
- **代码覆盖率**: 目标 >80%

## 持续集成

测试应该在以下情况下运行：

1. 每次代码提交前
2. Pull Request 创建时
3. 合并到主分支前
4. 定期自动化测试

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