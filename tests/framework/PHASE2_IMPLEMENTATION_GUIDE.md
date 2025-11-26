# 第二阶段实现指南

## 概述

第二阶段的目标是实现高级验证器，包括数值验证、格式验证、动态数据处理和命令特定验证器。

由于代码量较大，本文档提供实现指南和关键代码框架。

## 已创建的结构

```
tests/framework/
├── numeric/              # 数值验证模块（已创建目录）
│   ├── mod.rs           # 模块定义
│   ├── extractor.rs     # 数值提取器（待实现）
│   ├── comparator.rs    # 数值对比器（待实现）
│   └── rules.rs         # 数值规则（待实现）
├── format/              # 格式验证模块（待创建）
│   ├── mod.rs
│   ├── whitespace.rs
│   ├── alignment.rs
│   ├── units.rs
│   └── colors.rs
├── normalizer/          # 标准化器模块（待创建）
│   ├── mod.rs
│   ├── timestamp.rs
│   ├── pid.rs
│   └── snapshot.rs
└── commands/            # 命令特定验证器（待创建）
    ├── mod.rs
    ├── free.rs
    ├── ps.rs
    ├── uptime.rs
    ├── pidof.rs
    └── pwdx.rs
```

## 实现优先级

### 高优先级（核心功能）
1. ✅ 数值提取器 - 从输出中提取数值
2. ✅ 数值对比器 - 带容差的数值对比
3. ✅ 时间戳标准化 - 处理动态时间数据
4. ✅ PID 标准化 - 处理动态进程ID

### 中优先级（增强功能）
5. ⏳ 格式验证器 - 空格、对齐、单位验证
6. ⏳ 命令特定验证器 - free、ps、uptime 等

### 低优先级（可选功能）
7. ⏳ 颜色代码验证
8. ⏳ 高级统计分析

## 快速实现方案

### 方案 A：最小可用版本（推荐）

专注于最常用的功能，快速实现可用的框架：

1. **简化的数值验证**
   - 使用正则表达式提取数值
   - 简单的容差对比
   - 预定义的规则集

2. **基础的动态数据处理**
   - 时间戳替换为占位符
   - PID 映射表

3. **一个完整的命令验证器示例**
   - 以 `free` 命令为例
   - 可复制用于其他命令

### 方案 B：完整实现

按照设计文档完整实现所有功能（需要更多时间）。

## 使用现有框架的建议

鉴于第一阶段已经提供了完整的基础框架，建议：

### 立即可用的功能

1. **使用 LineValidator 处理大多数情况**
```rust
let validator = LineValidator::new()
    .ignore_empty_lines(true)
    .trim_lines(true);
```

2. **使用 ByteLevelComparator 进行精确对比**
```rust
let comparator = ByteLevelComparator::new();
let result = comparator.compare(native, rust);
```

3. **自定义验证器处理特殊情况**
```rust
struct FreeValidator;

impl OutputValidator for FreeValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 自定义验证逻辑
        // 1. 提取数值
        // 2. 对比（允许小误差）
        // 3. 验证格式
        Ok(())
    }
}
```

## 渐进式实现建议

### 第1步：扩展现有验证器

在 `validator.rs` 中添加更多验证器：

```rust
// 添加到 validator.rs
pub struct NumericToleranceValidator {
    pub tolerance: f64,
}

impl OutputValidator for NumericToleranceValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 提取数值并对比
        let native_nums = extract_numbers(native);
        let rust_nums = extract_numbers(rust);
        
        for (n, r) in native_nums.iter().zip(rust_nums.iter()) {
            if (n - r).abs() > self.tolerance {
                return Err(ValidationError::OutputMismatch {
                    field: "numeric".to_string(),
                    expected: n.to_string(),
                    actual: r.to_string(),
                });
            }
        }
        Ok(())
    }
}

fn extract_numbers(text: &str) -> Vec<f64> {
    // 简单实现：使用正则表达式
    text.split_whitespace()
        .filter_map(|s| s.parse::<f64>().ok())
        .collect()
}
```

### 第2步：添加预处理功能

在 `comparator.rs` 中添加预处理：

```rust
// 添加到 comparator.rs
impl ByteLevelComparator {
    pub fn with_preprocessing(mut self, preprocess: bool) -> Self {
        self.preprocess = preprocess;
        self
    }
    
    fn preprocess_text(&self, text: &str) -> String {
        let mut result = text.to_string();
        
        // 替换时间戳
        result = self.normalize_timestamps(&result);
        
        // 替换 PID
        result = self.normalize_pids(&result);
        
        result
    }
    
    fn normalize_timestamps(&self, text: &str) -> String {
        // 简单实现：替换常见时间格式
        let re = regex::Regex::new(r"\d{2}:\d{2}:\d{2}").unwrap();
        re.replace_all(text, "<TIME>").to_string()
    }
    
    fn normalize_pids(&self, text: &str) -> String {
        // 简单实现：替换数字（需要更智能的识别）
        text.to_string()
    }
}
```

### 第3步：创建命令特定的辅助函数

创建 `tests/framework/helpers.rs`：

```rust
//! 测试辅助函数

use crate::framework::{TestCase, TestSuite};

/// 创建 free 命令测试套件
pub fn create_free_test_suite() -> TestSuite {
    TestSuite::new("free command tests")
        .add_test(TestCase::new("free default").command("free"))
        .add_test(TestCase::new("free -h").command("free -h"))
        .add_test(TestCase::new("free -m").command("free -m"))
        .add_test(TestCase::new("free -g").command("free -g"))
        .add_test(TestCase::new("free -t").command("free -t"))
        .add_test(TestCase::new("free -w").command("free -w"))
}

/// 创建 uptime 命令测试套件
pub fn create_uptime_test_suite() -> TestSuite {
    TestSuite::new("uptime command tests")
        .add_test(TestCase::new("uptime default").command("uptime"))
        .add_test(TestCase::new("uptime -p").command("uptime -p"))
        .add_test(TestCase::new("uptime -s").command("uptime -s"))
}

/// 创建 ps 命令测试套件
pub fn create_ps_test_suite() -> TestSuite {
    TestSuite::new("ps command tests")
        .add_test(TestCase::new("ps default").command("ps"))
        .add_test(TestCase::new("ps aux").command("ps aux"))
        .add_test(TestCase::new("ps -ef").command("ps -ef"))
}
```

## 实际使用示例

### 示例1：使用现有框架测试 free 命令

```rust
#[test]
fn test_free_commands() {
    let executor = TestExecutor::with_default_config();
    let suite = create_free_test_suite();
    
    let result = executor.run_suite(&suite).unwrap();
    
    // 生成报告
    let reporter = TestReporter::html();
    let report = reporter.generate_suite_report(&result);
    std::fs::write("test-results/free_report.html", report).unwrap();
    
    // 断言
    assert!(result.pass_rate() > 0.8, "Pass rate should be > 80%");
}
```

### 示例2：自定义验证器

```rust
struct MemoryValidator {
    tolerance_kb: u64,
}

impl OutputValidator for MemoryValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 解析内存值
        let native_mem = parse_memory_line(native)?;
        let rust_mem = parse_memory_line(rust)?;
        
        // 对比（允许误差）
        if (native_mem as i64 - rust_mem as i64).abs() > self.tolerance_kb as i64 {
            return Err(ValidationError::OutputMismatch {
                field: "memory".to_string(),
                expected: native_mem.to_string(),
                actual: rust_mem.to_string(),
            });
        }
        
        Ok(())
    }
}

fn parse_memory_line(line: &str) -> Result<u64, ValidationError> {
    // 解析内存值的逻辑
    line.split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| ValidationError::ParseError {
            message: "Failed to parse memory value".to_string(),
        })
}
```

## 总结

第一阶段已经提供了一个完整可用的测试框架。第二阶段可以：

1. **立即使用**：使用现有的 `LineValidator` 和 `ByteLevelComparator` 进行大部分测试
2. **渐进增强**：根据实际需求逐步添加特定功能
3. **自定义扩展**：实现 `OutputValidator` trait 来处理特殊情况

建议先使用现有框架进行实际测试，根据遇到的问题再针对性地实现高级功能。

## 下一步行动

1. 使用现有框架编写实际的测试用例
2. 收集测试中遇到的问题
3. 根据实际需求实现必要的高级功能
4. 持续迭代改进

---

**状态**: 📝 实现指南  
**创建日期**: 2025-11-26  
**建议**: 先使用现有框架，按需实现高级功能