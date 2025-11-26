# Rprocps-ng 集成测试

本目录包含 Rprocps-ng 项目的集成测试和兼容性验证框架。

## 目录结构

```
tests/
├── README.md                    # 本文件
├── framework/                   # 测试框架核心代码
│   ├── mod.rs                  # 模块定义和数据结构
│   ├── config.rs               # 测试配置
│   ├── executor.rs             # 测试执行器
│   ├── validator.rs            # 输出验证器
│   ├── comparator.rs           # 输出比较器
│   ├── tolerance.rs            # 容差验证器
│   ├── reporter.rs             # 测试报告生成器
│   ├── helpers.rs              # 辅助函数（已弃用，迁移到 commands/）
│   ├── numeric/                # 数值验证
│   └── ...
│
├── commands/                    # 命令测试模块（新增）
│   ├── mod.rs                  # 模块定义
│   └── free.rs                 # free 命令所有测试
│       ├── 测试套件定义
│       ├── 兼容性测试
│       ├── 容差测试
│       └── 使用示例

```

## 测试框架

测试框架用于验证 Rust 实现的 procps-ng 工具与原生 procps-ng 的输出完全一致。

### 主要特性

- ✅ **自动化执行** - 自动运行原生和 Rust 命令并对比
- ✅ **多种验证策略** - 字节级、行级、正则表达式验证
- ✅ **容差验证** - 处理动态数据（如内存值）
- ✅ **灵活的比较方式** - 精确比较、结构化比较
- ✅ **丰富的报告格式** - 文本、HTML、JSON 报告
- ✅ **按命令组织** - 每个命令的测试集中管理

### 快速开始

```bash
# 运行所有兼容性测试
cargo test --test compatibility_tests -- --ignored --nocapture

# 运行 free 命令的所有测试
cargo test --test commands -- --ignored --nocapture

# 运行特定测试
cargo test --test compatibility_tests test_free_compatibility -- --ignored --nocapture
```

### 查看测试报告

测试完成后，HTML 报告会保存在项目根目录的 `test-results/` 目录：

```bash
firefox test-results/free_compatibility.html
```

## 新的测试组织（方案B）

### 按命令组织的优势

✅ **集中管理**: 每个命令的所有测试在一个文件中  
✅ **易于查找**: 不需要在多个文件中搜索  
✅ **避免重复**: 测试套件定义、兼容性测试、容差测试都在一起  
✅ **清晰的职责**: 每个文件对应一个命令  

### Free 命令测试结构

```rust
// tests/commands/free.rs

// 1. 测试套件定义
pub fn suite_basic() -> TestSuite { ... }
pub fn suite_units() -> TestSuite { ... }
pub fn suite_display_options() -> TestSuite { ... }
pub fn suite_combinations() -> TestSuite { ... }
pub fn suite_complete() -> TestSuite { ... }

// 2. 兼容性测试
mod compatibility_tests {
    #[test] fn test_basic_compatibility() { ... }
    #[test] fn test_units_compatibility() { ... }
    #[test] fn test_complete_compatibility() { ... }
}

// 3. 容差测试
mod tolerance_tests {
    #[test] fn test_with_tolerance() { ... }
    #[test] fn test_tolerance_validator_basic() { ... }
}

// 4. 使用示例
mod examples {
    #[test] fn example_single_test() { ... }
    #[test] fn example_test_suite() { ... }
}
```

## 文档

- **[快速开始](framework/QUICKSTART.md)** - 5分钟上手指南
- **[详细文档](framework/README.md)** - 完整功能说明和使用方法
- **[测试组织方案](FREE_TEST_ORGANIZATION_PROPOSAL.md)** - 测试重构方案说明
- **[完成总结](framework/FINAL_SUMMARY.md)** - 项目成果总结

## 测试覆盖

| 命令 | 测试套件 | 测试用例数 | 状态 |
|------|---------|-----------|------|
| free | 5个套件 | 20+ | ✅ 已重构 |
| uptime | 基础测试 | 3 | ✅ |
| ps | 基础测试 | 5+ | ✅ |
| pidof | 基础测试 | 3 | ✅ |
| pwdx | 基础测试 | 2 | ✅ |

## 运行测试

### 运行 Free 命令测试

```bash
# 运行所有 free 测试
cargo test --test commands -- --ignored --nocapture

# 运行特定测试套件
cargo test --test commands compatibility_tests -- --ignored --nocapture
cargo test --test commands tolerance_tests -- --ignored --nocapture
cargo test --test commands examples -- --ignored --nocapture
```

### 运行其他命令测试

```bash
# 运行 uptime 测试
cargo test --test compatibility_tests test_uptime_compatibility -- --ignored --nocapture

# 运行 ps 测试
cargo test --test compatibility_tests test_ps_compatibility -- --ignored --nocapture

# 运行所有命令测试
cargo test --test compatibility_tests test_all_commands_compatibility -- --ignored --nocapture
```

## 添加新测试

### 为 Free 命令添加测试

编辑 `tests/commands/free.rs`:

```rust
// 添加新的测试套件
pub fn suite_new_feature() -> TestSuite {
    TestSuite::new("free new feature tests")
        .add_test(TestCase::new("test1").command("free --new-flag"))
        // ...
}

// 添加兼容性测试
#[cfg(test)]
mod compatibility_tests {
    #[test]
    #[ignore]
    fn test_new_feature_compatibility() {
        let suite = suite_new_feature();
        // ...
    }
}
```

### 为新命令添加测试

1. 创建 `tests/commands/your_command.rs`
2. 在 `tests/commands/mod.rs` 中添加 `pub mod your_command;`
3. 按照 `free.rs` 的结构组织测试

## 与项目其他测试的关系

### 测试层次

```
┌─────────────────────────────────────────┐
│   项目级测试 (tests/)                    │
│   - 兼容性验证                           │
│   - 端到端测试                           │
│   - 输出对比                             │
│   - 按命令组织 (commands/)               │
└─────────────────────────────────────────┘
              ↑
┌─────────────────────────────────────────┐
│   Crate 级测试 (crates/*/tests/)         │
│   - 功能测试                             │
│   - 模块测试                             │
│   - 边界条件测试                         │
└─────────────────────────────────────────┘
              ↑
┌─────────────────────────────────────────┐
│   实现代码 (crates/*/src/)               │
└─────────────────────────────────────────┘
```

### 职责划分

| 维度 | Crate 级测试 | 项目级测试 |
|------|-------------|-----------|
| **位置** | `crates/*/tests/` | `tests/` |
| **依赖** | 不依赖原生工具 | 依赖原生工具 |
| **数据** | 模拟数据 | 真实系统数据 |
| **速度** | 快 | 慢 |
| **目的** | 功能正确性 | 兼容性验证 |
| **运行** | `cargo test -p free` | `cargo test --test compatibility_tests` |

## 常见问题

### Q: 测试失败显示 "Binary not found"

**A**: 确保已编译对应的工具：

```bash
cargo build
# 或编译特定工具
cargo build -p free
```

### Q: 如何调试失败的测试？

**A**: 

1. 查看 HTML 报告中的详细差异
2. 使用 `--nocapture` 查看完整输出
3. 手动运行命令对比：

```bash
/usr/bin/free -h
./target/debug/free -h
```

### Q: 动态数据导致测试失败怎么办？

**A**: 使用容差验证器，参考 `tests/commands/free.rs` 中的 `tolerance_tests` 模块。

## 迁移说明

### 从旧结构迁移

如果你有使用旧的 `framework::helpers` 中的函数：

```rust
// 旧代码
use framework::create_free_test_suite;
let suite = create_free_test_suite();

// 新代码
use commands::free;
let suite = free::suite_complete();
```

### 向后兼容

- `compatibility_tests.rs` 仍然可用，但使用新的 `commands::free` 模块
- `tolerance_tests.rs` 已简化，实际测试在 `commands::free` 中
- `example_test.rs` 已删除，示例在 `commands::free::examples` 中

## 贡献

欢迎贡献：

- 添加新的测试用例
- 改进验证器和比较器
- 完善文档和示例
- 报告 bug 和问题

## 许可

与主项目保持一致。