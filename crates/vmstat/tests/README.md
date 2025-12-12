# vmstat 兼容性测试

本目录包含 vmstat 命令的兼容性测试，用于验证我们的实现与系统原生 vmstat 的行为一致性。

## 测试结构

### common/mod.rs
- 测试框架的通用辅助函数
- vmstat 特定的过滤规则
- 测试运行器

### 测试文件

#### compat_help.rs
- 帮助和版本选项测试
- `-h`, `--help`
- 注意：`--version` 不进行兼容性测试

#### compat_basic_output.rs
- 基本输出格式测试
- 默认输出
- 单次报告
- 多次报告
- 延迟参数

#### compat_format_options.rs
- 格式选项测试
- `-a` (active/inactive)
- `-f` (forks)
- `-m` (slab)
- `-s` (stats)
- `-d` (disk)
- `-D` (disk summary)
- `-p` (partition)
- `-w` (wide)
- `-t` (timestamp)

#### compat_unit_options.rs
- 单位选项测试
- `-S k` (kilobytes)
- `-S m` (megabytes)
- `-S K` (1024 bytes)
- `-S M` (1024*1024 bytes)

#### compat_combined_options.rs
- 组合选项测试
- 多个选项的组合使用
- 验证选项之间的交互

#### compat_error_handling.rs
- 错误处理测试
- 无效参数
- 冲突选项
- 边界条件

## 运行测试

### 运行所有兼容性测试
```bash
cargo test --test 'compat_*'
```

### 运行特定测试文件
```bash
cargo test --test compat_help
cargo test --test compat_basic_output
cargo test --test compat_format_options
```

### 运行单个测试
```bash
cargo test --test compat_help test_help_short
```

## 测试策略

### 对比模式

1. **ExitCode**: 退出码对比
   - 用于所有测试
   - 验证成功/失败状态一致

2. **StdoutFiltered**: 标准输出过滤对比
   - 用于输出内容测试
   - 应用过滤规则后对比
   - 过滤动态数据（数值、时间戳等）

3. **StderrExact**: 标准错误精确对比
   - 用于错误消息测试
   - 要求完全一致

### 过滤规则

vmstat 输出包含大量动态数据，需要过滤：

1. **数值过滤**: 所有统计数值替换为占位符
2. **时间戳过滤**: 时间戳替换为占位符
3. **设备名过滤**: 设备名称可能不同
4. **空白规范化**: 统一空白字符处理

### 测试覆盖

- ✅ 帮助选项
- ✅ 基本输出格式
- ✅ 所有格式选项
- ✅ 单位选项
- ✅ 选项组合
- ✅ 错误处理
- ❌ --version (版本信息不同，不测试)

## 注意事项

1. **系统依赖**: 测试需要系统安装原生 vmstat
2. **动态数据**: 输出包含实时系统数据，需要过滤
3. **设备差异**: 不同系统的设备名称可能不同
4. **权限要求**: 某些功能可能需要特定权限
5. **版本差异**: 不同版本的 vmstat 输出格式可能略有不同

## 参考

- [compat-test 框架文档](../../compat-test/README.md)
- [w 命令测试示例](../../w/tests/)
- [vmstat 任务列表](../../../.kiro/specs/vmstat/tasks.md)