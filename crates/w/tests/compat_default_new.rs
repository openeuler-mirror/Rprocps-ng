//! w 默认输出兼容性测试（使用新框架）
//!
//! 这是使用新测试框架重写的 compat_default.rs 示例。
//! 展示了如何将旧测试迁移到新的对比框架。
//!
//! **验证需求: 1.1, 1.2, 1.3**

#[macro_use]
mod common;

use common::{
    CompareMode, Comparator, count_sessions, extract_column_headers,
    run_system_w_command, run_w_command,
};

// ============================================================================
// 默认输出兼容性测试（新框架版本）
//
// 使用新的 Comparator 和 CompareMode 进行测试
// **验证需求: 1.1, 1.2, 1.3**
// ============================================================================

/// 测试默认输出退出码与系统命令一致
///
/// **迁移说明**：
/// - 旧版本：手动比较退出码并记录日志
/// - 新版本：使用 CompareMode::ExitCode 自动对比和记录
///
/// **验证需求: 1.1**
compat_test!(test_default_exit_code_compatibility_new, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    // 使用新框架：创建对比器并执行退出码对比
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode],
    );

    // 断言对比成功（自动记录日志）
    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_exit_code_compatibility_new", args)
    );
});

/// 测试默认输出格式与系统命令一致
///
/// **迁移说明**：
/// - 旧版本：使用 compare_output_format 手动比较格式
/// - 新版本：使用 CompareMode::StdoutFiltered 自动过滤动态值并对比
///
/// **验证需求: 1.3**
compat_test!(test_default_output_format_compatibility_new, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    // 使用新框架：过滤对比自动处理动态内容（时间、负载等）
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,  // 自动过滤动态值
        ],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_output_format_compatibility_new", args)
    );
});

/// 测试默认输出列标题与系统命令一致
///
/// **迁移说明**：
/// - 旧版本：手动提取和比较列标题
/// - 新版本：使用过滤对比 + 手动验证列标题（混合方式）
///
/// **验证需求: 1.2, 1.3**
compat_test!(test_default_column_headers_compatibility_new, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    // 方式 1：使用新框架进行整体对比
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_column_headers_compatibility_new", args)
    );

    // 方式 2：额外验证列标题（可选，用于更详细的诊断）
    let our_headers = extract_column_headers(&our_result.stdout);
    let system_headers = extract_column_headers(&system_result.stdout);

    assert!(our_headers.is_some(), "应能从重构版本提取列标题");
    assert!(system_headers.is_some(), "应能从系统版本提取列标题");

    assert_eq!(
        our_headers.unwrap(),
        system_headers.unwrap(),
        "列标题应与系统 w 命令一致"
    );
});

/// 测试默认输出会话数与系统命令一致
///
/// **迁移说明**：
/// - 旧版本：手动计数和比较会话数
/// - 新版本：使用过滤对比 + 手动验证会话数（混合方式）
///
/// **验证需求: 1.1, 1.2**
compat_test!(test_default_session_count_compatibility_new, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    // 使用新框架进行整体对比
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_session_count_compatibility_new", args)
    );

    // 额外验证会话数（可选）
    let our_count = count_sessions(&our_result.stdout, true);
    let system_count = count_sessions(&system_result.stdout, true);

    assert_eq!(
        our_count, system_count,
        "会话数应与系统 w 命令一致\n重构版本: {}\n系统版本: {}",
        our_count, system_count
    );
});

// ============================================================================
// 迁移总结和最佳实践
// ============================================================================

/// 完整示例：推荐的测试写法
///
/// 这是使用新框架的推荐写法，简洁且功能完整
compat_test!(test_default_recommended_pattern, {
    let args: &[&str] = &[];
    let our_result = run_w_command(args);
    let system_result = run_system_w_command(args).expect("系统 w 命令执行失败");

    // 推荐：使用 Comparator 进行多模式对比
    let comparator = Comparator::with_w_rules();
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[
            CompareMode::ExitCode,        // 总是检查退出码
            CompareMode::StdoutFiltered,  // 对于有动态值的输出使用过滤对比
        ],
    );

    // 简洁的断言，自动生成详细错误消息和日志
    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_default_recommended_pattern", args)
    );
});

// ============================================================================
// 迁移指南
// ============================================================================

/*
## 迁移步骤

### 1. 识别测试类型

旧测试通常分为几类：
- 退出码测试：只比较 exit_code
- 输出格式测试：使用 compare_output_format
- 完全匹配测试：直接比较 stdout/stderr
- 自定义验证：提取特定信息并比较

### 2. 选择对应的 CompareMode

| 旧方法 | 新 CompareMode | 说明 |
|--------|---------------|------|
| `exit_code ==` | `CompareMode::ExitCode` | 退出码对比 |
| `compare_output_format` | `CompareMode::StdoutFiltered` | 过滤动态值后对比 |
| `stdout ==` | `CompareMode::StdoutExact` | 完全匹配（静态输出） |
| `stderr ==` | `CompareMode::StderrExact` | 错误输出完全匹配 |

### 3. 重写测试

基本模式：
```rust
compat_test!(test_name, {
    // 1. 运行命令
    let our_result = run_w_command(&args);
    let system_result = run_system_w_command(&args).unwrap();

    // 2. 创建对比器
    let comparator = Comparator::with_w_rules();

    // 3. 执行对比
    let compare_result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutFiltered],
    );

    // 4. 断言
    assert!(
        compare_result.is_success(),
        "{}",
        compare_result.error_message("test_name", &args)
    );
});
```

### 4. 保留自定义验证（可选）

如果需要额外的验证逻辑（如会话数、列标题），可以在新框架对比后添加：

```rust
// 先用新框架进行整体对比
let compare_result = comparator.compare(...);
assert!(compare_result.is_success(), ...);

// 然后添加自定义验证
let session_count = count_sessions(&our_result.stdout, true);
assert_eq!(session_count, expected_count);
```

### 5. 优势对比

**旧方式的问题**：
- 需要手动调用 log_test_comparison
- 错误消息需要手动构建
- 每个测试都要重复相似的代码
- 难以组合多种对比

**新方式的优势**：
- 自动记录日志（包括过滤详情）
- 自动生成详细错误消息
- 代码更简洁（减少 30-50% 代码量）
- 易于组合多种对比模式
- 更好的可维护性

### 6. 迁移优先级

建议按以下顺序迁移：
1. 新编写的测试：直接使用新框架
2. 简单的退出码/输出测试：容易迁移
3. 复杂的自定义验证测试：逐步迁移
4. 保持旧测试运行：确保向后兼容

### 7. 共存策略

新旧框架可以共存：
- 旧测试继续使用旧 API（已保留）
- 新测试使用新框架
- 逐步迁移，不影响现有测试

*/