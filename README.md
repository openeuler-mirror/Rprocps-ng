# Rprocps-ng

Rprocps-ng 是对原生 procps-ng 工具集的 Rust 语言重构项目，目标是在保持与上游完全一致的命令行接口、输出格式与行为的前提下，引入 Rust 的内存安全与现代工程实践。

## 项目目标
- 兼容性优先：命令行参数、输出内容、退出码与错误信息与原生 procps-ng 完全一致。
- 代码忠实重构：遵循原生 C 代码的数据结构、算法逻辑与系统调用，不改变既有行为。
- 命名规范：各子工具以原生命令命名：`free`、`uptime`、`ps`、`top`。
- 渐进式重构：先完成核心工具，再扩展到完整工具集。
- **AI-Ready 输出**：提供原生的结构化数据输出(JSON/YAML),为 AI 和自动化系统提供高精度、低熵的数据格式。

## ✨ AI-Ready 数据标准化

Rprocps-ng 不仅是传统系统监控工具的替代品,更是面向未来 AI 运维的数据采集节点。通过 AI-Ready 功能,工具可以输出机器可读的结构化数据,使 AI 模型能够直接理解并分析系统状态。

### 核心特性

- **🎯 降熵设计**: 剔除文本对齐、装饰符和本地化差异,降低数据不确定性
- **📊 原始精度**: 保留未经单位转换的原始字节数和 ticks 值,支持精确计算
- **🏷️ 元数据自描述**: 强制嵌入 Schema 版本、时间戳和系统标识,确保数据可追溯
- **🔄 零破坏兼容**: 默认文本模式完全兼容 procps-ng,结构化输出通过显式参数开启
- **⚡ 高性能**: CPU 开销 < 10%, 内存开销 < 5MB

### 快速上手

```bash
# 获取 JSON 格式的进程列表
ps -aux --json

# 美化输出便于阅读
ps -aux --json --pretty

# 导出为 YAML 格式
top -b -n 1 --yaml

# 查询 Schema 定义
ps --schema-version
```

### 典型应用场景

#### 1. 系统监控
```bash
# 定期采集进程数据
ps -aux --json > /var/log/processes/$(date +%Y%m%d-%H%M).json

# 使用 jq 分析内存使用
ps -aux --json | jq '.data | sort_by(.rss_bytes) | reverse | .[0:10]'
```

#### 2. 日志采集
```bash
# 发送到 Elasticsearch
ps -aux --json | curl -X POST "localhost:9200/processes/_doc" \
  -H 'Content-Type: application/json' -d @-

# 发送到 Kafka
ps -aux --json | kafka-console-producer --broker-list localhost:9092 \
  --topic processes
```

#### 3. AI 分析
```bash
# 使用 Python 分析进程行为
python3 examples/analyze_processes.py

# AI 驱动的实时监控
python3 examples/ai_process_monitor.py
```

### 数据格式

所有结构化输出遵循统一的顶层结构:

```json
{
  "schema": {
    "name": "process_list",
    "version": "1.0.0"
  },
  "timestamp": "2024-01-15T10:30:45.123Z",
  "metadata": {
    "hostname": "server01",
    "kernel_version": "5.15.0-91-generic",
    "architecture": "x86_64",
    "collection_metadata": {
      "command_args": ["ps", "-aux", "--json"],
      "collection_duration_ms": 15
    }
  },
  "data": [
    {
      "pid": 1,
      "ppid": 0,
      "comm": "systemd",
      "state": "sleeping",
      "vsize_bytes": 169345024,
      "rss_bytes": 13828096,
      "cpu_ticks": 1234,
      "username": "root"
    }
  ]
}
```

### 字段命名规范

- 使用 `snake_case` 命名风格
- 字节量字段使用 `*_bytes` 后缀
- CPU 时间字段使用 `*_ticks` 后缀
- 进程状态使用完整英文单词 (running, sleeping, zombie 等)

### 更多信息

- **Schema 文档**: [.doc/md/process_list.md](.doc/md/process_list.md)
- **示例脚本**: [examples/](examples/)
- **设计文档**: [.kiro/specs/ai-ready-output/](.kiro/specs/ai-ready-output/)

## 核心工具使用指南

### ps - 报告进程状态

`ps` 是用于报告当前进程状态的命令行工具。

#### 基本用法

```bash
# 显示所有进程
ps -aux

# 显示完整格式
ps -ef

# 显示进程树
ps --forest

# 自定义输出格式
ps -o pid,comm,%cpu,%mem
```

#### AI-Ready 结构化输出

```bash
# JSON 格式输出
ps -aux --json

# 美化 JSON 输出
ps -aux --json --pretty

# YAML 格式输出
ps -ef --yaml

# 查询 Schema 定义
ps --schema-version

# 使用 jq 过滤高内存进程
ps -aux --json | jq '.data[] | select(.rss_bytes > 100000000) | {pid, comm, rss_mb: (.rss_bytes / 1048576)}'
```

#### 错误处理

- 退出码 1: 参数冲突 (如同时指定 `--json` 和 `--yaml`)
- 退出码 2: 序列化失败

#### 更多帮助

```bash
# 查看完整帮助
ps --help all

# 查看特定主题帮助
ps --help simple
ps --help list
ps --help output
```

### top - 实时显示进程

`top` 是用于实时显示 Linux 进程的交互式命令行工具。

#### 基本用法

```bash
# 启动交互式 top
top

# 批处理模式运行一次
top -b -n 1

# 监控特定进程
top -p 1234,5678

# 按内存排序
top -M
```

#### AI-Ready 结构化输出

```bash
# JSON 格式输出进程快照
top -b -n 1 --json > snapshot.json

# 持续监控并输出 JSON (每 2 秒采集一次,共 5 次)
top -b -d 2 -n 5 --json > monitoring.jsonl

# 美化 JSON 输出
top -b -n 1 --json --pretty | less

# YAML 格式输出
top -b -n 1 --yaml > snapshot.yaml

# 使用 jq 分析 CPU 使用率
top -b -n 1 --json | jq '.data | sort_by(.cpu_ticks) | reverse | .[0:10] | .[] | {pid, comm, cpu_ticks}'

# 查询 Schema 定义
top --schema-version
```

#### 交互式命令

在交互模式下,`top` 支持以下命令:

- `h` 或 `?`: 显示帮助
- `q`: 退出
- `k`: 终止进程
- `r`: 重新设置进程优先级
- `M`: 按内存使用排序
- `P`: 按 CPU 使用排序
- `1`: 切换单/多 CPU 显示

#### 批处理模式与结构化输出

结构化输出通常与批处理模式 (`-b`) 一起使用:

```bash
# 推荐: 批处理模式 + JSON 输出
top -b -n 1 --json

# 注意: 交互模式不支持结构化输出
# top --json  # 这将自动切换到批处理模式
```

#### 更多帮助

```bash
# 查看帮助
top -h

# 查看所有可用字段
top -O
```

### 结构化输出通用说明

#### 支持的参数

所有支持 AI-Ready 输出的工具 (ps, top) 都支持以下参数:

- `--json`: 以 JSON 格式输出
- `--yaml`: 以 YAML 格式输出
- `--pretty`: 美化 JSON 输出 (仅与 `--json` 一起使用)
- `--schema-version`: 显示 Schema 定义

#### 数据格式

所有结构化输出遵循统一的顶层结构:

- **schema**: Schema 元数据 (name, version)
- **timestamp**: 数据采集时间 (RFC3339 UTC)
- **metadata**: 系统元数据 (hostname, kernel_version, architecture, collection_metadata)
- **data**: 进程信息数组

详细的字段说明请参考 [Schema 文档](.doc/md/process_list.md)。

#### 字段命名规范

- 使用 `snake_case` 命名风格
- 字节量字段使用 `*_bytes` 后缀
- CPU 时间字段使用 `*_ticks` 后缀
- 时间戳字段使用 `*_time` 后缀
- 进程状态使用完整英文单词 (running, sleeping, zombie 等)

#### 性能影响

结构化输出模式的性能开销:
- CPU 开销: < 10%
- 内存开销: < 5MB
- 默认文本模式: 零性能影响

#### 与传统输出的区别

| 特性 | 传统文本输出 | AI-Ready 结构化输出 |
|------|-------------|-------------------|
| 格式 | 人类可读的表格 | JSON/YAML 机器可读格式 |
| 精度 | 单位转换后的值 | 原始字节数和 ticks 值 |
| 元数据 | 无 | 包含时间戳、主机名、内核版本 |
| 解析 | 需要文本解析 | 标准 JSON/YAML 解析器 |
| 兼容性 | 默认模式 | 显式开启 |

## 工具优先级
- 核心工具：`free`、`uptime`、`ps`、`top`
- 系统监控：`vmstat`、`slabtop`、`w`
- 进程管理：`kill`、`pgrep`、`pidof`

## 兼容性与行为约束
- 参数解析：支持并严格对齐上游所有选项、短/长参数、互斥与默认值。
- 输出格式：列名、列宽、单位、舍入/对齐、颜色与本地化行为严格一致。
- 退出码：错误分类与退出码与上游一致；错误信息文本对齐原生实现。
- 信号处理：遵循上游对于 `SIGINT`、`SIGTERM`、`SIGWINCH` 等的处理逻辑与交互行为（尤其是 `top-rs`）。
- IPC/环境：遵循上游对环境变量、终端能力与 `/proc`、`sysfs` 的访问策略。
- 平台范围：以 Linux 为主，依赖 `/proc` 文件系统；非 Linux 平台不承诺兼容。

## 代码组织（计划）
本项目将以 Rust workspace 组织，每个工具为独立二进制 crate，共享基础库以统一访问 `/proc`、格式化与兼容逻辑。

```
Rprocps-ng/
  Cargo.toml                  # workspace 声明（后续添加）
  crates/
    libproc/                 # 公共库：procfs 读取、解析与兼容层
      src/
    free/
      src/main.rs            # 对应原生 free.c 的实现
    uptime/
      src/main.rs            # 对应原生 uptime.c 的实现
    ps/
      src/main.rs            # 对应原生 ps/* 的实现（按模块拆分）
    top/
      src/main.rs            # 对应原生 top/* 的实现（交互/渲染/采样）
    vmstat/
      src/main.rs
    slabtop/
      src/main.rs
    w/
      src/main.rs
    kill/
      src/main.rs
    pgrep/
      src/main.rs
    pidof/
      src/main.rs
```

## 与原生 C 代码的对应关系
- 源码映射：
  - `free` ↔ `free.c`
  - `uptime` ↔ `uptime.c`
  - `ps` ↔ `ps/` 下的 C 模块（选项解析、列定义、排序/过滤等）
  - `top` ↔ `top/` 下的 C 模块（采样、统计、排序、交互/渲染）
  - `vmstat` ↔ `vmstat.c`，`slabtop` ↔ `slabtop.c`，`w` ↔ `w.c`
  - `kill` ↔ `kill.c`，`pgrep` ↔ `pgrep.c`，`pidof` ↔ `pidof.c`
- 数据结构映射：尽量保持与原生 `struct`/`enum` 同构；在 Rust 中以 `struct`/`enum` 表达，必要时以 `#[repr(C)]` 保持布局。
- 系统调用与 `/proc` 读取：优先直接文件 I/O 与标准库封装，必要时使用 `libc` 绑定，严格遵循原生访问路径与字段解析规则。

## 构建与运行
- 系统要求：Linux（启用 `/proc`），Rust stable（建议安装 `rustup`）。
- 获取代码：
  - `git clone <repo-url>`
- 构建（在 workspace 就绪后）：
  - `cargo build --workspace --release`
- 运行示例（与原生保持一致的参数）：
  - `target/release/free -h`
  - `target/release/uptime`
  - `target/release/ps aux`
  - `target/release/top`（交互式）

## 兼容性验证

### 自动化测试框架

本项目实现了全面的测试验证框架，用于确保 Rust 实现与原生 procps-ng 的输出**完全一致**。

**快速开始**：
```bash
# 编译工具
cargo build

# 运行所有兼容性测试
cargo test test_all_commands_compatibility --test compatibility_tests -- --ignored --nocapture

# 查看 HTML 报告
firefox test-results/*.html
```

**主要特性**：
- ✅ 多种验证策略（字节级、行级、正则表达式）
- ✅ 智能处理动态数据（时间戳、PID）
- ✅ 详细的差异分析和可视化报告
- ✅ 预定义的测试套件（free、uptime、ps、pidof、pwdx）

详细文档请参考：
- [测试框架详细文档](crates/compat-test/README.md) - 框架API说明

### 传统验证方法

- 快速对比：
  - `diff -u <(free) <(target/release/free)`
  - `diff -u <(uptime) <(target/release/uptime)`
  - `ps aux | diff -u - <(target/release/ps aux)`
- Golden 测试：对标准输入参数组合生成上游输出快照，作为回归基准。
- 区域设置验证：在不同 `LC_ALL`/`LANG` 下验证格式与单位一致性。
- 退出码验证：构造错误场景（无权限/无进程/非法参数）比对退出码与错误文案。

## 开发指南

**快速概览**：
- 模块划分：`cli`（参数解析）、`procfs`（数据采集）、`format`（格式化）、`sysinfo`（统计/单位换算）、`signals`、`compat`（兼容层）。
- 错误处理：统一使用 `Result`，细分为 I/O、解析、格式化、终端等错误域；所有错误文案对齐上游。
- 性能优化：避免重复系统调用，合理缓存，控制分配，使用切片与零拷贝；保持输出兼容为前提。
- 日志与调试：调试日志默认关闭；任何日志不得污染标准输出（以免影响兼容性）。
- 代码风格：遵循 `rustfmt` 与静态检查（如使用 `clippy`）；风格检查不改变输出行为。

## 测试与基准（计划）
- 单元测试：格式化函数、选项解析、字段计算。
- 端到端测试：对主工具的典型参数组合建立 Golden 快照。
- 基准测试：采样周期、排序与渲染性能，避免 UI 卡顿（`top-rs`）。

## 平台与限制
- 仅支持 Linux；强依赖 `/proc` 与若干 `sysfs` 条目。
- 在容器/最小系统上，根据可用的 `/proc` 字段自动降级但保持输出结构一致。

## 迭代路线图
1. 完成 `free` 的核心功能与兼容测试
2. 完成 `uptime` 并建立基础公共库 `libproc`
3. 推进 `ps`（列定义、排序、过滤、输出布局）
4. 实现 `top` 的采样、渲染与交互循环
5. 扩展到 `vmstat`、`slabtop`、`w`
6. 完成 `kill`、`pgrep`、`pidof` 并进行整体验证

## 贡献指南
- 提交流程：Fork → 创建分支 → 开发与测试 → 发起 Pull Request。
- 代码要求：保证与上游兼容；附带必要测试与验证说明；不得引入影响输出的非必要变更。
- 讨论与评审：以兼容性与忠实重构为最高优先级。

## 许可证
许可证将与上游保持兼容（具体细则将在初始化代码与依赖明确后补充说明）。

## 致谢
感谢原生 [procps-ng](https://gitlab.com/procps-ng/procps) 项目与其维护者及贡献者。
