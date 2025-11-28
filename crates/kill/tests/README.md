# Kill 兼容性测试

本目录包含 kill 命令的兼容性测试，用于确保我们的 Rust 实现与系统原生 kill 命令（util-linux）的行为一致。

## 测试结构

### 测试文件

- [`compat_signal_sending.rs`](compat_signal_sending.rs) - 信号发送功能测试
- [`compat_error_handling.rs`](compat_error_handling.rs) - 错误处理测试
- [`compat_batch_operations.rs`](compat_batch_operations.rs) - 批量操作测试
- [`compat_output_format.rs`](compat_output_format.rs) - 输出格式测试
- [`compat_special_cases.rs`](compat_special_cases.rs) - 特殊情况测试
- [`compat_signal_list.rs`](compat_signal_list.rs) - 信号列表测试
- [`compat_help_version.rs`](compat_help_version.rs) - 帮助信息测试
- [`integration_test.rs`](integration_test.rs) - 集成测试

### 公共模块

[`common/mod.rs`](common/mod.rs) 提供了测试框架的核心功能：

- **命令执行**: [`run_kill_command()`](common/mod.rs) 和 [`run_system_kill_command()`](common/mod.rs)
- **结果比较**: [`assert_results_compatible_with_log()`](common/mod.rs)
- **日志记录**: 自动记录测试命令和输出到文件

## 日志记录功能

### 日志文件位置

测试执行时会自动生成日志文件，保存在：
```
crates/kill/target/test-logs/kill_compat_test_<timestamp>.log
```

### 日志内容

每个测试的日志包含：

1. **测试信息**
   - 测试名称
   - 时间戳
   - 命令参数

2. **重构版本输出**
   - 退出码
   - 标准输出（包含字节数和行数）
   - 标准错误（包含字节数和行数）

3. **原生版本输出**
   - 退出码
   - 标准输出（包含字节数和行数）
   - 标准错误（包含字节数和行数）

4. **比较结果**
   - 退出码是否匹配 (✓/✗)
   - 标准输出是否匹配 (✓/✗)
   - 标准错误是否匹配 (✓/✗)
   - 详细差异信息（如果不匹配）

### 日志示例

```
================================================================================
--- 测试: test_help_exit_code ---
时间戳: 1764322122

命令参数: kill --help

【重构版本】
退出码: 0
标准输出 (926 字节, 23 行):
Usage:
 kill [options] <pid>|<name>...
...

【原生版本】
退出码: 0
标准输出 (926 字节, 23 行):
Usage:
 kill [options] <pid>|<name>...
...

【比较结果】
退出码匹配: ✓
标准输出匹配: ✓
标准错误匹配: ✓
================================================================================
```

## 运行测试

### 运行所有兼容性测试

```bash
cargo test -p kill --test 'compat_*'
```

### 运行特定测试文件

```bash
cargo test -p kill --test compat_help_version
cargo test -p kill --test compat_signal_sending
```

### 运行单个测试

```bash
cargo test -p kill --test compat_help_version test_help_exit_code
```

### 查看详细输出

```bash
cargo test -p kill --test compat_help_version -- --nocapture
```

## 测试原理

### 严格比较模式

测试使用严格比较模式，要求：
- 退出码完全一致
- 标准输出完全一致
- 标准错误完全一致

任何差异都会导致测试失败，并在日志中记录详细的差异信息。

### 原生命令执行

测试框架会尝试以下路径查找原生 kill 命令：
1. `/usr/bin/kill`
2. `/bin/kill`

并设置环境变量强制使用英文输出：
- `LANG=C`
- `LC_ALL=C`

**注意**：版本信息不在兼容性测试范围内，因为：
- 重构版本使用 Cargo 默认格式：`kill 0.1.0`
- 原生版本使用 util-linux 格式：`kill from util-linux 2.39.1`

### 测试宏

使用 [`compat_test!`](common/mod.rs) 宏定义测试：

```rust
compat_test!(test_name, || {
    let args = &["--help"];
    let our_result = run_kill_command(args);
    let system_result = run_system_kill_command(args)
        .expect("System kill command should be available");

    assert_results_compatible_with_log(
        "test_name",
        args,
        &our_result,
        &system_result,
        "测试描述"
    );
});
```

## 注意事项

1. **版本测试**: 版本信息不在兼容性测试范围内，因为版本号必然不同
2. **环境依赖**: 测试需要系统安装 util-linux 的 kill 命令
3. **权限要求**: 某些测试可能需要特定权限才能执行
4. **进程依赖**: 某些测试需要创建测试进程

## 查看测试日志

测试完成后，可以查看日志文件了解详细的测试结果：

```bash
# 查看最新的日志文件
ls -lt crates/kill/target/test-logs/ | head -5

# 查看特定日志文件
cat crates/kill/target/test-logs/kill_compat_test_<timestamp>.log

# 搜索失败的测试
grep -A 20 "✗" crates/kill/target/test-logs/kill_compat_test_*.log
```

## 贡献指南

添加新的兼容性测试时：

1. 在适当的测试文件中添加测试用例
2. 使用 [`compat_test!`](common/mod.rs) 宏定义测试
3. 使用 [`assert_results_compatible_with_log()`](common/mod.rs) 进行断言
4. 提供清晰的测试描述
5. 确保测试可以独立运行

## 故障排查

### 测试失败

如果测试失败：
1. 查看测试输出中的错误信息
2. 检查日志文件中的详细差异
3. 确认原生 kill 命令是否可用
4. 验证测试环境是否正确

### 日志文件未生成

如果日志文件未生成：
1. 确认 `target/test-logs/` 目录存在
2. 检查文件系统权限
3. 查看测试是否实际执行了比较操作