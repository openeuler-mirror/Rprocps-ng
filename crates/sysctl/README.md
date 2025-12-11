# sysctl

修改和查询内核参数的命令行工具。

## 概述

`sysctl` 是 Rprocps-ng 项目的一部分，用 Rust 重写的 procps-ng sysctl 命令。它用于在运行时配置内核参数，这些参数可以通过 `/proc/sys/` 目录访问。

## 特性

- 显示所有内核参数
- 读取指定参数的值
- 设置参数值
- 从配置文件加载参数
- 二进制值处理
- 忽略未知变量错误
- 静默模式
- 系统配置文件支持
- 模拟运行模式

## 使用方法

### 基本用法

```bash
# 显示所有内核参数
sysctl -a

# 显示指定参数的值
sysctl kernel.hostname
sysctl net.ipv4.ip_forward

# 设置参数值
sysctl -w kernel.hostname=myhost
sysctl -w net.ipv4.ip_forward=1

# 只显示参数名（不显示值）
sysctl -N kernel.hostname

# 只显示值（不显示参数名）
sysctl -n kernel.hostname
```

### 配置文件

```bash
# 从默认配置文件加载参数
sysctl -p

# 从指定文件加载参数
sysctl -p /etc/sysctl.conf

# 从所有系统目录加载配置
sysctl --system
```

### 高级选项

```bash
# 二进制格式输出（不换行）
sysctl -b kernel.random.uuid

# 忽略未知变量错误
sysctl -e unknown.parameter

# 静默模式（不回显设置的变量）
sysctl -q -w kernel.hostname=myhost

# 试运行（不实际写入）
sysctl --dry-run -w kernel.hostname=test
```

## 命令行选项

| 短选项 | 长选项 | 描述 |
|--------|--------|------|
| `-a` | `--all` | 显示所有变量 |
| `-A` | | `-a` 的别名 |
| `-b` | `--binary` | 打印值时不换行 |
| `-e` | `--ignore` | 忽略未知变量错误 |
| `-N` | `--names` | 只打印变量名，不打印值 |
| `-n` | `--values` | 只打印给定变量的值 |
| `-p` | `--load[=<file>]` | 从文件读取值 |
| | `--system` | 从所有系统目录读取值 |
| `-q` | `--quiet` | 不回显设置的变量 |
| `-w` | `--write` | 启用写入值到变量 |
| | `--dry-run` | 打印键和值但不写入 |
| `-h` | `--help` | 显示帮助信息并退出 |
| `-V` | `--version` | 显示版本信息并退出 |

## 模块结构

```
crates/sysctl/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs          # 程序入口
│   ├── lib.rs           # 库入口
│   ├── types.rs         # 类型定义
│   ├── cli.rs           # 命令行解析
│   ├── config.rs        # 配置管理
│   ├── error.rs         # 错误处理
│   ├── formatter.rs     # 输出格式化
│   ├── collector.rs     # 数据收集
│   └── runner.rs        # 主运行器
└── tests/
    ├── common/          # 测试工具
    ├── compat_*.rs      # 兼容性测试
    └── property_test.rs # 属性测试
```

## 构建和测试

```bash
# 构建
cargo build -p sysctl

# 运行
cargo run -p sysctl -- --help

# 测试
cargo test -p sysctl

# 查看所有参数
cargo run -p sysctl -- -a

# 读取参数
cargo run -p sysctl -- kernel.hostname

# 写入参数（需要 root 权限）
sudo cargo run -p sysctl -- -w kernel.hostname=test
```

## 兼容性

本实现与 procps-ng 的 sysctl 命令完全兼容：

- 相同的命令行选项
- 相同的输出格式
- 相同的退出码
- 相同的行为特性
- 相同的配置文件格式

## 退出码

- `0`: 成功
- `1`: 一般错误
- `255`: 权限不足

## 许可证

GPL-2.0-or-later（与 procps-ng 保持一致）

## 相关文档

- [项目主文档](../../README.md)
- [libproc 文档](../libproc/README.md)
