# pidof 实现计划

## 项目文件结构

```
crates/pidof/
├── Cargo.toml
├── ARCHITECTURE.md          # 架构设计文档（已创建）
├── IMPLEMENTATION_PLAN.md   # 本文件
├── src/
│   ├── main.rs             # 程序入口
│   ├── cli.rs              # 命令行参数解析
│   ├── finder.rs           # 进程查找核心逻辑
│   ├── matcher.rs          # 进程名匹配逻辑
│   ├── filter.rs           # 进程过滤
│   ├── output.rs           # 输出格式化
│   └── types.rs            # 共享类型定义
├── tests/
│   └── integration_test.rs # 集成测试
└── examples/
    └── usage.md            # 使用示例
```

## 文件内容规格

### 1. Cargo.toml

```toml
[package]
name = "pidof"
version = "0.1.0"
edition = "2021"
authors = ["Rprocps-ng Contributors"]
description = "Find the process ID of a running program"
license = "GPL-2.0-or-later"

[[bin]]
name = "pidof"
path = "src/main.rs"

[dependencies]
libproc = { path = "../libproc" }

[dev-dependencies]
# 用于集成测试
```

### 2. src/main.rs

**职责**：
- 程序入口点
- 初始化libproc
- 调用CLI解析
- 执行查找逻辑
- 设置退出码

**关键点**：
- 简洁的main函数
- 错误处理
- 退出码管理

### 3. src/types.rs

**定义的类型**：

#### Config 结构体
```rust
pub struct Config {
    pub programs: Vec<String>,      // 要查找的程序名
    pub single_shot: bool,           // -s
    pub check_root: bool,            // -c
    pub quiet: bool,                 // -q
    pub with_workers: bool,          // -w
    pub scripts: bool,               // -x
    pub omit_pids: HashSet<i32>,     // -o
    pub separator: String,           // -S
    pub help: bool,                  // -h
    pub version: bool,               // -V
}
```

#### ProcessInfo 结构体
```rust
pub struct ProcessInfo {
    pub pid: i32,
    pub comm: String,                // /proc/[pid]/comm
    pub exe: Option<String>,         // /proc/[pid]/exe
    pub cmdline: Vec<String>,        // /proc/[pid]/cmdline
    pub root: Option<String>,        // /proc/[pid]/root
}
```

### 4. src/cli.rs

**职责**：
- 解析命令行参数
- 验证参数有效性
- 打印帮助和版本信息
- 处理错误消息

**关键功能**：
1. `parse() -> Config` - 主解析函数
2. `parse_omit_pids()` - 解析-o选项（支持逗号分隔和%PPID）
3. `print_help()` - 打印帮助到stdout
4. `print_usage_stderr()` - 打印使用说明到stderr
5. `print_version()` - 打印版本信息

**错误处理**：
- 无效选项 → 退出码2
- 缺少参数 → 退出码2
- 没有程序名 → 退出码2

### 5. src/finder.rs

**职责**：
- 遍历/proc目录
- 读取进程信息
- 调用匹配器
- 收集匹配的PID

**关键功能**：
1. `run(config: &Config) -> i32` - 主执行函数
2. `find_pids_for_program(program: &str, config: &Config) -> Vec<i32>`
3. `read_process_info(pid: i32) -> Option<ProcessInfo>`
4. `read_comm(pid: i32) -> Option<String>`
5. `read_exe(pid: i32) -> Option<String>`
6. `read_cmdline(pid: i32) -> Vec<String>`
7. `read_root(pid: i32) -> Option<String>`

**性能考虑**：
- 使用迭代器避免不必要的分配
- 提前退出（single-shot模式）
- 优雅处理权限错误

### 6. src/matcher.rs

**职责**：
- 实现进程名匹配逻辑
- 支持多种匹配模式
- 处理脚本匹配（-x选项）

**关键功能**：
1. `matches(program: &str, proc_info: &ProcessInfo, config: &Config) -> bool`
2. `matches_comm(program: &str, comm: &str) -> bool`
3. `matches_exe(program: &str, exe: &str) -> bool`
4. `matches_script(program: &str, cmdline: &[String]) -> bool`
5. `is_interpreter(path: &str) -> bool`

**匹配规则**：
1. **comm匹配**：
   - 精确匹配
   - basename匹配

2. **exe匹配**：
   - 完整路径匹配
   - basename匹配

3. **脚本匹配**（-x选项）：
   - 检查cmdline[0]是否是解释器
   - 检查cmdline[1]是否匹配程序名

### 7. src/filter.rs

**职责**：
- 应用各种过滤条件
- 处理-o选项（忽略PID）
- 处理-c选项（检查根目录）
- 处理-s选项（single-shot）

**关键功能**：
1. `apply_filters(pids: &[i32], config: &Config) -> Vec<i32>`
2. `read_self_root() -> Option<String>`
3. `read_process_root(pid: i32) -> Option<String>`

**过滤顺序**：
1. 忽略指定的PID（-o）
2. 检查根目录（-c）
3. 限制为单个PID（-s）

### 8. src/output.rs

**职责**：
- 格式化输出
- 处理分隔符
- 处理quiet模式

**关键功能**：
1. `print_pids(pids: &[i32], config: &Config)`

**输出格式**：
- 默认：空格分隔，换行结尾
- 自定义分隔符：使用-S指定
- quiet模式：不输出

## 实现步骤

### Phase 1: 基础框架（优先级：高）

1. ✅ 创建架构文档
2. ⬜ 创建Cargo.toml
3. ⬜ 创建types.rs（定义Config和ProcessInfo）
4. ⬜ 创建main.rs（基本框架）
5. ⬜ 创建cli.rs（基本参数解析，支持-h和-V）
6. ⬜ 测试：能够编译和显示帮助信息

### Phase 2: 核心功能（优先级：高）

7. ⬜ 实现finder.rs（基本进程遍历和信息读取）
8. ⬜ 实现matcher.rs（comm和exe匹配）
9. ⬜ 实现output.rs（基本输出）
10. ⬜ 测试：能够查找简单的进程名

### Phase 3: 完整选项支持（优先级：中）

11. ⬜ 实现cli.rs的所有选项解析
12. ⬜ 实现filter.rs（所有过滤逻辑）
13. ⬜ 实现matcher.rs的脚本匹配（-x选项）
14. ⬜ 测试：所有选项都能正常工作

### Phase 4: 测试与验证（优先级：高）

15. ⬜ 编写单元测试
16. ⬜ 编写集成测试
17. ⬜ 创建scripts/pidof.sh对比脚本
18. ⬜ 与原生pidof对比验证
19. ⬜ 修复发现的问题

### Phase 5: 优化与文档（优先级：低）

20. ⬜ 性能优化
21. ⬜ 代码审查和重构
22. ⬜ 完善文档和注释
23. ⬜ 添加使用示例

## 测试用例清单

### 基本功能测试
- [ ] 查找存在的进程（如bash）
- [ ] 查找不存在的进程
- [ ] 同时查找多个程序
- [ ] 查找完整路径
- [ ] 查找basename

### 选项测试
- [ ] `-s` single-shot模式
- [ ] `-c` check-root模式
- [ ] `-q` quiet模式
- [ ] `-w` with-workers模式
- [ ] `-x` scripts模式
- [ ] `-o pid` 忽略单个PID
- [ ] `-o pid1,pid2` 忽略多个PID
- [ ] `-o %PPID` 忽略父进程
- [ ] `-S ","` 自定义分隔符
- [ ] `-h` 帮助信息
- [ ] `-V` 版本信息

### 组合测试
- [ ] `-s -x` 组合
- [ ] `-c -o` 组合
- [ ] `-q -s` 组合

### 边界测试
- [ ] 无效选项
- [ ] 缺少参数
- [ ] 空程序名
- [ ] 特殊字符在程序名中
- [ ] 权限不足的进程

### 对比测试
- [ ] 与原生pidof输出完全一致
- [ ] 退出码一致
- [ ] 错误消息格式一致

## 关键决策点

### 1. 错误处理策略
- 权限错误：静默跳过
- 读取失败：静默跳过
- 参数错误：打印错误并退出

### 2. 性能优化
- 使用迭代器而非收集所有PID
- single-shot模式提前退出
- 缓存自身根目录（-c选项）

### 3. 兼容性
- 完全对齐procps-ng 4.0.5
- 错误消息格式一致
- 输出格式一致
- 退出码一致

## 依赖关系

```
main.rs
  ├─> cli.rs (parse)
  └─> finder.rs (run)
        ├─> matcher.rs (matches)
        ├─> filter.rs (apply_filters)
        └─> output.rs (print_pids)

types.rs (被所有模块使用)
```

## 注意事项

1. **线程安全**：当前实现不需要考虑多线程
2. **内存管理**：避免不必要的克隆和分配
3. **错误处理**：优雅处理所有I/O错误
4. **测试覆盖**：确保所有分支都有测试
5. **文档**：每个公共函数都要有文档注释

## 下一步行动

1. 切换到code模式
2. 按照Phase 1的步骤开始实现
3. 每完成一个Phase，运行测试验证
4. 持续与原生pidof对比验证行为

## 参考资料

- procps-ng源码：https://gitlab.com/procps-ng/procps
- pidof man手册：`man pidof`
- /proc文件系统文档：`man 5 proc`