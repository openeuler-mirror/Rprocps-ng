# PS - 进程查看命令

基于 Rust 的 ps 命令实现，采用现代化的分层架构设计。

## 项目状态

🚧 **开发中** - 阶段 0 已完成，基础框架已就绪

查看 [实施状态文档](IMPLEMENTATION_STATUS.md) 了解详细进度。

## 架构特点

### 🏗️ 分层架构

```
┌─────────────────────────────────────────┐
│         CLI Layer (命令行层)              │
│  参数解析、验证、帮助信息                  │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│      Application Layer (应用层)          │
│  配置构建、流程编排、错误处理              │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│       Domain Layer (领域层)              │
│  进程模型、选择策略、排序策略、格式化策略   │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│    Infrastructure Layer (基础设施层)      │
│  进程数据采集、系统信息查询、输出渲染      │
└─────────────────────────────────────────┘
```

### ✨ 核心优势

1. **高度模块化** - 每个模块职责单一，边界清晰
2. **强类型安全** - 充分利用 Rust 类型系统，减少运行时错误
3. **易于测试** - 低耦合高内聚，每个模块可独立测试
4. **高可扩展性** - 基于 trait 的设计，易于添加新功能
5. **清晰的数据流** - 从 CLI 到输出的完整处理管道
6. **性能优化空间大** - 清晰的架构便于识别和优化瓶颈

### 🎯 设计模式

- **Builder 模式** - 构建复杂的配置对象
- **Strategy 模式** - 实现不同的选择、排序和格式化策略
- **Pipeline 模式** - 编排处理流程

## 目录结构

```
crates/ps/
├── ARCHITECTURE.md              # 架构设计文档
├── IMPLEMENTATION_PLAN.md       # 实施计划文档
├── IMPLEMENTATION_STATUS.md     # 实施状态文档
├── NEW_STRUCTURE.md             # 代码结构示例
├── README.md                    # 本文档
├── Cargo.toml
└── src/
    ├── lib.rs                   # 库入口
    ├── main.rs                  # 主程序入口
    │
    ├── cli/                     # CLI 层
    │   ├── mod.rs
    │   ├── args.rs              # 参数定义
    │   ├── parser.rs            # 参数解析
    │   ├── validator.rs         # 参数验证
    │   └── help.rs              # 帮助信息
    │
    ├── config/                  # 配置层
    │   ├── mod.rs
    │   └── builder.rs           # 配置构建器
    │
    ├── domain/                  # 领域层
    │   ├── mod.rs
    │   ├── process.rs           # 进程模型
    │   ├── selector.rs          # 选择器
    │   ├── sorter.rs            # 排序器
    │   └── formatter.rs         # 格式化器
    │
    ├── collector/               # 数据采集层
    │   ├── mod.rs
    │   ├── process.rs           # 进程收集器
    │   └── mapper.rs            # 数据映射器
    │
    ├── renderer/                # 渲染层
    │   ├── mod.rs
    │   └── table.rs             # 表格渲染器
    │
    └── app/                     # 应用层
        ├── mod.rs
        ├── error.rs             # 错误处理
        └── runner.rs            # 应用运行器
```

## 核心抽象

### ProcessSelector - 进程选择器

```rust
pub trait ProcessSelector: Send + Sync {
    fn should_select(&self, process: &Process) -> bool;
    fn name(&self) -> &str;
}
```

实现：
- `AllSelector` - 选择所有进程
- `TtySelector` - 按 TTY 选择
- `UserSelector` - 按用户选择
- `PidSelector` - 按 PID 选择

### ProcessSorter - 进程排序器

```rust
pub trait ProcessSorter: Send + Sync {
    fn compare(&self, a: &Process, b: &Process) -> Ordering;
}
```

实现：
- `PidSorter` - 按 PID 排序
- `CpuSorter` - 按 CPU 使用率排序
- `MemorySorter` - 按内存使用排序

### ProcessFormatter - 进程格式化器

```rust
pub trait ProcessFormatter: Send + Sync {
    fn format(&self, process: &Process) -> FormattedRow;
    fn headers(&self) -> Vec<String>;
}
```

实现：
- `DefaultFormatter` - 默认格式
- `BsdFormatter` - BSD 格式

## 构建和运行

```bash
# 构建
cargo build

# 运行
cargo run

# 测试
cargo test

# 查看帮助
cargo run -- --help
```

## 开发指南

### 添加新的选择器

1. 在 `src/domain/selector.rs` 中实现 `ProcessSelector` trait
2. 在配置构建器中注册新的选择器
3. 添加对应的 CLI 参数

### 添加新的格式化器

1. 在 `src/domain/formatter.rs` 中实现 `ProcessFormatter` trait
2. 定义列配置
3. 在配置构建器中注册新的格式化器

### 添加新的排序方式

1. 在 `src/domain/sorter.rs` 中实现 `ProcessSorter` trait
2. 在配置构建器中注册新的排序器
3. 添加对应的排序键

## 文档

- [架构设计文档](ARCHITECTURE.md) - 详细的架构设计说明
- [实施计划文档](IMPLEMENTATION_PLAN.md) - 分阶段的实施计划
- [实施状态文档](IMPLEMENTATION_STATUS.md) - 当前实施进度
- [代码结构示例](NEW_STRUCTURE.md) - 代码结构和示例

## 与原实现的对比

| 方面 | 原实现 | 新架构 |
|------|--------|--------|
| 模块化程度 | 低（职责混杂） | 高（职责清晰） |
| 可读性 | 差（逻辑复杂） | 优（结构清晰） |
| 可测试性 | 差（难以隔离） | 优（易于测试） |
| 可扩展性 | 差（修改困难） | 优（易于扩展） |
| 类型安全 | 弱（大量布尔标志） | 强（使用强类型） |

## 许可证

与上游 procps-ng 保持一致

## 致谢

感谢原生 [procps-ng](https://gitlab.com/procps-ng/procps) 项目