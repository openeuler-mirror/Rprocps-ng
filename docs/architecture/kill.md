# kill 架构设计文档

## 1. 概述

本文档描述了 `kill` 命令的架构设计。该设计充分利用 Rust 的类型安全、零成本抽象和内存安全特性，同时保持与 procps-ng 的完全兼容性。

### 1.1 设计目标

- **类型安全**：利用 Rust 类型系统在编译时捕获错误
- **高性能**：充分利用 libproc 的缓存机制和零拷贝特性
- **可读性强**：清晰的模块划分和命名规范
- **可维护性强**：低耦合高内聚，易于测试和扩展
- **完全兼容**：与 procps-ng 的 kill 命令行为完全一致
- **安全性**：利用 Rust 的所有权系统防止内存安全问题

### 1.2 核心特性

✅ **信号发送**
- 支持所有标准 POSIX 信号
- 支持实时信号（SIGRTMIN-SIGRTMAX）
- 信号名称和编号的双向转换
- 批量进程信号发送

✅ **进程验证**
- 进程存在性检查
- 权限验证
- 友好的错误提示

✅ **灵活的接口**
- 支持信号名称（SIGTERM, TERM, 15）
- 支持进程组（-PID）
- 支持列出所有信号（-l）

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
│  - 信号定义                               │
│  - 信号解析                               │
│  - 进程目标                               │
│  - 发送策略                               │
└─────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────┐
│    Infrastructure Layer (基础设施层)      │
│  - 系统调用封装                           │
│  - 进程验证                               │
│  - 信号发送                               │
└─────────────────────────────────────────┘
```

### 2.2 模块结构

```
crates/kill/
├── Cargo.toml                      # 项目配置
├── README.md                       # 项目说明
├── src/
│   ├── main.rs                     # 程序入口 (~40行)
│   ├── types.rs                    # 类型定义 (~200行)
│   ├── cli.rs                      # 命令行解析 (~180行)
│   ├── signal.rs                   # 信号定义和解析 (~350行)
│   ├── target.rs                   # 目标进程处理 (~100行)
│   ├── sender.rs                   # 信号发送器 (~150行)
│   ├── validator.rs                # 进程验证 (~80行)
│   ├── formatter.rs                # 输出格式化 (~150行)
│   └── runner.rs                   # 运行器 (~100行)
└── tests/
    ├── integration_test.rs         # 集成测试
    └── signal_test.rs              # 信号测试
```

**预估代码量**：~1,350 行核心代码

### 2.3 数据流

```
命令行参数
    ↓
[CLI Parser] → Config
    ↓
{列出信号?}
    ├─ Yes → [Formatter] → 输出
    └─ No → [Runner]
              ↓
         [SignalSender]
              ↓
         [Validator] → libproc
              ↓
         libc::kill()
              ↓
         SendResult
              ↓
         [Formatter] → 输出
```

## 3. 核心类型设计

### 3.1 Signal - 信号类型

```rust
/// 信号类型（类型安全的信号表示）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Standard(StandardSignal),
    Realtime(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum StandardSignal {
    SIGHUP = 1,
    SIGINT = 2,
    SIGTERM = 15,
    SIGKILL = 9,
    // ... 其他信号
}
```

**设计亮点**：
- 使用枚举区分标准信号和实时信号
- `#[repr(i32)]` 保证与 C ABI 兼容
- 编译时类型检查，防止无效信号
- 零成本抽象，编译后等同于整数

### 3.2 Target - 目标进程

```rust
/// 目标进程
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Process(i32),
    ProcessGroup(i32),
    AllProcesses,
}
```

**设计亮点**：
- 类型安全地表示不同类型的目标
- 避免使用魔法数字（-1 表示所有进程）
- 提供语义化的 API

### 3.3 Config - 配置结构

```rust
pub struct Config {
    pub signal: Signal,
    pub targets: Vec<Target>,
    pub list_signals: bool,
    pub list_format: ListFormat,
    pub verbose: bool,
}
```

## 4. 核心模块详解

### 4.1 signal.rs - 信号处理

**职责**：信号的解析、验证和转换

**核心功能**：

1. **信号解析**
```rust
impl SignalParser {
    pub fn parse(s: &str) -> Result<Signal, String> {
        // 支持多种格式：
        // - 数字：9, 15
        // - 名称：SIGTERM, TERM
        // - 实时信号：SIGRTMIN, SIGRTMIN+5
    }
}
```

2. **信号验证**
- 范围检查（1-31 标准信号，34-64 实时信号）
- 名称规范化（移除 SIG 前缀）
- 别名支持（IOT→ABRT, CLD→CHLD）

**Rust 优势**：
- 模式匹配简化解析逻辑
- `Result` 类型强制错误处理
- 静态方法避免不必要的实例化

### 4.2 cli.rs - 命令行解析

**支持的选项**：

| 选项 | 长选项 | 描述 |
|------|--------|------|
| `-s SIGNAL` | `--signal SIGNAL` | 指定要发送的信号 |
| `-l [SIGNAL]` | `--list [SIGNAL]` | 列出信号或查询信号 |
| `-L` | `--table` | 以表格形式列出信号 |
| `-v` | `--verbose` | 详细模式 |
| `-h` | `--help` | 显示帮助 |
| `-V` | `--version` | 显示版本 |
| `-SIGNAL` | - | 短格式指定信号（如 -9） |

**解析策略**：
1. 顺序解析参数
2. 识别选项和目标
3. 验证参数组合
4. 构建配置对象

### 4.3 sender.rs - 信号发送器

**核心流程**：
```rust
pub struct SignalSender {
    validator: ProcessValidator,
}

impl SignalSender {
    pub fn send(&self, signal: Signal, target: Target) -> SendResult {
        // 1. 验证目标进程
        // 2. 调用系统调用
        // 3. 处理结果
        // 4. 返回 SendResult
    }
}
```

**系统调用封装**：
```rust
let result = unsafe { libc::kill(pid, signal_number) };
```

**错误映射**：
- `ESRCH` → `ProcessNotFound`
- `EPERM` → `PermissionDenied`
- `EINVAL` → `InvalidPid`

### 4.4 validator.rs - 进程验证

**验证策略**：
```rust
pub struct ProcessValidator {
    info: ProcInfo,
}

impl ProcessValidator {
    pub fn validate(&self, pid: i32) -> Result<(), SendError> {
        // 使用 libproc 检查进程存在性
        match self.info.process(pid) {
            Ok(_) => Ok(()),
            Err(Error::ProcessNotFound(_)) => Err(SendError::ProcessNotFound),
            Err(Error::PermissionDenied { .. }) => Ok(()), // 允许继续
            Err(_) => Err(SendError::SystemError(...)),
        }
    }
}
```

### 4.5 formatter.rs - 输出格式化

**输出格式**：

1. **表格格式** (`-L`)
```
 1) SIGHUP       2) SIGINT       3) SIGQUIT      4) SIGILL
 5) SIGTRAP      6) SIGABRT      7) SIGBUS       8) SIGFPE
```

2. **单行格式** (`-l`)
```
HUP INT QUIT ILL TRAP ABRT BUS FPE KILL USR1 ...
```

3. **查询格式** (`-l SIGNAL`)
```
TERM
```

### 4.6 runner.rs - 运行器

**执行流程**：
```rust
pub fn run(config: &Config) -> i32 {
    let sender = SignalSender::new();
    let mut failed = false;
    
    for target in &config.targets {
        let result = sender.send(config.signal, *target);
        if !result.success {
            formatter::print_result(&result, config.verbose);
            failed = true;
        }
    }
    
    if failed { 1 } else { 0 }
}
```

## 5. Rust 优势体现

### 5.1 类型安全

**问题**：C 语言中信号使用整数表示，容易出错
```c
kill(pid, 15);  // 15 是什么信号？
```

**Rust 解决方案**：使用强类型枚举
```rust
sender.send(Signal::Standard(StandardSignal::SIGTERM), target);
```

### 5.2 错误处理

**Rust 解决方案**：使用 `Result` 类型
```rust
pub fn send(&self, signal: Signal, target: Target) -> SendResult {
    match self.send_signal(signal, target) {
        Ok(()) => SendResult { success: true, error: None },
        Err(e) => SendResult { success: false, error: Some(e) },
    }
}
```

### 5.3 内存安全

**Rust 保证**：
- 所有权系统防止悬垂指针
- 边界检查防止缓冲区溢出
- 借用检查器防止数据竞争

### 5.4 零成本抽象

**枚举优化**：
```rust
#[repr(i32)]
pub enum StandardSignal {
    SIGTERM = 15,
}
```
- 编译后直接使用整数
- 无运行时开销
- 保持类型安全

### 5.5 模式匹配

```rust
match num {
    1..=31 => StandardSignal::from_number(num)
        .map(Signal::Standard)
        .ok_or_else(|| format!("invalid signal: {}", num)),
    34..=64 => Ok(Signal::Realtime((num - 34) as u8)),
    _ => Err(format!("invalid signal: {}", num)),
}
```

## 6. 性能优化

### 6.1 避免不必要的验证

- 特殊 PID（-1, 进程组）跳过验证
- 批量发送时共享验证器实例
- 延迟验证到必要时刻

### 6.2 高效的数据结构

- `Vec<Target>` 用于目标列表（顺序访问）
- 枚举而非字符串（零成本）
- 栈分配优先于堆分配

### 6.3 编译器优化

- 使用 `#[inline]` 标记热路径函数
- 启用 LTO（Link Time Optimization）
- Release 模式编译优化

## 7. 错误处理策略

### 7.1 错误类型

```rust
pub enum SendError {
    ProcessNotFound,
    PermissionDenied,
    InvalidPid,
    SystemError(String),
}
```

### 7.2 错误处理原则

1. **早期验证**：在 CLI 层验证参数格式
2. **明确错误**：每个错误都有清晰的上下文
3. **友好消息**：用户可理解的错误描述
4. **正确退出码**：遵循 POSIX 标准

## 8. 测试策略

### 8.1 单元测试

```rust
#[test]
fn test_signal_parse_number() {
    assert_eq!(SignalParser::parse("15").unwrap(), 
               Signal::Standard(StandardSignal::SIGTERM));
}

#[test]
fn test_signal_parse_name() {
    assert_eq!(SignalParser::parse("TERM").unwrap(), 
               Signal::Standard(StandardSignal::SIGTERM));
}
```

### 8.2 集成测试

- 发送信号到自身进程
- 列出所有信号
- 查询特定信号
- 错误处理（不存在的进程）

### 8.3 兼容性测试

```bash
diff <(kill -l) <(target/release/kill -l)
diff <(kill -L) <(target/release/kill -L)
```

## 9. 使用示例

### 9.1 基本用法

```bash
# 发送默认信号（SIGTERM）
kill 1234

# 指定信号（多种格式）
kill -9 1234
kill -KILL 1234
kill -s KILL 1234

# 发送到进程组
kill -TERM -1234

# 批量发送
kill -9 1234 5678 9012
```

### 9.2 列出信号

```bash
# 单行格式
kill -l

# 表格格式
kill -L

# 查询信号
kill -l 15        # 输出: TERM
```

## 10. 依赖关系

### 10.1 Cargo.toml

```toml
[package]
name = "kill"
version = "0.1.0"
edition = "2021"
license = "GPL-2.0-or-later"

[dependencies]
libproc = { path = "../libproc" }
libc = "0.2"
```

### 10.2 依赖说明

- **libproc**：进程验证（可选，用于友好错误）
- **libc**：系统调用接口（kill 函数）

## 11. 实现计划

### 11.1 Phase 1：核心功能（2-3天）

- [ ] 类型定义（types.rs）
- [ ] 信号解析（signal.rs）
- [ ] CLI 解析（cli.rs）
- [ ] 信号发送（sender.rs）

### 11.2 Phase 2：完善功能（1-2天）

- [ ] 进程验证（validator.rs）
- [ ] 错误处理
- [ ] 输出格式化（formatter.rs）
- [ ] 运行器（runner.rs）

### 11.3 Phase 3：测试和优化（1-2天）

- [ ] 单元测试
- [ ] 集成测试
- [ ] 兼容性测试
- [ ] 性能优化

### 11.4 Phase 4：文档和发布（1天）

- [ ] README 文档
- [ ] 使用示例
- [ ] 发布准备

## 12. 验收标准

✅ **功能完整性**
- 支持所有标准信号
- 支持实时信号
- 支持所有命令行选项

✅ **兼容性**
- 与 procps-ng 输出一致
- 退出码一致
- 错误消息一致

✅ **质量标准**
- 测试覆盖率 > 80%
- 无 clippy 警告
- 通过所有集成测试

## 13. 总结

### 13.1 架构优势

1. **类型安全**：编译时捕获错误
2. **内存安全**：无缓冲区溢出、悬垂指针
3. **高性能**：零成本抽象，与 C 版本相当
4. **可维护**：清晰的模块划分，易于扩展
5. **可测试**：高度模块化，易于单元测试

### 13.2 Rust 特性利用

- ✅ 枚举和模式匹配
- ✅ Result 类型错误处理
- ✅ 所有权系统
- ✅ 零成本抽象
- ✅ 类型推导
- ✅ Trait 系统

### 13.3 代码质量

- **简洁性**：~1,350 行核心代码
- **可读性**：清晰的命名和结构
- **可维护性**：低耦合高内聚
- **可扩展性**：易于添加新功能

---

**文档版本**: 1.0  
**最后更新**: 2024-11-26  
**状态**: ✅ 设计完成，待实现