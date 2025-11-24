# pidof - 进程ID查找工具

## 概述

pidof 是一个用于查找正在运行的程序的进程ID（PID）的命令行工具。本实现完全对齐 procps-ng 4.0.5 的 pidof 行为。

## 项目状态

🏗️ **架构设计阶段完成** - 准备开始实现

## 功能特性

### 支持的选项

| 选项 | 长选项 | 描述 |
|------|--------|------|
| `-s` | `--single-shot` | 只返回一个PID（第一个找到的） |
| `-c` | `--check-root` | 只返回与pidof相同根目录的进程 |
| `-q` | `--quiet` | 安静模式，不输出，只返回退出码 |
| `-w` | `--with-workers` | 显示工作线程的PID |
| `-x` | `--scripts` | 同时返回运行指定脚本的shell的PID |
| `-o` | `--omit-pid` | 忽略指定的PID（可多次使用） |
| `-S` | `--separator` | 使用指定的分隔符（默认空格） |
| `-h` | `--help` | 显示帮助信息 |
| `-V` | `--version` | 显示版本信息 |

### 使用示例

```bash
# 查找bash进程的PID
pidof bash

# 只返回一个PID
pidof -s nginx

# 查找脚本
pidof -x myscript.sh

# 忽略特定PID
pidof -o 1234 httpd

# 忽略父进程
pidof -o %PPID bash

# 使用自定义分隔符
pidof -S "," nginx

# 安静模式（只检查是否存在）
pidof -q sshd && echo "SSH daemon is running"
```

## 架构设计

### 模块结构

```
crates/pidof/
├── src/
│   ├── main.rs      # 程序入口
│   ├── types.rs     # 类型定义（Config, ProcessInfo）
│   ├── cli.rs       # 命令行参数解析
│   ├── finder.rs    # 进程查找核心逻辑
│   ├── matcher.rs   # 进程名匹配逻辑
│   ├── filter.rs    # 进程过滤（-o, -c等）
│   └── output.rs    # 输出格式化
└── tests/
    └── integration_test.rs
```

### 核心流程

```
main.rs
  ↓
cli::parse() → Config
  ↓
finder::run(config)
  ↓
  ├─> 遍历 /proc 目录
  ├─> 读取进程信息 (ProcessInfo)
  ├─> matcher::matches() 匹配进程名
  ├─> 收集匹配的PID
  ├─> filter::apply_filters() 应用过滤器
  └─> output::print_pids() 输出结果
```

### 匹配策略

1. **comm 匹配**：读取 `/proc/[pid]/comm`
   - 精确匹配
   - basename 匹配

2. **exe 匹配**：读取 `/proc/[pid]/exe`
   - 完整路径匹配
   - basename 匹配

3. **脚本匹配**（`-x` 选项）：读取 `/proc/[pid]/cmdline`
   - 检查第一个参数是否是解释器（bash, python等）
   - 检查第二个参数（脚本路径）是否匹配

### 过滤器

1. **忽略PID**（`-o` 选项）
   - 支持单个PID
   - 支持逗号分隔的多个PID
   - 支持 `%PPID` 特殊值

2. **根目录检查**（`-c` 选项）
   - 比较 `/proc/self/root` 和 `/proc/[pid]/root`

3. **Single-shot**（`-s` 选项）
   - 只保留第一个匹配的PID

## 退出码

| 退出码 | 含义 |
|--------|------|
| 0 | 找到至少一个匹配的进程 |
| 1 | 没有找到匹配的进程 |
| 2 | 语法错误或无效选项 |

## 实现计划

### Phase 1: 基础框架 ✅
- [x] 架构设计文档
- [x] 实现计划文档
- [ ] 创建项目结构
- [ ] 基本的main.rs和types.rs

### Phase 2: 核心功能
- [ ] 实现进程遍历和信息读取
- [ ] 实现基本的名称匹配
- [ ] 实现基本输出

### Phase 3: 完整功能
- [ ] 实现所有CLI选项
- [ ] 实现所有过滤器
- [ ] 实现脚本匹配

### Phase 4: 测试与验证
- [ ] 单元测试
- [ ] 集成测试
- [ ] 与原生pidof对比测试

### Phase 5: 优化与文档
- [ ] 性能优化
- [ ] 代码审查
- [ ] 完善文档

## 技术细节

### 依赖项

```toml
[dependencies]
libproc = { path = "../libproc" }
```

### 性能考虑

1. **迭代器优化**：使用迭代器避免不必要的内存分配
2. **提前退出**：single-shot模式下找到第一个匹配即返回
3. **错误处理**：优雅处理权限错误，不影响其他进程的查找

### 兼容性

- 完全对齐 procps-ng 4.0.5 的行为
- 错误消息格式一致
- 输出格式一致
- 退出码一致

## 测试策略

### 单元测试
- matcher.rs: 各种匹配场景
- filter.rs: 过滤逻辑
- cli.rs: 参数解析

### 集成测试
- 基本功能测试
- 所有选项测试
- 边界测试
- 与原生pidof对比测试

### 测试脚本
创建 `scripts/pidof.sh` 进行自动化对比测试

## 开发指南

### 构建项目

```bash
# 构建
cargo build --package pidof

# 运行
./target/debug/pidof bash

# 测试
cargo test --package pidof
```

### 代码风格

- 遵循 Rust 标准代码风格
- 使用 `rustfmt` 格式化代码
- 使用 `clippy` 进行代码检查
- 每个公共函数都要有文档注释

### 提交规范

- 每个功能一个commit
- commit消息清晰描述变更
- 包含相关的测试

## 参考资料

- [procps-ng 源码](https://gitlab.com/procps-ng/procps)
- [pidof man手册](https://man7.org/linux/man-pages/man1/pidof.1.html)
- [/proc 文件系统文档](https://man7.org/linux/man-pages/man5/proc.5.html)

## 相关文档

- [ARCHITECTURE.md](./ARCHITECTURE.md) - 详细的架构设计
- [IMPLEMENTATION_PLAN.md](./IMPLEMENTATION_PLAN.md) - 实现计划和步骤

## 许可证

GPL-2.0-or-later（与 procps-ng 保持一致）

## 贡献

欢迎贡献！请确保：
1. 代码通过所有测试
2. 添加适当的测试覆盖
3. 更新相关文档
4. 遵循项目的代码风格

## 联系方式

- 项目仓库：Rprocps-ng
- 问题反馈：通过 issue tracker