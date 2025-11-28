# Kill 兼容性测试

本目录包含 kill 命令的兼容性测试，用于验证我们的实现与系统原生 kill 命令的兼容性。

## 测试结构

- `common/mod.rs` - 测试公共模块，提供测试工具和日志功能
- `compat_*.rs` - 各类兼容性测试文件
- `integration_test.rs` - 集成测试

## 兼容性测试日志

### 功能说明

所有兼容性测试在运行时会自动记录以下信息到日志文件：

1. **测试命令** - 执行的完整命令及参数
2. **重构版本输出** - 我们实现的 kill 命令的输出和退出码（包含字节数和行数）
3. **原生版本输出** - 系统原生 kill 命令的输出和退出码（包含字节数和行数）
4. **详细比较结果**：
   - 退出码是否匹配
   - 标准输出是否完全匹配
   - 标准错误是否完全匹配
   - 如有差异，显示逐行对比和字符级差异分析

### 重要特性

- **强制英文输出**：通过设置 `LANG=C` 和 `LC_ALL=C` 环境变量，确保原生 kill 命令输出英文，避免本地化差异
- **多路径查找**：优先使用 `/usr/bin/kill`，避免调用 shell 内置的 kill 命令
- **严格对比**：不仅比较退出码，还逐字节、逐行比较输出内容
- **差异分析**：当输出不匹配时，详细显示哪一行、哪些字符不同

### 日志文件位置

日志文件保存在项目根目录下：
```
target/test-logs/kill_compat_test_<timestamp>.log
```

每次运行测试时会创建一个新的日志文件，文件名包含时间戳以避免覆盖。

### 运行测试

运行所有兼容性测试：
```bash
cargo test --package kill --test compat_*
```

运行特定的兼容性测试：
```bash
# 信号发送测试
cargo test --package kill --test compat_signal_sending

# 错误处理测试
cargo test --package kill --test compat_error_handling

# 批量操作测试
cargo test --package kill --test compat_batch_operations

# 输出格式测试
cargo test --package kill --test compat_output_format

# 特殊情况测试
cargo test --package kill --test compat_special_cases

# 信号列表测试
cargo test --package kill --test compat_signal_list

# 帮助和版本测试
cargo test --package kill --test compat_help_version
```

### 查看日志

测试运行时会在标准错误输出中显示日志文件路径：
```
兼容性测试日志文件: /path/to/project/target/test-logs/kill_compat_test_1234567890.log
```

日志文件格式示例：
```
================================================================================
Kill 兼容性测试日志
时间戳: 1234567890
日志文件: /path/to/project/target/test-logs/kill_compat_test_1234567890.log
工作目录: /path/to/project/crates/kill
================================================================================

--- 测试: test_help_exit_code ---
时间戳: 1234567890

命令参数: kill --help

【重构版本】
退出码: 0
标准输出:
Usage: kill [options] <pid> [...]

Options:
  -s, --signal <signal>  Signal to send
  -l, --list [signal]    List signal names
  -L, --table            List signal names in a table
  -h, --help             Print help
  -V, --version          Print version

【原生版本】
退出码: 0
标准输出:
Usage:
 kill [options] <pid> [...]

Options:
 <pid> [...]            send signal to every <pid> listed
 -<signal>, -s, --signal <signal>
                        specify the <signal> to be sent
 -l, --list=[<signal>]  list all signal names, or convert one to a name
 -L, --table            list all signal names in a nice table

 -h, --help     display this help and exit
 -V, --version  output version information and exit

【比较结果】
退出码匹配: ✓
标准输出匹配: ✗
标准输出差异:
  长度不同: 245 vs 312
  行数不同: 12 vs 15
  第 1 行不同:
    重构版本: "Usage: kill [options] <pid> [...]"
    原生版本: "Usage:"
    长度: 37 vs 6
  第 2 行不同:
    重构版本: ""
    原生版本: " kill [options] <pid> [...]"
    长度: 0 vs 28
  ...
标准错误匹配: ✓
================================================================================
```

## 测试覆盖范围

### 信号发送 (compat_signal_sending.rs)
- 发送到不存在的进程
- 发送信号 0（检查进程存在）
- 使用 -s 选项发送信号
- 使用信号名称发送
- 使用信号编号发送

### 错误处理 (compat_error_handling.rs)
- 无效的信号名称
- 无效的 PID
- 无参数调用
- 无效的信号编号
- 权限不足

### 批量操作 (compat_batch_operations.rs)
- 多个 PID
- 混合有效和无效的 PID
- 大量 PID

### 输出格式 (compat_output_format.rs)
- 成功时无输出
- 错误输出到 stderr
- 帮助信息格式
- 信号列表输出

### 特殊情况 (compat_special_cases.rs)
- 信号 0 的特殊含义
- -- 分隔符
- 负数 PID（进程组）
- 带/不带 SIG 前缀的信号名

### 信号列表 (compat_signal_list.rs)
- 列出所有信号
- 表格格式列出信号
- 按编号查询信号
- 按名称查询信号
- 查询无效信号

### 帮助和版本 (compat_help_version.rs)
- --help 选项
- --version 选项
- -h 短选项

## 注意事项

1. 兼容性测试需要系统安装有 `/bin/kill` 命令
2. 如果系统没有 kill 命令，测试会自动跳过
3. 某些测试（如权限测试）的行为可能因运行环境而异
4. 日志文件会持续累积，建议定期清理 `target/test-logs` 目录