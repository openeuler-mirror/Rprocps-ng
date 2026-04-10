中文 | [English](README.en.md)

# Rprocps-ng

Rprocps-ng 是原生 `procps-ng` 工具集的 Rust 语言现代化实现。本项目在保持与上游完全一致的命令行接口、输出格式与核心行为的前提下，引入了 Rust 的内存安全特性，并提供了面向未来的 AI-Ready 结构化数据输出能力。

## ✨ 核心特性

- **100% 原生兼容**：命令行参数、输出格式、退出码与错误信息与原生 `procps-ng` 完全一致，可作为系统的无缝替代品。
- **内存安全与高性能**：得益于 Rust 的安全特性，从根本上消除了 C 语言版本中常见的内存越界、指针解引用等安全隐患。
- **极致轻量级**：采用无臃肿依赖的极简架构，所有 18 个工具在 Release 模式下的二进制文件总计仅约 8.0 MB。
- **AI-Ready 数据输出**：核心工具提供原生的结构化数据输出 (JSON/YAML) 能力，为 AI 大模型和自动化运维系统提供高精度、低熵的标准数据源。

## 📦 包含的工具

本项目提供以下 18 个系统管理与监控工具：

- **系统监控**：`free`, `uptime`, `vmstat`, `slabtop`, `w`, `tload`
- **进程查看**：`ps`, `top`, `pmap`, `pwdx`
- **进程管理**：`kill`, `skill`, `snice`, `pgrep`, `pkill`, `pidof`
- **系统配置**：`sysctl`, `watch`

## 🤖 AI-Ready 数据标准化

传统系统监控工具专为人类阅读设计（包含对齐、单位转换等），难以被程序直接解析。Rprocps-ng 提供了专为机器设计的结构化输出模式，极大地降低了数据不确定性。

**快速体验：**

```bash
# 获取 JSON 格式的系统进程列表
ps -aux --json

# 导出 YAML 格式的系统资源状态
top -b -n 1 --yaml

# 查询 Schema 数据定义
ps --schema-version
```

## 🛠️ 安装与使用

### 环境要求

- Linux 操作系统 (依赖 `/proc` 文件系统)
- Rust Stable (`rustc` 1.70+ 编译环境)

### 编译安装

```bash
git clone https://gitee.com/openeuler/Rprocps-ng.git
cd Rprocps-ng

# 使用项目内置脚本快速编译 (Release 模式)
./build.sh
```

编译完成的二进制文件将生成在 `target/release/` 目录下。

### 运行示例

使用方式与系统自带的工具完全一致：

```bash
# 查看系统内存
target/release/free -h

# 抓取进程快照
target/release/ps aux

# 启动交互式 top
target/release/top
```

## 📜 许可证

本项目采用 `GPL-2.0-or-later` 许可证，与原生 `procps-ng` 保持一致。

## 🙏 致谢

感谢原生 [procps-ng](https://gitlab.com/procps-ng/procps) 项目与其维护者及所有贡献者。本项目的灵感与接口设计完全来源于他们的卓越工作。
