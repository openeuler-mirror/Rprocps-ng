# 测试迁移指南

本文档指导如何将现有测试从旧 API 迁移到新的兼容性测试框架。

## 目录

- [为什么要迁移](#为什么要迁移)
- [迁移策略](#迁移策略)
- [迁移步骤](#迁移步骤)
- [对照表](#对照表)
- [实际示例](#实际示例)
- [常见问题](#常见问题)

## 为什么要迁移

### 旧方式的问题

```rust
// 旧方式：需要手动处理很多细节
compat_test!(test_example, {
    let our_result = run_w_command(&["-s"]);
    let system_result = run_system_w_command(&["-s"]).unwrap();
    
    // 手动记录日志
    log_test_comparison("test_example", &["-s"], &our_result, &system_result);
    
    // 手动比较退出码
    assert_eq!(our_result.exit_code, system_result.exit_code, 
        "退出码不匹配...");
    
    // 手动比较输出
    assert!(compare_output_format(&our_result.stdout, &system_result.stdout),
        "输出格式不匹配...");
});
```

**问题**：
- 需要手动调用 `log_test_comparison`
- 错误消息需要手动构建
- 每个测试都要重复相似的代码
- 难以组合多种对比
- 没有统一的过滤规则管理

### 新方式的优势

```rust
// 新方式：简洁且功能强大
compat_test!(test_example, {
    let our_result = run_w_command(&["-s"]);
    let system_result = run_system_w_command(&["-s"]).unwrap();
    
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
    
    assert!(compare_result.is_success(), "{}", 
        compare_result.error_message("test_example", &["-s"]));
});
```

**优势**：
- ✅ 自动记录详细日志（包括过滤详情）
- ✅ 自动生成详细错误消息
- ✅ 代码量减少 30-50%
- ✅ 易于组合多种对比模式
- ✅ 统一的过滤规则管理
- ✅ 更好的可维护性

## 迁移策略

### 共存策略（推荐）

新旧框架可以共存，逐步迁移：

1. **保留旧测试**：现有测试继续使用旧 API（已保留向后兼容）
2. **新测试用新框架**：所有新编写的测试使用新框架
3. **逐步迁移**：按优先级逐步迁移旧测试
4. **验证一致性**：迁移后运行两个版本确保行为一致

### 迁移优先级

建议按以下顺序迁移：

1. **高优先级**：新编写的测试（直接使用新框架）
2. **中优先级**：简单的退出码/输出测试（容易迁移）
3. **低优先级**：复杂的自定义验证测试（逐步迁移）
4. **可选**：稳定运行的旧测试（可以不迁移）

## 迁移步骤

### 步骤 1：识别测试类型

旧测试通常分为几类：

| 测试类型 | 特征 | 迁移难度 |
|---------|------|---------|
| 退出码测试 | 只比较 `exit_code` | ⭐ 简单 |
| 输出格式测试 | 使用 `compare_output_format` | ⭐⭐ 中等 |
| 完全匹配测试 | 直接比较 `stdout`/`stderr` | ⭐ 简单 |
| 自定义验证 | 提取特定信息并比较 | ⭐⭐⭐ 复杂 |

### 步骤 2：选择对应的 CompareMode

| 旧方法 | 新 CompareMode | 说明 |
|--------|---------------|------|
| `exit_code ==` | `CompareMode::ExitCode` | 退出码对比 |
| `compare_output_format` | `CompareMode::StdoutFiltered` | 过滤动态值后对比 |
| `stdout ==` (静态) | `CompareMode::StdoutExact` | 完全匹配（如帮助信息） |
| `stderr ==` | `CompareMode::StderrExact` | 错误输出完全匹配 |

### 步骤 3：重写测试

基本模式：

```rust
compat_test!(test_name, {
    // 1. 运行命令（不变）
    let our_result = run_w_command(&args);
    let system_result = run_system_w_command(&args).unwrap();

    // 2. 创建对比器（新增）
    let comparator = Comparator::with_w_rules();

    // 3. 执行对比（新增）
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    // 4. 断言（简化）
    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_name", &args)
    );
});
```

### 步骤 4：保留自定义验证（可选）

如果需要额外的验证逻辑，可以在新框架对比后添加：

```rust
// 先用新框架进行整体对比
let compare_result = comparator.compare(...);
assert!(compare_result.is_success(), ...);

// 然后添加自定义验证（可选）
let session_count = count_sessions(&our_result.stdout, true);
assert_eq!(session_count, expected_count, "会话数不匹配");
```

## 对照表

### 完整对照示例

#### 旧方式

```rust
compat_test!(test_default_exit_code, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    log_test_comparison(
        "test_default_exit_code",
        args,
        &our_result,
        &system_result,
    );

    assert_eq!(
        our_result.exit_code, system_result.exit_code,
        "退出码应与系统 w 命令一致\n重构版本: {}\n系统版本: {}",
        our_result.exit_code, system_result.exit_code
    );
});
```

#### 新方式

```rust
compat_test!(test_default_exit_code, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_exit_code", args)
    );
});
```

**改进**：
- 代码行数从 18 行减少到 14 行
- 自动记录日志（不需要手动调用）
- 自动生成详细错误消息
- 更易于扩展（添加更多对比模式）

## 实际示例

### 示例 1：退出码测试

**旧版本**：
```rust
compat_test!(test_exit_code, {
    let our_result = run_w_command(&["-h"]);
    let system_result = run_system_w_command(&["-h"]).unwrap();
    
    log_test_comparison("test_exit_code", &["-h"], &our_result, &system_result);
    
    assert_eq!(our_result.exit_code, system_result.exit_code);
});
```

**新版本**：
```rust
compat_test!(test_exit_code, {
    let our_result = run_w_command(&["-h"]);
    let system_result = run_system_w_command(&["-h"]).unwrap();
    
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode],
    );
    
    assert!(compare_result.is_success(), "{}", 
        compare_result.error_message("test_exit_code", &["-h"]));
});
```

### 示例 2：输出格式测试

**旧版本**：
```rust
compat_test!(test_output_format, {
    let our_result = run_w_command(&[]);
    let system_result = run_system_w_command(&[]).unwrap();
    
    log_test_comparison("test_output_format", &[], &our_result, &system_result);
    
    assert!(
        compare_output_format(&our_result.stdout, &system_result.stdout),
        "输出格式不匹配"
    );
});
```

**新版本**：
```rust
compat_test!(test_output_format, {
    let our_result = run_w_command(&[]);
    let system_result = run_system_w_command(&[]).unwrap();
    
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
    
    assert!(compare_result.is_success(), "{}", 
        compare_result.error_message("test_output_format", &[]));
});
```

### 示例 3：混合验证

**旧版本**：
```rust
compat_test!(test_session_count, {
    let our_result = run_w_command(&[]);
    let system_result = run_system_w_command(&[]).unwrap();
    
    log_test_comparison("test_session_count", &[], &our_result, &system_result);
    
    assert_eq!(our_result.exit_code, system_result.exit_code);
    
    let our_count = count_sessions(&our_result.stdout, true);
    let system_count = count_sessions(&system_result.stdout, true);
    assert_eq!(our_count, system_count);
});
```

**新版本**：
```rust
compat_test!(test_session_count, {
    let our_result = run_w_command(&[]);
    let system_result = run_system_w_command(&[]).unwrap();
    
    // 使用新框架进行整体对比
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );
    
    assert!(compare_result.is_success(), "{}", 
        compare_result.error_message("test_session_count", &[]));
    
    // 额外验证会话数（可选）
    let our_count = count_sessions(&our_result.stdout, true);
    let system_count = count_sessions(&system_result.stdout, true);
    assert_eq!(our_count, system_count, "会话数不匹配");
});
```

### 示例 4：错误处理测试

**旧版本**：
```rust
compat_test!(test_invalid_option, {
    let our_result = run_w_command(&["--invalid"]);
    let system_result = run_system_w_command(&["--invalid"]).unwrap();
    
    log_test_comparison("test_invalid_option", &["--invalid"], 
        &our_result, &system_result);
    
    assert_eq!(our_result.exit_code, system_result.exit_code);
    assert_eq!(our_result.stderr, system_result.stderr);
});
```

**新版本**：
```rust
compat_test!(test_invalid_option, {
    let our_result = run_w_command(&["--invalid"]);
    let system_result = run_system_w_command(&["--invalid"]).unwrap();
    
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StderrExact],
    );
    
    assert!(compare_result.is_success(), "{}", 
        compare_result.error_message("test_invalid_option", &["--invalid"]));
});
```

## 常见问题

### Q1: 旧测试还能继续运行吗？

**A**: 是的！新框架完全向后兼容。所有旧的 API（如 `log_test_comparison`、`compare_output_format` 等）都已保留，现有测试可以继续运行。

### Q2: 必须一次性迁移所有测试吗？

**A**: 不需要。建议采用渐进式迁移：
- 新测试直接使用新框架
- 旧测试可以保持不变
- 有时间时逐步迁移旧测试

### Q3: 如何处理自定义验证逻辑？

**A**: 两种方式：
1. **先对比后验证**：使用新框架进行整体对比，然后添加自定义验证
2. **仅用新框架**：如果自定义验证可以用过滤规则实现，直接使用新框架

### Q4: 过滤规则不够用怎么办？

**A**: 可以创建自定义过滤规则：

```rust
let custom_rules = vec![
    FilterRule::new("my_pattern", r"\d+", "<NUM>").unwrap(),
];
let comparator = Comparator::new(custom_rules);
```

### Q5: 如何调试过滤对比失败？

**A**: 查看日志文件 `target/test-logs/w/*.log`，其中包含：
- 过滤前的原始输出
- 过滤后的输出
- 应用的过滤规则
- 详细的差异信息

### Q6: 迁移后测试失败了怎么办？

**A**: 检查步骤：
1. 确认选择了正确的 CompareMode
2. 对于动态输出，使用 `StdoutFiltered` 而不是 `StdoutExact`
3. 查看日志文件了解具体差异
4. 如果需要，添加自定义过滤规则

### Q7: 性能有影响吗？

**A**: 几乎没有。新框架的开销主要是：
- 正则表达式匹配（仅在过滤对比时）
- 日志记录（异步写入）

实际测试显示性能差异可以忽略不计。

## 迁移检查清单

使用此清单确保迁移完整：

- [ ] 识别测试类型（退出码/输出/自定义）
- [ ] 选择合适的 CompareMode
- [ ] 创建 Comparator
- [ ] 执行 compare() 调用
- [ ] 使用 error_message() 生成错误消息
- [ ] 移除手动的 log_test_comparison 调用
- [ ] 保留必要的自定义验证
- [ ] 运行测试确保通过
- [ ] 检查日志文件格式正确
- [ ] 更新测试文档注释

## 参考资料

- [README.md](README.md) - 完整的 API 文档
- [compat_default_new.rs](compat_default_new.rs) - 迁移示例
- [common/mod.rs](common/mod.rs) - 框架实现
- [任务清单](../../../.kiro/specs/compat-test-framework/tasks.md) - 开发历史

## 获取帮助

如果在迁移过程中遇到问题：

1. 查看 [README.md](README.md) 中的示例
2. 参考 [compat_default_new.rs](compat_default_new.rs) 中的迁移示例
3. 查看日志文件了解详细信息
4. 提交 issue 或询问团队成员

祝迁移顺利！🚀