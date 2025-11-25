# pidof V2 实现计划 - 基于 libproc V2 API

## 概述

本文档详细说明如何将 pidof 从旧架构迁移到基于 libproc V2 API 的新架构。

## 实施阶段

### Phase 0: 准备阶段（预计 1-2 天）

#### 0.1 扩展 libproc V2 API

**目标**：为 pidof 添加必要的 Item 类型

**任务清单**：

1. **添加 Exe Item**
   - 文件：`crates/libproc/src/v2/items/basic.rs`
   - 添加 `Exe` 结构体和 Item 实现
   - 读取 `/proc/[pid]/exe` 符号链接
   - 添加单元测试

2. **添加 Root Item**
   - 文件：`crates/libproc/src/v2/items/basic.rs`
   - 添加 `Root` 结构体和 Item 实现
   - 读取 `/proc/[pid]/root` 符号链接
   - 添加单元测试

3. **更新 ItemId 枚举**
   - 文件：`crates/libproc/src/v2/item.rs`
   - 添加 `Exe` 和 `Root` 变体

4. **导出新 Item**
   - 文件：`crates/libproc/src/v2/mod.rs`
   - 在公开导出中添加 `Exe` 和 `Root`

**验收标准**：
```rust
// 测试代码
let info = ProcInfo::new();
let process = info.process(1)?;
let exe = process.get::<Exe>()?;
let root = process.get::<Root>()?;
assert!(!exe.is_empty());
assert!(!root.is_empty());
```

#### 0.2 创建 pidof V2 分支

```bash
cd crates/pidof
git checkout -b feature/v2-api-integration
```

### Phase 1: 核心模块重构（预计 2-3 天）

#### 1.1 重构 types.rs

**变更内容**：
- 保留 `Config` 结构体（不变）
- 移除 `ProcessInfo` 结构体（由 V2 的 `Process` 替代）

**文件对比**：
```rust
// 旧版本
pub struct ProcessInfo {
    pub pid: i32,
    pub comm: String,
    pub exe: Option<String>,
    pub cmdline: Vec<String>,
    pub root: Option<String>,
}

// 新版本
// 不再需要此结构体，直接使用 libproc::v2::Process
```

**测试**：
- 确保 `Config` 结构体编译通过
- 确保 Default 实现正常工作

#### 1.2 重构 main.rs

**变更内容**：
```rust
// 旧版本
fn main() {
    libproc::init();  // 旧 API 初始化
    let config = cli::parse();
    let exit_code = finder::run(&config);
    std::process::exit(exit_code);
}

// 新版本
fn main() {
    let config = cli::parse();
    
    if config.help {
        cli::print_help();
        std::process::exit(0);
    }
    
    if config.version {
        cli::print_version();
        std::process::exit(0);
    }
    
    let info = ProcInfo::new();  // V2 API 入口
    let exit_code = finder::run(&info, &config);
    std::process::exit(exit_code);
}
```

**测试**：
- 编译通过
- 帮助信息正常显示
- 版本信息正常显示

#### 1.3 重构 finder.rs

**变更内容**：

1. **修改函数签名**：
```rust
// 旧版本
pub fn run(config: &Config) -> i32

// 新版本
pub fn run(info: &ProcInfo, config: &Config) -> i32
```

2. **重写进程遍历逻辑**：
```rust
// 旧版本
let proc_dir = match fs::read_dir("/proc") {
    Ok(dir) => dir,
    Err(_) => return pids,
};

for entry in proc_dir.flatten() {
    let file_name = entry.file_name();
    let name_str = file_name.to_string_lossy();
    
    if let Ok(pid) = name_str.parse::<i32>() {
        if let Some(proc_info) = read_process_info(pid) {
            if matcher::matches(program, &proc_info, config) {
                pids.push(pid);
            }
        }
    }
}

// 新版本
let processes = match info.processes() {
    Ok(iter) => iter,
    Err(_) => return pids,
};

for process in processes {
    if matcher::matches(&process, program, config) {
        pids.push(process.pid());
        
        if config.single_shot {
            break;
        }
    }
}
```

3. **移除手动读取函数**：
   - 删除 `read_process_info()`
   - 删除 `read_comm()`
   - 删除 `read_exe()`
   - 删除 `read_cmdline()`
   - 删除 `read_root()`

**测试**：
- 单元测试：测试 `find_pids_for_program()` 函数
- 集成测试：测试完整的查找流程

#### 1.4 重构 matcher.rs

**变更内容**：

1. **修改函数签名**：
```rust
// 旧版本
pub fn matches(program: &str, proc_info: &ProcessInfo, config: &Config) -> bool

// 新版本
pub fn matches(process: &Process, program: &str, config: &Config) -> bool
```

2. **使用 V2 API 获取数据**：
```rust
// 旧版本
if matches_comm(program, &proc_info.comm) {
    return true;
}

if let Some(ref exe) = proc_info.exe {
    if matches_exe(program, exe) {
        return true;
    }
}

// 新版本
if let Some(comm) = process.try_get::<Comm>() {
    if matches_comm(program, &comm) {
        return true;
    }
}

if let Some(exe) = process.try_get::<Exe>() {
    if matches_exe(program, &exe) {
        return true;
    }
}
```

3. **脚本匹配优化**：
```rust
// 旧版本
if matches_script(program, &proc_info.cmdline) {
    return true;
}

// 新版本
if let Some(cmdline) = process.try_get::<Cmdline>() {
    if matches_script(program, &cmdline) {
        return true;
    }
}
```

**测试**：
- 测试 comm 匹配
- 测试 exe 匹配
- 测试脚本匹配
- 测试 basename 匹配

#### 1.5 简化 filter.rs

**变更内容**：

1. **使用 V2 API 的 Root Item**（如果已实现）：
```rust
// 旧版本
if config.check_root {
    let self_root = read_self_root();
    filtered.retain(|&pid| {
        if let Some(proc_root) = read_process_root(pid) {
            self_root.as_ref().map_or(false, |sr| sr == &proc_root)
        } else {
            false
        }
    });
}

// 新版本（理想情况）
if config.check_root {
    let info = ProcInfo::new();
    let self_root = info.process(std::process::id() as i32)
        .ok()
        .and_then(|p| p.try_get::<Root>());
    
    filtered.retain(|&pid| {
        if let Ok(process) = info.process(pid) {
            if let Some(proc_root) = process.try_get::<Root>() {
                return self_root.as_ref().map_or(false, |sr| sr == &proc_root);
            }
        }
        false
    });
}
```

**注意**：如果 Root Item 未实现，保持使用 `fs::read_link()` 的回退方案。

**测试**：
- 测试 omit_pids 过滤
- 测试 check_root 过滤
- 测试 single_shot 过滤

### Phase 2: 测试与验证（预计 2-3 天）

#### 2.1 单元测试

**创建测试文件**：`src/tests/mod.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use libproc::v2::ProcInfo;
    
    #[test]
    fn test_find_init_process() {
        let info = ProcInfo::new();
        let config = Config {
            programs: vec!["systemd".to_string(), "init".to_string()],
            ..Default::default()
        };
        
        let exit_code = finder::run(&info, &config);
        assert_eq!(exit_code, 0);
    }
    
    #[test]
    fn test_single_shot_mode() {
        let info = ProcInfo::new();
        let config = Config {
            programs: vec!["bash".to_string()],
            single_shot: true,
            ..Default::default()
        };
        
        let exit_code = finder::run(&info, &config);
        // 应该只返回一个 PID
    }
    
    #[test]
    fn test_nonexistent_process() {
        let info = ProcInfo::new();
        let config = Config {
            programs: vec!["nonexistent_program_xyz".to_string()],
            ..Default::default()
        };
        
        let exit_code = finder::run(&info, &config);
        assert_eq!(exit_code, 1);
    }
}
```

#### 2.2 集成测试

**创建测试文件**：`tests/integration_test.rs`

```rust
use std::process::Command;

#[test]
fn test_pidof_help() {
    let output = Command::new("cargo")
        .args(&["run", "--package", "pidof", "--", "--help"])
        .output()
        .expect("Failed to execute pidof");
    
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Usage"));
}

#[test]
fn test_pidof_version() {
    let output = Command::new("cargo")
        .args(&["run", "--package", "pidof", "--", "--version"])
        .output()
        .expect("Failed to execute pidof");
    
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("pidof"));
}

#[test]
fn test_pidof_find_init() {
    let output = Command::new("cargo")
        .args(&["run", "--package", "pidof", "--", "systemd"])
        .output()
        .expect("Failed to execute pidof");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("1") || stdout.is_empty());
}
```

#### 2.3 性能基准测试

**创建基准测试文件**：`benches/pidof_bench.rs`

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use libproc::v2::ProcInfo;

fn bench_find_process(c: &mut Criterion) {
    let info = ProcInfo::new();
    
    c.bench_function("find systemd", |b| {
        b.iter(|| {
            let config = Config {
                programs: vec!["systemd".to_string()],
                ..Default::default()
            };
            finder::run(black_box(&info), black_box(&config))
        });
    });
}

criterion_group!(benches, bench_find_process);
criterion_main!(benches);
```

#### 2.4 对比测试

**创建对比脚本**：`scripts/pidof_compare.sh`

```bash
#!/bin/bash

# 对比新旧 pidof 的输出

echo "=== 测试 1: 查找 systemd ==="
echo "原生 pidof:"
pidof systemd
echo "新 pidof:"
cargo run --package pidof -- systemd

echo ""
echo "=== 测试 2: single-shot 模式 ==="
echo "原生 pidof:"
pidof -s bash
echo "新 pidof:"
cargo run --package pidof -- -s bash

echo ""
echo "=== 测试 3: 脚本匹配 ==="
echo "原生 pidof:"
pidof -x test.sh
echo "新 pidof:"
cargo run --package pidof -- -x test.sh
```

### Phase 3: 优化与完善（预计 1-2 天）

#### 3.1 性能优化

**优化点**：

1. **利用缓存**：
   - 在多次查询时复用 `ProcInfo` 实例
   - 避免不必要的 `clear_cache()` 调用

2. **提前退出**：
   - single-shot 模式下找到第一个匹配即返回
   - 使用迭代器的 `take_while()` 等方法

3. **减少分配**：
   - 使用 `Vec::with_capacity()` 预分配空间
   - 避免不必要的字符串克隆

#### 3.2 错误处理完善

**改进点**：

1. **权限错误**：
   - 优雅处理无法访问的进程
   - 不影响其他进程的查找

2. **进程消失**：
   - 处理查找过程中进程退出的情况
   - 使用 `try_get()` 而不是 `get()`

3. **用户友好的错误消息**：
   - 提供清晰的错误提示
   - 与原生 pidof 的错误消息保持一致

#### 3.3 文档更新

**更新内容**：

1. **README.md**：
   - 更新架构说明
   - 添加 V2 API 使用说明
   - 更新性能数据

2. **代码注释**：
   - 为所有公共函数添加文档注释
   - 解释关键设计决策

3. **示例代码**：
   - 添加使用示例
   - 创建 examples 目录

### Phase 4: 发布准备（预计 1 天）

#### 4.1 最终测试

**测试清单**：
- [ ] 所有单元测试通过
- [ ] 所有集成测试通过
- [ ] 性能基准测试完成
- [ ] 与原生 pidof 对比测试通过
- [ ] 在不同系统上测试（如果可能）

#### 4.2 代码审查

**审查清单**：
- [ ] 代码风格一致（运行 `cargo fmt`）
- [ ] 无 clippy 警告（运行 `cargo clippy`）
- [ ] 文档完整
- [ ] 无未使用的代码
- [ ] 错误处理完善

#### 4.3 版本发布

1. **更新版本号**：
   - `Cargo.toml`: `version = "0.2.0"`

2. **创建 CHANGELOG**：
   ```markdown
   # Changelog
   
   ## [0.2.0] - 2024-XX-XX
   
   ### Changed
   - 完全重构为基于 libproc V2 API
   - 性能提升 5-10x
   - 代码量减少约 30%
   
   ### Added
   - 智能缓存支持
   - 更好的类型安全
   
   ### Fixed
   - 改进错误处理
   ```

3. **合并到主分支**：
   ```bash
   git checkout main
   git merge feature/v2-api-integration
   git tag v0.2.0
   ```

## 时间估算

| 阶段 | 预计时间 | 关键里程碑 |
|------|----------|-----------|
| Phase 0: 准备 | 1-2 天 | V2 API 扩展完成 |
| Phase 1: 重构 | 2-3 天 | 核心模块重构完成 |
| Phase 2: 测试 | 2-3 天 | 所有测试通过 |
| Phase 3: 优化 | 1-2 天 | 性能达标 |
| Phase 4: 发布 | 1 天 | 版本发布 |
| **总计** | **7-11 天** | **V2 版本上线** |

## 风险与应对

### 风险 1: V2 API 功能不足

**描述**：V2 API 可能缺少某些必要的 Item（如 Exe, Root）

**应对**：
1. 优先实现必要的 Item 扩展
2. 如果无法扩展，使用回退方案（直接读取文件）
3. 在文档中标注临时方案

### 风险 2: 性能不达预期

**描述**：V2 API 的性能可能不如预期

**应对**：
1. 进行详细的性能分析
2. 优化缓存策略
3. 如果问题严重，考虑混合方案

### 风险 3: 兼容性问题

**描述**：新实现可能与原生 pidof 行为不一致

**应对**：
1. 创建详细的对比测试
2. 逐个验证所有选项
3. 参考原生 pidof 源码

## 成功标准

1. ✅ 所有测试通过（单元测试、集成测试）
2. ✅ 与原生 pidof 行为完全一致
3. ✅ 性能提升至少 2x
4. ✅ 代码量减少至少 20%
5. ✅ 无 clippy 警告
6. ✅ 文档完整

## 下一步行动

1. 开始 Phase 0：扩展 libproc V2 API
2. 创建功能分支
3. 按照计划逐步实施

## 参考资料

- [ARCHITECTURE_V2.md](./ARCHITECTURE_V2.md) - 新架构设计
- [libproc V2 API 文档](../libproc/src/v2/README.md)
- [libproc API 使用指南](../libproc/API_GUIDE.md)