# Rprocps-ng 项目结构

## 概述

本文档说明 Rprocps-ng 项目的目录结构和组织方式。

## 项目结构

```
Rprocps-ng/
├── Cargo.toml                      # Workspace 配置和集成测试配置
├── Cargo.lock                      # 依赖锁定文件
├── README.md                       # 项目主文档
├── TESTING_FRAMEWORK.md            # 测试框架总览
├── TESTING_FRAMEWORK_DESIGN.md     # 测试框架设计文档
├── TEST_FAILURE_ANALYSIS.md        # 测试失败分析
├── PROJECT_STRUCTURE.md            # 本文件
│
├── crates/                         # 所有二进制工具和库
│   ├── libproc/                   # 公共库：procfs 读取和解析
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   ├── examples/
│   │   └── benches/
│   │
│   ├── free/                      # free 命令实现
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   └── tests/                # 单元测试
│   │
│   ├── uptime/                    # uptime 命令实现
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   └── tests/                # 单元测试
│   │
│   ├── ps/                        # ps 命令实现
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   ├── tests/                # 单元测试
│   │   └── docs/
│   │
│   ├── pidof/                     # pidof 命令实现
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   └── tests/                # 单元测试
│   │
│   └── pwdx/                      # pwdx 命令实现
│       ├── Cargo.toml
│       ├── src/
│       └── tests/                # 单元测试
│
├── tests/                          # 集成测试和兼容性验证
│   ├── README.md                  # 测试目录说明
│   ├── framework/                 # 测试框架核心代码
│   │   ├── mod.rs                # 模块定义
│   │   ├── config.rs             # 测试配置
│   │   ├── executor.rs           # 测试执行器
│   │   ├── validator.rs          # 输出验证器
│   │   ├── comparator.rs         # 输出比较器
│   │   ├── reporter.rs           # 测试报告生成器
│   │   ├── helpers.rs            # 辅助函数
│   │   ├── numeric/              # 数值验证（Phase 2）
│   │   └── *.md                  # 框架文档
│   │
│   ├── compatibility_tests.rs     # 兼容性测试
│   └── example_test.rs           # 框架使用示例
│
├── scripts/                        # 辅助脚本
│   ├── free.sh
│   ├── uptime.sh
│   ├── ps.sh
│   ├── pidof_compare.sh
│   └── pwdx.sh
│
└── test-results/                   # 测试报告输出目录
    └── *.html                     # HTML 测试报告
```

## 目录说明

### 根目录

- **Cargo.toml**: Workspace 配置，定义所有成员 crate 和集成测试
- **README.md**: 项目主文档，包含项目目标、构建方法、使用说明
- **TESTING_FRAMEWORK.md**: 测试框架的总览和快速开始
- **TESTING_FRAMEWORK_DESIGN.md**: 测试框架的完整设计文档
- **TEST_FAILURE_ANALYSIS.md**: 测试失败的详细分析报告

### crates/ - 二进制工具和库

每个子目录是一个独立的 Rust crate：

#### libproc/
公共库，提供 procfs 读取、解析和兼容层功能。

**主要模块**:
- `process.rs` - 进程信息读取
- `meminfo.rs` - 内存信息读取
- `sysinfo.rs` - 系统信息读取
- `items/` - 各种数据项定义

**特点**:
- 被所有命令工具依赖
- 提供统一的 procfs 访问接口
- 包含性能基准测试

#### free/, uptime/, ps/, pidof/, pwdx/
各个命令工具的实现。

**标准结构**:
```
command/
├── Cargo.toml          # Crate 配置
├── src/
│   ├── main.rs        # 入口点
│   ├── cli.rs         # 命令行参数解析
│   ├── collector.rs   # 数据采集
│   ├── formatter.rs   # 输出格式化
│   └── ...
├── tests/             # 单元测试
│   └── *.rs
└── ARCHITECTURE.md    # 架构文档
```

**测试类型**:
- `tests/` 目录：单元测试和模块测试
- 测试各个模块的功能正确性
- 不涉及与原生工具的对比

### tests/ - 集成测试

**用途**: 跨 crate 的集成测试和兼容性验证

#### framework/ - 测试框架
完整的测试验证框架，用于对比 Rust 实现与原生 procps-ng。

**核心组件**:
- `executor.rs` - 自动执行原生和 Rust 命令
- `validator.rs` - 多种输出验证策略
- `comparator.rs` - 输出比较逻辑
- `reporter.rs` - 测试报告生成（文本/HTML/JSON）
- `helpers.rs` - 预定义测试套件

**文档**:
- `README.md` - 详细使用文档
- `QUICKSTART.md` - 快速开始指南
- `IMPLEMENTATION_STATUS.md` - 实现状态
- `FINAL_SUMMARY.md` - 完成总结

#### 测试文件
- `compatibility_tests.rs` - 实际的兼容性测试
- `example_test.rs` - 框架使用示例

### scripts/ - 辅助脚本

传统的 bash 脚本，用于快速对比测试。

### test-results/ - 测试报告

测试框架生成的 HTML 报告输出目录。

## 测试层次

### 1. 单元测试（crates/*/tests/）

**位置**: 各个 crate 的 `tests/` 目录  
**目的**: 测试单个模块和函数的正确性  
**运行**: `cargo test -p <crate-name>`

示例：
```bash
cargo test -p free
cargo test -p uptime
cargo test -p ps
```

### 2. 集成测试（tests/）

**位置**: 项目根目录的 `tests/` 目录  
**目的**: 端到端测试，验证与原生工具的兼容性  
**运行**: `cargo test --test <test-name>`

示例：
```bash
cargo test --test compatibility_tests -- --ignored --nocapture
```

### 3. 基准测试（crates/libproc/benches/）

**位置**: libproc 的 `benches/` 目录  
**目的**: 性能测试和优化  
**运行**: `cargo bench -p libproc`

## 构建和运行

### 构建所有工具

```bash
# 构建所有 crate
cargo build --workspace

# 构建 release 版本
cargo build --workspace --release
```

### 构建单个工具

```bash
cargo build -p free
cargo build -p uptime
cargo build -p ps
```

### 运行工具

```bash
# Debug 版本
./target/debug/free -h
./target/debug/uptime
./target/debug/ps aux

# Release 版本
./target/release/free -h
```

### 运行测试

```bash
# 运行所有单元测试
cargo test --workspace

# 运行单个 crate 的测试
cargo test -p free

# 运行集成测试
cargo test --test compatibility_tests -- --ignored --nocapture

# 运行特定的集成测试
cargo test --test compatibility_tests test_free_compatibility -- --ignored --nocapture
```

## 依赖关系

```
┌─────────────────────────────────────┐
│   二进制工具 (free, uptime, ps...)   │
│   - 命令行接口                       │
│   - 输出格式化                       │
└─────────────────────────────────────┘
              ↓ 依赖
┌─────────────────────────────────────┐
│   libproc                           │
│   - procfs 读取                     │
│   - 数据解析                         │
│   - 公共功能                         │
└─────────────────────────────────────┘
              ↓ 读取
┌─────────────────────────────────────┐
│   /proc 文件系统                     │
└─────────────────────────────────────┘
```

## 开发工作流

### 1. 添加新功能

```bash
# 1. 在对应的 crate 中实现功能
cd crates/free
vim src/formatter.rs

# 2. 添加单元测试
vim tests/formatter_test.rs

# 3. 运行单元测试
cargo test -p free

# 4. 运行集成测试验证兼容性
cd ../..
cargo test --test compatibility_tests test_free_compatibility -- --ignored --nocapture
```

### 2. 添加新命令

```bash
# 1. 创建新的 crate
mkdir -p crates/newcmd/src
cd crates/newcmd

# 2. 创建 Cargo.toml
cat > Cargo.toml << EOF
[package]
name = "newcmd"
version = "0.1.0"
edition = "2021"

[dependencies]
libproc = { path = "../libproc" }
EOF

# 3. 实现命令
vim src/main.rs

# 4. 添加到 workspace
cd ../..
vim Cargo.toml  # 添加 "crates/newcmd" 到 members

# 5. 添加集成测试
vim tests/framework/helpers.rs  # 添加 create_newcmd_test_suite()
vim tests/compatibility_tests.rs  # 添加 test_newcmd_compatibility()
```

### 3. 调试测试失败

```bash
# 1. 运行测试查看失败
cargo test --test compatibility_tests test_free_compatibility -- --ignored --nocapture

# 2. 查看 HTML 报告
firefox test-results/free_compatibility.html

# 3. 手动对比输出
/usr/bin/free -h
./target/debug/free -h

# 4. 使用 diff 查看差异
diff <(/usr/bin/free -h) <(./target/debug/free -h)
```

## 最佳实践

### 代码组织

1. **单一职责**: 每个模块只负责一个功能
2. **清晰分层**: CLI → 业务逻辑 → 数据采集
3. **公共代码**: 放在 libproc 中共享

### 测试策略

1. **单元测试**: 测试每个函数和模块
2. **集成测试**: 验证端到端功能和兼容性
3. **基准测试**: 确保性能不退化

### 文档维护

1. **代码注释**: 解释复杂逻辑
2. **README**: 每个 crate 都有说明文档
3. **ARCHITECTURE**: 记录设计决策

## 常见问题

### Q: 为什么测试框架在 tests/ 而不是 crates/？

**A**: 测试框架是跨 crate 的集成测试工具，不是一个独立的二进制工具。放在 `tests/` 目录：
- 更清晰地表明其用途（测试）
- 避免与二进制工具混淆
- 符合 Rust 项目的标准结构

### Q: 如何添加新的测试用例？

**A**: 
1. 在 `tests/framework/helpers.rs` 中添加到对应的测试套件
2. 或在 `tests/compatibility_tests.rs` 中创建新的测试函数

### Q: 单元测试和集成测试有什么区别？

**A**:
- **单元测试** (`crates/*/tests/`): 测试单个模块，不依赖外部工具
- **集成测试** (`tests/`): 测试完整流程，对比原生工具输出

## 参考文档

- [Cargo Book - Workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Rust Book - Testing](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [测试框架文档](tests/framework/README.md)

---

**维护者**: Rprocps-ng 团队  
**最后更新**: 2025-11-26