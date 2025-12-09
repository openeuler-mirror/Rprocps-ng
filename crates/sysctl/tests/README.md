# sysctl 测试文档

本文档说明 sysctl 工具的测试结构、组织原则、运行方式和日志管理。

## 测试结构

```
crates/sysctl/tests/
├── README.md                 # 本文档
├── common/
│   └── mod.rs               # 测试公共模块
├── integration_test.rs      # 集成测试入口
├── compat_help.rs           # 帮助信息兼容性测试（计划中）
├── compat_read.rs           # 读取参数兼容性测试（计划中）
├── compat_display_all.rs    # 显示所有参数兼容性测试（计划中）
├── compat_write.rs          # 写入参数兼容性测试（计划中）
├── compat_load.rs           # 加载配置兼容性测试（计划中）
├── compat_error.rs          # 错误处理兼容性测试（计划中）
├── compat_output.rs         # 输出格式兼容性测试（计划中）
└── property_test.rs         # 属性基测试（计划中）
```

## 测试类型

### 1. 单元测试

位于 `src/` 目录下各模块内部，测试单个函数或结构体的行为。

```bash
# 运行单元测试
cargo test -p sysctl --lib
```

### 2. 集成测试

位于 `tests/` 目录下，测试模块间的协作和整体功能。

```bash
# 运行集成测试
cargo test -p sysctl --test integration_test
```

### 3. 兼容性测试

以 `compat_` 前缀命名，验证重构版本与原生 procps-ng sysctl 的行为一致性。

```bash
# 运行所有兼容性测试
cargo test -p sysctl --test 'compat_*'

# 运行特定兼容性测试
cargo test -p sysctl --test compat_help
```

### 4. 属性基测试

位于 `property_test.rs`，使用属性基测试（Property-Based Testing）验证核心逻辑的正确性。

```bash
# 运行属性基测试
cargo test -p sysctl --test property_test
```

## 测试组织原则

### 命名规范

- 单元测试：`test_<功能描述>`
- 兼容性测试：`test_compat_<功能描述>`
- 属性基测试：`test_prop_<属性描述>`

### 测试宏

测试框架提供两个宏简化测试编写：

#### `compat_test!` 宏

用于兼容性测试，自动检查系统 sysctl 命令可用性：

```rust
compat_test!(test_compat_help_exit_code, {
    let our_result = common::run_sysctl_command(&["--help"]);
    let system_result = common::run_system_sysctl_command(&["--help"]).unwrap();
    common::assert_exit_code_compatible_with_log(
        "test_compat_help_exit_code",
        &["--help"],
        &our_result,
        &system_result,
    );
});
```

#### `basic_test!` 宏

用于不需要系统命令的基础功能测试：

```rust
basic_test!(test_basic_help_contains_usage, {
    let result = common::run_sysctl_command(&["--help"]);
    assert!(result.is_success());
    common::assert_output_contains(&result.stdout, "Usage", "应包含 Usage");
});
```

### 断言函数

测试框架提供多种断言函数：

| 函数 | 用途 |
|------|------|
| `assert_success()` | 断言命令执行成功 |
| `assert_failure()` | 断言命令执行失败 |
| `assert_exit_code()` | 断言退出码 |
| `assert_output_contains()` | 断言输出包含指定字符串 |
| `assert_output_not_contains()` | 断言输出不包含指定字符串 |
| `assert_results_compatible_with_log()` | 断言两个结果完全兼容 |
| `assert_results_compatible_stdout_only_with_log()` | 断言退出码和 stdout 兼容 |
| `assert_exit_code_compatible_with_log()` | 断言退出码兼容 |

## 运行方式

### 运行所有测试

```bash
cargo test -p sysctl
```

### 运行特定测试

```bash
# 按名称过滤
cargo test -p sysctl test_help

# 运行特定测试文件
cargo test -p sysctl --test integration_test
```

### 显示测试输出

```bash
cargo test -p sysctl -- --nocapture
```

### 运行被忽略的测试

```bash
cargo test -p sysctl -- --ignored
```

### 并行控制

```bash
# 单线程运行（避免日志交错）
cargo test -p sysctl -- --test-threads=1
```

## 日志管理

### 日志位置

兼容性测试日志存储在项目根目录下：

```
target/test-logs/sysctl/
├── sysctl_compat_test_1702345678.log
├── sysctl_compat_test_1702345679.log
└── ...
```

### 日志格式

每个测试记录包含以下信息：

```
--- 测试: test_compat_help_exit_code ---
时间戳: 1702345678

命令参数: sysctl --help

【重构版本】
退出码: 0
标准输出 (1234 字节, 45 行):
Usage: sysctl [options] [variable[=value] ...]
...
标准错误: (空)

【原生版本】
退出码: 0
标准输出 (1234 字节, 45 行):
Usage: sysctl [options] [variable[=value] ...]
...
标准错误: (空)

【比较结果】
退出码匹配: ✓
标准输出匹配: ✓
标准错误匹配: ✓
================================================================================
```

### 日志配置

日志系统通过 `LogConfig` 结构配置：

```rust
pub struct LogConfig {
    /// 日志根目录（默认: target/test-logs）
    pub log_dir: PathBuf,
    /// 工具名称（默认: sysctl）
    pub tool_name: String,
    /// 最大保留日志文件数量（默认: 10）
    pub max_log_files: usize,
}
```

### 日志轮转

- 每次测试运行创建新的日志文件
- 自动清理超过 `max_log_files` 数量的旧日志
- 保留最新的日志文件

## 测试统计

### 查看测试统计

```bash
# 运行测试并显示统计
cargo test -p sysctl 2>&1 | tail -5
```

输出示例：

```
test result: ok. 42 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out
```

### 统计说明

| 字段 | 说明 |
|------|------|
| passed | 通过的测试数量 |
| failed | 失败的测试数量 |
| ignored | 被忽略的测试数量（如系统无 sysctl 命令） |
| measured | 基准测试数量 |
| filtered out | 被过滤的测试数量 |

### 生成测试报告

```bash
# 使用 cargo-nextest（需要安装）
cargo nextest run -p sysctl --profile ci

# 使用 cargo-tarpaulin 生成覆盖率报告（需要安装）
cargo tarpaulin -p sysctl --out Html
```

## 兼容性测试说明

### 系统要求

兼容性测试需要系统安装 procps-ng 的 sysctl 命令。测试框架会自动检测以下路径：

- `/usr/sbin/sysctl`
- `/sbin/sysctl`

如果系统没有 sysctl 命令，兼容性测试会自动跳过。

### 环境变量

兼容性测试设置以下环境变量确保输出一致性：

- `LANG=C`
- `LC_ALL=C`

### 权限要求

部分测试（如写入参数）需要 root 权限。这些测试会在文件中标注说明。

## 相关文档

- [需求文档](../../../.kiro/specs/sysctl/requirements.md)
- [设计文档](../../../.kiro/specs/sysctl/design.md)
- [任务列表](../../../.kiro/specs/sysctl/tasks.md)
