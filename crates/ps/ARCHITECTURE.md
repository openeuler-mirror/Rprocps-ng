# PS 架构设计文档

## 1. 概述

本文档描述了 `ps` 命令的全新架构设计。该架构摒弃了当前实现中的问题，采用清晰的分层设计、高度模块化、强类型系统和明确的职责分离。

### 1.1 设计目标

- **高度模块化**：每个模块职责单一，边界清晰
- **可读性强**：代码结构清晰，命名规范，易于理解
- **可维护性强**：低耦合高内聚，易于测试和扩展
- **类型安全**：充分利用 Rust 类型系统，减少运行时错误
- **性能优化**：合理的数据结构和算法，避免不必要的分配和复制

### 1.2 当前实现的问题

1. **职责不清**：`global::run` 函数过于庞大，承担了太多职责
2. **耦合度高**：CLI 参数直接传递到各个模块，导致紧耦合
3. **类型混乱**：使用大量 `Option` 和布尔标志，缺乏清晰的领域模型
4. **重复代码**：格式化和显示逻辑中存在大量重复判断
5. **难以测试**：模块间依赖复杂，单元测试困难
6. **缺乏抽象**：没有清晰的抽象层次，业务逻辑与实现细节混杂

## 2. 架构设计

### 2.1 分层架构

```
┌─────────────────────────────────────────┐
│         CLI Layer (命令行层)              │
│  - 参数解析                               │
│  - 参数验证                               │
│  - 帮助信息                               │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│      Application Layer (应用层)          │
│  - 配置构建                               │
│  - 流程编排                               │
│  - 错误处理                               │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│       Domain Layer (领域层)              │
│  - 进程模型                               │
│  - 选择策略                               │
│  - 排序策略                               │
│  - 格式化策略                             │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│    Infrastructure Layer (基础设施层)      │
│  - 进程数据采集                           │
│  - 系统信息查询                           │
│  - 输出渲染                               │
└─────────────────────────────────────────┘
```

### 2.2 核心模块

#### 2.2.1 CLI 模块 (`cli/`)

**职责**：处理命令行参数的解析和验证

```
cli/
├── mod.rs           # 模块入口
├── parser.rs        # 参数解析器
├── validator.rs     # 参数验证器
├── args.rs          # 参数定义
└── help.rs          # 帮助信息
```

**核心类型**：
- `RawArgs`: 原始命令行参数
- `ParsedArgs`: 解析后的参数
- `ValidationError`: 验证错误

#### 2.2.2 Config 模块 (`config/`)

**职责**：将 CLI 参数转换为应用配置

```
config/
├── mod.rs           # 模块入口
├── builder.rs       # 配置构建器
├── selection.rs     # 选择配置
├── format.rs        # 格式配置
└── output.rs        # 输出配置
```

**核心类型**：
- `PsConfig`: 完整的 ps 配置
- `SelectionConfig`: 进程选择配置
- `FormatConfig`: 输出格式配置
- `SortConfig`: 排序配置

#### 2.2.3 Domain 模块 (`domain/`)

**职责**：定义核心业务模型和策略

```
domain/
├── mod.rs           # 模块入口
├── process.rs       # 进程模型
├── selector.rs      # 选择器接口和实现
├── sorter.rs        # 排序器接口和实现
├── formatter.rs     # 格式化器接口和实现
└── filter.rs        # 过滤器
```

**核心类型**：
- `Process`: 进程领域模型
- `ProcessSelector`: 进程选择器 trait
- `ProcessSorter`: 进程排序器 trait
- `ProcessFormatter`: 进程格式化器 trait

#### 2.2.4 Collector 模块 (`collector/`)

**职责**：从系统收集进程数据

```
collector/
├── mod.rs           # 模块入口
├── process.rs       # 进程数据收集
├── thread.rs        # 线程数据收集
├── mapper.rs        # 数据映射器
└── cache.rs         # 数据缓存
```

**核心类型**：
- `ProcessCollector`: 进程收集器
- `ProcessData`: 原始进程数据
- `DataMapper`: 数据映射器

#### 2.2.5 Renderer 模块 (`renderer/`)

**职责**：渲染和输出结果

```
renderer/
├── mod.rs           # 模块入口
├── table.rs         # 表格渲染器
├── column.rs        # 列定义
├── layout.rs        # 布局管理
└── style.rs         # 样式定义
```

**核心类型**：
- `TableRenderer`: 表格渲染器
- `Column`: 列定义
- `Layout`: 布局配置

#### 2.2.6 Application 模块 (`app/`)

**职责**：应用流程编排

```
app/
├── mod.rs           # 模块入口
├── runner.rs        # 应用运行器
├── pipeline.rs      # 处理管道
└── error.rs         # 错误处理
```

**核心类型**：
- `PsApp`: 应用主类
- `Pipeline`: 处理管道
- `PsError`: 应用错误

## 3. 数据流

### 3.1 主流程

```
命令行参数
    ↓
[CLI Parser] → RawArgs
    ↓
[Validator] → ParsedArgs
    ↓
[Config Builder] → PsConfig
    ↓
[Process Collector] → Vec<ProcessData>
    ↓
[Data Mapper] → Vec<Process>
    ↓
[Process Selector] → Vec<Process> (filtered)
    ↓
[Process Sorter] → Vec<Process> (sorted)
    ↓
[Process Formatter] → Vec<FormattedRow>
    ↓
[Table Renderer] → Output
```

### 3.2 配置构建流程

```
ParsedArgs
    ↓
├─→ [Selection Builder] → SelectionConfig
├─→ [Format Builder] → FormatConfig
├─→ [Sort Builder] → SortConfig
└─→ [Output Builder] → OutputConfig
    ↓
PsConfig
```

## 4. 核心抽象

### 4.1 进程选择器 (ProcessSelector)

```rust
pub trait ProcessSelector {
    fn should_select(&self, process: &Process) -> bool;
}
```

**实现**：
- `AllSelector`: 选择所有进程
- `TtySelector`: 按 TTY 选择
- `UserSelector`: 按用户选择
- `PidSelector`: 按 PID 选择
- `CompositeSelector`: 组合选择器

### 4.2 进程排序器 (ProcessSorter)

```rust
pub trait ProcessSorter {
    fn compare(&self, a: &Process, b: &Process) -> Ordering;
}
```

**实现**：
- `PidSorter`: 按 PID 排序
- `CpuSorter`: 按 CPU 使用率排序
- `MemorySorter`: 按内存使用排序
- `CompositeSorter`: 组合排序器

### 4.3 进程格式化器 (ProcessFormatter)

```rust
pub trait ProcessFormatter {
    fn format(&self, process: &Process) -> FormattedRow;
    fn columns(&self) -> &[Column];
}
```

**实现**：
- `DefaultFormatter`: 默认格式
- `BsdFormatter`: BSD 格式
- `LongFormatter`: 长格式
- `ThreadFormatter`: 线程格式

## 5. 关键设计决策

### 5.1 使用 Builder 模式构建配置

**原因**：
- 配置构建逻辑复杂，涉及多个步骤
- 需要验证配置的一致性
- 便于测试和扩展

### 5.2 使用 Strategy 模式实现选择、排序和格式化

**原因**：
- 不同的选择、排序和格式化策略可以独立变化
- 易于添加新的策略
- 便于单元测试

### 5.3 使用 Pipeline 模式编排处理流程

**原因**：
- 处理流程清晰，易于理解
- 每个阶段可以独立测试
- 便于添加新的处理阶段

### 5.4 使用强类型而非布尔标志

**原因**：
- 类型安全，减少错误
- 代码更易读
- 编译器可以帮助检查

### 5.5 分离数据采集和业务逻辑

**原因**：
- 便于测试（可以 mock 数据采集）
- 业务逻辑不依赖具体的数据源
- 便于性能优化

## 6. 错误处理策略

### 6.1 错误类型层次

```rust
pub enum PsError {
    // CLI 层错误
    ParseError(ParseError),
    ValidationError(ValidationError),
    
    // 应用层错误
    ConfigError(ConfigError),
    
    // 基础设施层错误
    CollectionError(CollectionError),
    RenderError(RenderError),
    
    // 系统错误
    IoError(io::Error),
}
```

### 6.2 错误处理原则

1. **早期验证**：在 CLI 层尽早验证参数
2. **明确错误**：每个错误都有清晰的上下文信息
3. **优雅降级**：非关键错误不应导致程序崩溃
4. **用户友好**：错误信息对用户友好，提供解决建议

## 7. 性能优化策略

### 7.1 数据采集优化

- **按需采集**：只采集需要的字段
- **批量读取**：减少系统调用次数
- **缓存复用**：缓存不变的数据

### 7.2 内存优化

- **避免克隆**：使用引用而非克隆
- **预分配容量**：预估容量，减少重新分配
- **及时释放**：不再使用的数据及时释放

### 7.3 算法优化

- **高效排序**：使用合适的排序算法
- **快速过滤**：使用高效的过滤策略
- **延迟计算**：只在需要时计算

## 8. 测试策略

### 8.1 单元测试

- 每个模块都有独立的单元测试
- 使用 mock 隔离依赖
- 测试覆盖率 > 80%

### 8.2 集成测试

- 测试完整的处理流程
- 测试不同配置组合
- 测试边界条件

### 8.3 兼容性测试

- 与原生 ps 命令对比输出
- 测试各种参数组合
- 测试错误处理

## 9. 扩展性设计

### 9.1 新增选择策略

1. 实现 `ProcessSelector` trait
2. 在 `SelectionConfig` 中注册
3. 添加对应的 CLI 参数

### 9.2 新增输出格式

1. 实现 `ProcessFormatter` trait
2. 定义列配置
3. 在 `FormatConfig` 中注册

### 9.3 新增排序方式

1. 实现 `ProcessSorter` trait
2. 在 `SortConfig` 中注册
3. 添加对应的排序键

## 10. 与原有实现的对比

| 方面 | 原有实现 | 新架构 |
|------|---------|--------|
| 模块化 | 低，职责混杂 | 高，职责清晰 |
| 可读性 | 差，逻辑复杂 | 好，结构清晰 |
| 可测试性 | 差，难以隔离 | 好，易于测试 |
| 可扩展性 | 差，修改困难 | 好，易于扩展 |
| 类型安全 | 弱，大量布尔标志 | 强，使用强类型 |
| 性能 | 一般 | 优化空间大 |

## 11. 迁移计划

详见 `IMPLEMENTATION_PLAN.md`