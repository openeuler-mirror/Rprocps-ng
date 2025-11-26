# Rprocps-ng 架构文档

本文档描述了 Rprocps-ng 项目的整体架构设计。

## 项目概述

Rprocps-ng 是一个用 Rust 重写的 procps-ng 工具集，提供了一系列用于监控和管理 Linux 系统进程的命令行工具。

## 核心组件

### 1. libproc - 核心库

libproc 是项目的核心库，提供了访问 `/proc` 文件系统的统一接口。

**主要功能：**
- 进程信息采集
- 系统信息查询
- 内存信息统计
- 进程树构建
- 性能监控

### 2. 命令行工具

#### free - 内存信息显示

显示系统内存使用情况，包括物理内存、交换空间等。

**架构特点：**
- 模块化设计：CLI解析、数据采集、格式化输出分离
- 支持多种单位显示（bytes, KB, MB, GB）
- 支持多种输出格式（默认、宽格式、总计等）

**详细文档：** [架构设计](architecture/free.md)

#### ps - 进程状态显示

显示系统中运行的进程信息。

**架构特点：**
- 分层架构：CLI层、配置层、采集层、领域层、渲染层
- 支持多种选择器（用户、进程组、TTY等）
- 灵活的格式化和排序功能

**详细文档：** [架构设计](architecture/ps.md)

#### pidof - 进程ID查找

根据进程名查找对应的进程ID。

**架构特点：**
- 高效的进程匹配算法
- 支持多种过滤选项
- 脚本模式和单次模式

**详细文档：** [架构设计](architecture/pidof.md)

#### pwdx - 进程工作目录查询

显示指定进程的当前工作目录。

**架构特点：**
- 简洁的单一职责设计
- 批量查询支持
- 友好的错误处理

**详细文档：** [架构设计](architecture/pwdx.md)

#### uptime - 系统运行时间

显示系统运行时间、用户数和负载平均值。

**架构特点：**
- 多数据源整合（/proc/uptime, /proc/loadavg, utmp）
- 灵活的时间格式化
- 精确的时间计算

**详细文档：** [架构设计](architecture/uptime.md)

## 设计原则

### 1. 模块化设计

每个工具都采用模块化设计，将功能分解为独立的模块：
- **CLI模块**：命令行参数解析和验证
- **采集模块**：数据采集和处理
- **格式化模块**：输出格式化
- **运行器模块**：协调各模块工作

### 2. 错误处理

统一的错误处理机制：
- 使用 `Result<T, E>` 类型
- 自定义错误类型
- 友好的错误消息

### 3. 性能优化

- 缓存机制减少重复读取
- 延迟加载按需获取数据
- 高效的数据结构

### 4. 兼容性

- 与原版 procps-ng 工具保持兼容
- 支持相同的命令行选项
- 输出格式一致

## 项目结构

```
Rprocps-ng/
├── crates/
│   ├── libproc/      # 核心库
│   ├── free/         # free 命令
│   ├── ps/           # ps 命令
│   ├── pidof/        # pidof 命令
│   ├── pwdx/         # pwdx 命令
│   └── uptime/       # uptime 命令
├── tests/            # 集成测试
│   ├── framework/    # 测试框架
│   └── commands/     # 命令测试
├── scripts/          # 测试脚本
└── docs/             # 文档
    ├── README.md
    ├── ARCHITECTURE.md
    └── architecture/ # 各工具架构文档
```

## 开发指南

### 构建项目

```bash
cargo build --release
```

### 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定工具的测试
cargo test -p free
cargo test -p ps
```

### 性能基准测试

```bash
cargo bench -p libproc
```

## 相关文档

- [各工具架构设计](architecture/)
- [测试框架文档](../tests/framework/README.md)

## 贡献指南

欢迎贡献！请查看各工具的架构文档了解设计细节。

## 许可证

本项目采用与原版 procps-ng 相同的许可证。