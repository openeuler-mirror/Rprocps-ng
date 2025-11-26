# kill

向进程发送信号的命令行工具。

## 概述

`kill` 是 Rprocps-ng 项目的一部分，用 Rust 重写的 procps-ng kill 命令。它提供了类型安全的信号发送功能，同时保持与原版 kill 命令的完全兼容性。

## 特性

- ✅ 支持所有标准 POSIX 信号
- ✅ 支持实时信号（SIGRTMIN-SIGRTMAX）
- ✅ 类型安全的信号处理
- ✅ 多种信号格式（数字、名称、别名）
- ✅ 批量进程信号发送
- ✅ 进程组支持

## 使用方法

### 基本用法

```bash
# 发送默认信号（SIGTERM）
kill 1234

# 指定信号（多种格式）
kill -9 1234
kill -KILL 1234
kill -SIGKILL 1234
kill -s KILL 1234
kill --signal KILL 1234

# 发送到进程组
kill -TERM -1234

# 批量发送
kill -9 1234 5678 9012
```

### 列出信号

```bash
# 单行格式
kill -l

# 表格格式
kill -L

# 查询信号
kill -l 15        # 输出: TERM
kill -l TERM      # 输出: 15
```

### 实时信号

```bash
# 发送实时信号
kill -SIGRTMIN 1234
kill -SIGRTMIN+5 1234
kill -34 1234     # SIGRTMIN
kill -39 1234     # SIGRTMIN+5
```

## 命令行选项

| 选项 | 长选项 | 描述 |
|------|--------|------|
| `-s SIGNAL` | `--signal SIGNAL` | 指定要发送的信号 |
| `-l [SIGNAL]` | `--list [SIGNAL]` | 列出信号或查询信号 |
| `-L` | `--table` | 以表格形式列出信号 |
| `-v` | `--verbose` | 详细模式 |
| `-h` | `--help` | 显示帮助 |
| `-V` | `--version` | 显示版本 |
| `-SIGNAL` | - | 短格式指定信号（如 -9） |

## 退出码

- `0`: 所有信号发送成功
- `1`: 至少一个信号发送失败
- `2`: 语法错误或无效选项

## 架构设计

本实现充分利用了 Rust 的类型系统和内存安全特性：

- **类型安全的信号**：使用枚举而非整数表示信号
- **内存安全**：无缓冲区溢出、悬垂指针等问题
- **零成本抽象**：性能与 C 版本相当
- **清晰的错误处理**：使用 Result 类型

详细的架构设计请参考：[架构文档](../../docs/architecture/kill.md)

## 开发状态

🚧 **开发中** - 当前处于 Phase 0（项目初始化）阶段

查看详细的实现计划：[实现计划](../../docs/architecture/kill-implementation-plan.md)

## 依赖

- `libproc`: 进程信息访问（用于进程验证）
- `libc`: 系统调用接口（kill 函数）

## 构建

```bash
# 构建
cargo build --package kill

# 构建 release 版本
cargo build --package kill --release

# 运行
cargo run --package kill -- --help
```

## 测试

```bash
# 运行所有测试
cargo test --package kill

# 运行单元测试
cargo test --package kill --lib

# 运行集成测试
cargo test --package kill --test integration_test
```

## 兼容性

本实现与 procps-ng 的 kill 命令完全兼容：

- ✅ 相同的命令行选项
- ✅ 相同的输出格式
- ✅ 相同的退出码
- ✅ 相同的错误消息

## 许可证

GPL-2.0-or-later（与 procps-ng 保持一致）

## 贡献

欢迎贡献！请查看项目的[贡献指南](../../README.md#贡献指南)。

## 相关文档

- [架构设计文档](../../docs/architecture/kill.md)
- [实现计划文档](../../docs/architecture/kill-implementation-plan.md)
- [项目主文档](../../README.md)
- [libproc API 文档](../libproc/README.md)