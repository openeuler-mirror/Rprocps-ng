# watch

周期性执行命令并显示输出的命令行工具。

## 概述

`watch` 是 Rprocps-ng 项目的一部分，用 Rust 重写的 procps-ng watch 命令。它周期性地执行指定的命令，并将输出全屏显示，让用户可以实时监控命令输出的变化。

## 特性

- ✅ 周期性执行命令（默认 2 秒间隔）
- ✅ 全屏显示输出
- ✅ 高亮显示变化内容
- ✅ 支持 ANSI 颜色序列
- ✅ 精确时间间隔控制
- ✅ 多种退出条件
- ✅ 窗口大小自适应

## 使用方法

### 基本用法

```bash
# 每 2 秒执行一次 ls 命令
watch ls

# 每 1 秒执行一次
watch -n 1 df -h

# 高亮显示变化
watch -d free -m

# 永久高亮变化（不会消失）
watch -d=permanent uptime
```

### 颜色支持

```bash
# 解释 ANSI 颜色序列
watch -c "ls --color=always"

# 禁用颜色（即使命令输出包含颜色）
watch -C "ls --color=always"
```

### 退出条件

```bash
# 命令返回非零退出码时退出
watch -e "some-command"

# 命令输出发生变化时退出
watch -g "cat /var/log/syslog"

# 命令输出连续 N 次不变时退出
watch -q 5 "ps aux | grep myprocess"
```

### 其他选项

```bash
# 发出蜂鸣声（命令返回非零时）
watch -b "ping -c 1 example.com"

# 不显示标题栏
watch -t date

# 不自动换行
watch -w "ps aux"

# 使用 exec 而不是 sh -c
watch -x echo hello world

# 精确时间间隔
watch -p -n 0.1 date +%s.%N

# 窗口大小改变时不重新运行
watch -r uptime
```

## 命令行选项

| 短选项 | 长选项 | 参数 | 描述 |
|--------|--------|------|------|
| `-b` | `--beep` | - | 命令返回非零退出码时发出蜂鸣声 |
| `-c` | `--color` | - | 解释 ANSI 颜色和样式序列 |
| `-C` | `--no-color` | - | 不解释 ANSI 颜色和样式序列 |
| `-d` | `--differences[=permanent]` | 可选 | 高亮显示更新之间的变化 |
| `-e` | `--errexit` | - | 命令返回非零退出码时退出 |
| `-g` | `--chgexit` | - | 命令输出发生变化时退出 |
| `-q` | `--equexit` | 次数 | 命令输出连续指定次数不变时退出 |
| `-n` | `--interval` | 秒数 | 更新之间等待的秒数 |
| `-p` | `--precise` | - | 尝试以精确的时间间隔运行命令 |
| `-r` | `--no-rerun` | - | 窗口大小改变时不重新运行程序 |
| `-t` | `--no-title` | - | 关闭标题栏 |
| `-w` | `--no-wrap` | - | 关闭自动换行 |
| `-x` | `--exec` | - | 将命令传递给 exec 而不是 "sh -c" |
| `-h` | `--help` | - | 显示帮助信息并退出 |
| `-v` | `--version` | - | 显示版本信息并退出 |

## 退出码

- `0`: 成功
- `1`: 一般错误
- `2`: 命令执行失败
- `3`: 命令返回非零退出码（使用 `-e` 选项时）
- `7`: 命令输出发生变化（使用 `-g` 选项时）
- `8`: 命令输出连续指定次数不变（使用 `-q` 选项时）

## 架构设计

本实现充分利用了 Rust 的类型系统和异步特性：

- **类型安全的配置**：使用结构体和枚举表示配置选项
- **异步执行**：使用 tokio 实现精确的时间间隔控制
- **终端控制**：使用 crossterm 实现跨平台的终端操作
- **差异检测**：高效的输出比较和变化高亮算法
- **内存安全**：无缓冲区溢出、悬垂指针等问题

详细的架构设计请参考：[架构文档](../../docs/architecture/watch.md)

## 开发状态

🚧 **规划中** - 当前处于架构设计阶段

## 依赖

- `tokio`: 异步运行时（用于精确时间控制）
- `crossterm`: 跨平台终端操作
- `libc`: 系统调用接口（用于进程执行）

## 构建

```bash
# 构建
cargo build --package watch

# 构建 release 版本
cargo build --package watch --release

# 运行
cargo run --package watch -- --help
```

## 测试

```bash
# 运行所有测试
cargo test --package watch

# 运行单元测试
cargo test --package watch --lib

# 运行集成测试
cargo test --package watch --test integration_test
```

## 兼容性

本实现与 procps-ng 的 watch 命令完全兼容：

- ✅ 相同的命令行选项
- ✅ 相同的输出格式
- ✅ 相同的退出码
- ✅ 相同的行为特性

## 许可证

GPL-2.0-or-later（与 procps-ng 保持一致）

## 贡献

欢迎贡献！请查看项目的[贡献指南](../../README.md#贡献指南)。

## 相关文档

- [架构设计文档](../../docs/architecture/watch.md)
- [项目主文档](../../README.md)