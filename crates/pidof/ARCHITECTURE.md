# pidof 架构设计文档

## 概述

pidof 是一个用于查找正在运行的程序的进程ID（PID）的工具。本实现完全对齐 procps-ng 4.0.5 的 pidof 行为。

## 命令规格（基于 procps-ng 4.0.5）

### 基本用法
```bash
pidof [options] program [program...]
```

### 支持的选项

| 选项 | 长选项 | 描述 |
|------|--------|------|
| `-s` | `--single-shot` | 只返回一个PID（第一个找到的） |
| `-c` | `--check-root` | 只返回与pidof相同根目录的进程 |
| `-q` | `--quiet` | 安静模式，不输出，只返回退出码 |
| `-w` | `--with-workers` | 显示工作线程的PID |
| `-x` | `--scripts` | 同时返回运行指定脚本的shell的PID |
| `-o` | `--omit-pid` | 忽略指定的PID（可多次使用） |
| `-S` | `--separator` | 使用指定的分隔符（默认空格） |
| `-h` | `--help` | 显示帮助信息 |
| `-V` | `--version` | 显示版本信息 |

### 退出码
- `0`: 找到至少一个匹配的进程
- `1`: 没有找到匹配的进程
- `2`: 语法错误或无效选项

### 行为特性

1. **进程名匹配**：
   - 匹配 `/proc/[pid]/comm` 或 `/proc/[pid]/stat` 中的进程名
   - 支持完整路径匹配（通过 `/proc/[pid]/exe`）
   - 支持basename匹配

2. **脚本匹配（-x选项）**：
   - 读取 `/proc/[pid]/cmdline`
   - 如果第一个参数是解释器（如 /bin/bash），检查第二个参数是否匹配脚本名

3. **输出格式**：
   - 默认：空格分隔的PID列表，以换行符结尾
   - `-S` 选项：使用指定分隔符
   - `-q` 选项：不输出任何内容

4. **PID忽略（-o选项）**：
   - 支持 `-o pid1,pid2,pid3` 格式
   - 支持 `-o pid1 -o pid2` 格式
   - 支持特殊值 `%PPID`（忽略父进程）

## 模块架构

```
crates/pidof/
├── Cargo.toml
├── ARCHITECTURE.md (本文件)
├── src/
│   ├── main.rs          # 程序入口
│   ├── cli.rs           # 命令行参数解析
│   ├── finder.rs        # 进程查找核心逻辑
│   ├── matcher.rs       # 进程名匹配逻辑
│   ├── filter.rs        # 进程过滤（-o, -c等）
│   ├── output.rs        # 输出格式化
│   └── types.rs         # 共享类型定义
└── tests/
    └── integration_test.rs
```

## 模块详细设计

### 1. main.rs - 程序入口
```rust
//! pidof 程序入口
//! 
//! 职责：
//! - 初始化 libproc
//! - 调用 CLI 解析
//! - 执行查找逻辑
//! - 处理退出码

mod cli;
mod finder;
mod matcher;
mod filter;
mod output;
mod types;

fn main() {
    libproc::init();
    
    let config = cli::parse();
    
    if config.help {
        cli::print_help();
        std::process::exit(0);
    }
    
    if config.version {
        cli::print_version();
        std::process::exit(0);
    }
    
    let exit_code = finder::run(&config);
    std::process::exit(exit_code);
}
```

### 2. types.rs - 共享类型定义
```rust
//! 共享类型定义

use std::collections::HashSet;

/// pidof 配置
#[derive(Debug, Clone)]
pub struct Config {
    /// 要查找的程序名列表
    pub programs: Vec<String>,
    
    /// 只返回一个PID
    pub single_shot: bool,
    
    /// 只返回与pidof相同根目录的进程
    pub check_root: bool,
    
    /// 安静模式
    pub quiet: bool,
    
    /// 显示工作线程
    pub with_workers: bool,
    
    /// 匹配脚本
    pub scripts: bool,
    
    /// 要忽略的PID集合
    pub omit_pids: HashSet<i32>,
    
    /// 输出分隔符
    pub separator: String,
    
    /// 显示帮助
    pub help: bool,
    
    /// 显示版本
    pub version: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            programs: Vec::new(),
            single_shot: false,
            check_root: false,
            quiet: false,
            with_workers: false,
            scripts: false,
            omit_pids: HashSet::new(),
            separator: " ".to_string(),
            help: false,
            version: false,
        }
    }
}

/// 进程信息
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: i32,
    pub comm: String,
    pub exe: Option<String>,
    pub cmdline: Vec<String>,
    pub root: Option<String>,
}
```

### 3. cli.rs - 命令行参数解析
```rust
//! 命令行参数解析
//! 
//! 完全对齐 procps-ng 4.0.5 的 pidof 参数解析行为

use crate::types::Config;
use std::collections::HashSet;

/// 解析命令行参数
pub fn parse() -> Config {
    let mut config = Config::default();
    let mut args = std::env::args().skip(1);
    
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-s" | "--single-shot" => config.single_shot = true,
            "-c" | "--check-root" => config.check_root = true,
            "-q" | "--quiet" => config.quiet = true,
            "-w" | "--with-workers" => config.with_workers = true,
            "-x" | "--scripts" => config.scripts = true,
            "-h" | "--help" => {
                config.help = true;
                return config;
            }
            "-V" | "--version" => {
                config.version = true;
                return config;
            }
            "-o" | "--omit-pid" => {
                if let Some(pids_str) = args.next() {
                    parse_omit_pids(&mut config, &pids_str);
                } else {
                    eprintln!("pidof: option requires an argument -- 'o'");
                    print_usage_stderr();
                    std::process::exit(2);
                }
            }
            "-S" | "--separator" => {
                if let Some(sep) = args.next() {
                    config.separator = sep;
                } else {
                    eprintln!("pidof: option requires an argument -- 'S'");
                    print_usage_stderr();
                    std::process::exit(2);
                }
            }
            s if s.starts_with('-') => {
                eprintln!("pidof: invalid option -- '{}'", s.trim_start_matches('-'));
                print_usage_stderr();
                std::process::exit(2);
            }
            program => {
                config.programs.push(program.to_string());
            }
        }
    }
    
    if config.programs.is_empty() {
        print_usage_stderr();
        std::process::exit(2);
    }
    
    config
}

/// 解析要忽略的PID
fn parse_omit_pids(config: &mut Config, pids_str: &str) {
    for pid_part in pids_str.split(',') {
        let pid_part = pid_part.trim();
        if pid_part == "%PPID" {
            // 获取父进程PID
            config.omit_pids.insert(std::os::unix::process::parent_id() as i32);
        } else if let Ok(pid) = pid_part.parse::<i32>() {
            config.omit_pids.insert(pid);
        }
    }
}

/// 打印帮助信息
pub fn print_help() {
    println!("Usage: pidof [options] program [program...]");
    println!();
    println!("Options:");
    println!("  -s, --single-shot      return only one PID");
    println!("  -c, --check-root       omit processes with different root");
    println!("  -q, --quiet            quiet mode, only set the exit code");
    println!("  -w, --with-workers     show kernel workers too");
    println!("  -x, --scripts          return PIDs of shells running scripts");
    println!("  -o, --omit-pid <PID>   omit processes with PID");
    println!("  -S, --separator <SEP>  use SEP as separator (default: space)");
    println!("  -h, --help             display this help and exit");
    println!("  -V, --version          output version information and exit");
}

/// 打印使用说明到stderr
fn print_usage_stderr() {
    eprintln!("Usage: pidof [options] program [program...]");
}

/// 打印版本信息
pub fn print_version() {
    println!("pidof from procps-ng 4.0.5");
}
```

### 4. finder.rs - 进程查找核心逻辑
```rust
//! 进程查找核心逻辑

use crate::types::{Config, ProcessInfo};
use crate::matcher;
use crate::filter;
use crate::output;
use std::fs;

/// 执行进程查找
pub fn run(config: &Config) -> i32 {
    let mut all_pids = Vec::new();
    
    // 遍历所有程序名
    for program in &config.programs {
        let pids = find_pids_for_program(program, config);
        all_pids.extend(pids);
        
        // 如果是 single-shot 模式且已找到PID，立即返回
        if config.single_shot && !all_pids.is_empty() {
            break;
        }
    }
    
    // 应用过滤器
    let filtered_pids = filter::apply_filters(&all_pids, config);
    
    // 输出结果
    if !filtered_pids.is_empty() {
        output::print_pids(&filtered_pids, config);
        0
    } else {
        1
    }
}

/// 查找匹配指定程序的所有PID
fn find_pids_for_program(program: &str, config: &Config) -> Vec<i32> {
    let mut pids = Vec::new();
    
    // 读取 /proc 目录
    let proc_dir = match fs::read_dir("/proc") {
        Ok(dir) => dir,
        Err(_) => return pids,
    };
    
    for entry in proc_dir.flatten() {
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        
        // 只处理数字目录（PID）
        if let Ok(pid) = name_str.parse::<i32>() {
            if let Some(proc_info) = read_process_info(pid) {
                if matcher::matches(program, &proc_info, config) {
                    pids.push(pid);
                    
                    // single-shot 模式
                    if config.single_shot {
                        break;
                    }
                }
            }
        }
    }
    
    pids
}

/// 读取进程信息
fn read_process_info(pid: i32) -> Option<ProcessInfo> {
    let comm = read_comm(pid)?;
    let exe = read_exe(pid);
    let cmdline = read_cmdline(pid);
    let root = read_root(pid);
    
    Some(ProcessInfo {
        pid,
        comm,
        exe,
        cmdline,
        root,
    })
}

/// 读取 /proc/[pid]/comm
fn read_comm(pid: i32) -> Option<String> {
    fs::read_to_string(format!("/proc/{}/comm", pid))
        .ok()
        .map(|s| s.trim().to_string())
}

/// 读取 /proc/[pid]/exe
fn read_exe(pid: i32) -> Option<String> {
    fs::read_link(format!("/proc/{}/exe", pid))
        .ok()
        .and_then(|p| p.to_str().map(String::from))
}

/// 读取 /proc/[pid]/cmdline
fn read_cmdline(pid: i32) -> Vec<String> {
    fs::read(format!("/proc/{}/cmdline", pid))
        .ok()
        .map(|bytes| {
            bytes
                .split(|&b| b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s).to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// 读取 /proc/[pid]/root
fn read_root(pid: i32) -> Option<String> {
    fs::read_link(format!("/proc/{}/root", pid))
        .ok()
        .and_then(|p| p.to_str().map(String::from))
}
```

### 5. matcher.rs - 进程名匹配逻辑
```rust
//! 进程名匹配逻辑

use crate::types::{Config, ProcessInfo};
use std::path::Path;

/// 判断进程是否匹配指定的程序名
pub fn matches(program: &str, proc_info: &ProcessInfo, config: &Config) -> bool {
    // 1. 匹配 comm
    if matches_comm(program, &proc_info.comm) {
        return true;
    }
    
    // 2. 匹配 exe
    if let Some(ref exe) = proc_info.exe {
        if matches_exe(program, exe) {
            return true;
        }
    }
    
    // 3. 如果启用了 -x 选项，匹配脚本
    if config.scripts {
        if matches_script(program, &proc_info.cmdline) {
            return true;
        }
    }
    
    false
}

/// 匹配 comm 字段
fn matches_comm(program: &str, comm: &str) -> bool {
    // 精确匹配
    if program == comm {
        return true;
    }
    
    // basename 匹配
    if let Some(basename) = Path::new(program).file_name() {
        if basename.to_string_lossy() == comm {
            return true;
        }
    }
    
    false
}

/// 匹配 exe 字段
fn matches_exe(program: &str, exe: &str) -> bool {
    // 完整路径匹配
    if program == exe {
        return true;
    }
    
    // basename 匹配
    if let Some(exe_basename) = Path::new(exe).file_name() {
        if let Some(prog_basename) = Path::new(program).file_name() {
            if exe_basename == prog_basename {
                return true;
            }
        }
        
        // 程序名直接匹配 exe 的 basename
        if exe_basename.to_string_lossy() == program {
            return true;
        }
    }
    
    false
}

/// 匹配脚本（-x 选项）
fn matches_script(program: &str, cmdline: &[String]) -> bool {
    if cmdline.len() < 2 {
        return false;
    }
    
    // 检查第一个参数是否是解释器
    let interpreter = &cmdline[0];
    if !is_interpreter(interpreter) {
        return false;
    }
    
    // 检查第二个参数（脚本路径）是否匹配
    let script_path = &cmdline[1];
    
    // 完整路径匹配
    if program == script_path {
        return true;
    }
    
    // basename 匹配
    if let Some(script_basename) = Path::new(script_path).file_name() {
        if let Some(prog_basename) = Path::new(program).file_name() {
            if script_basename == prog_basename {
                return true;
            }
        }
        
        if script_basename.to_string_lossy() == program {
            return true;
        }
    }
    
    false
}

/// 判断是否是解释器
fn is_interpreter(path: &str) -> bool {
    let interpreters = [
        "sh", "bash", "dash", "zsh", "ksh", "csh", "tcsh",
        "python", "python2", "python3",
        "perl", "ruby", "node", "php",
    ];
    
    if let Some(basename) = Path::new(path).file_name() {
        let basename_str = basename.to_string_lossy();
        return interpreters.iter().any(|&interp| basename_str == interp);
    }
    
    false
}
```

### 6. filter.rs - 进程过滤
```rust
//! 进程过滤逻辑

use crate::types::Config;
use std::fs;

/// 应用所有过滤器
pub fn apply_filters(pids: &[i32], config: &Config) -> Vec<i32> {
    let mut filtered = pids.to_vec();
    
    // 过滤要忽略的PID
    if !config.omit_pids.is_empty() {
        filtered.retain(|pid| !config.omit_pids.contains(pid));
    }
    
    // 过滤不同根目录的进程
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
    
    // single-shot 模式：只保留第一个
    if config.single_shot && !filtered.is_empty() {
        filtered.truncate(1);
    }
    
    filtered
}

/// 读取当前进程的根目录
fn read_self_root() -> Option<String> {
    fs::read_link("/proc/self/root")
        .ok()
        .and_then(|p| p.to_str().map(String::from))
}

/// 读取指定进程的根目录
fn read_process_root(pid: i32) -> Option<String> {
    fs::read_link(format!("/proc/{}/root", pid))
        .ok()
        .and_then(|p| p.to_str().map(String::from))
}
```

### 7. output.rs - 输出格式化
```rust
//! 输出格式化

use crate::types::Config;

/// 打印PID列表
pub fn print_pids(pids: &[i32], config: &Config) {
    if config.quiet {
        return;
    }
    
    let output = pids
        .iter()
        .map(|pid| pid.to_string())
        .collect::<Vec<_>>()
        .join(&config.separator);
    
    println!("{}", output);
}
```

## 测试策略

### 单元测试
- `matcher.rs`: 测试各种匹配场景
- `filter.rs`: 测试过滤逻辑
- `cli.rs`: 测试参数解析

### 集成测试
1. 基本功能测试
   - 查找存在的进程
   - 查找不存在的进程
   - 多个程序名查找

2. 选项测试
   - `-s`: single-shot模式
   - `-c`: check-root模式
   - `-q`: quiet模式
   - `-x`: scripts模式
   - `-o`: omit-pid
   - `-S`: separator

3. 边界测试
   - 无效选项
   - 缺少参数
   - 特殊字符处理

4. 与原生pidof对比测试
   - 创建 `scripts/pidof.sh` 对比脚本

## 依赖项

```toml
[dependencies]
libproc = { path = "../libproc" }
```

## 实现优先级

1. **Phase 1**: 基础架构
   - 创建模块结构
   - 实现基本的进程查找
   - 实现简单的名称匹配

2. **Phase 2**: 核心功能
   - 实现所有CLI选项
   - 实现完整的匹配逻辑
   - 实现过滤器

3. **Phase 3**: 测试与优化
   - 编写单元测试
   - 编写集成测试
   - 性能优化
   - 与原生pidof对比验证

## 注意事项

1. **权限处理**: 某些 `/proc/[pid]` 目录可能无法访问，需要优雅处理
2. **性能**: 遍历 `/proc` 可能较慢，考虑优化策略
3. **边界情况**: 
   - 僵尸进程
   - 内核线程
   - 进程名包含特殊字符
4. **兼容性**: 完全对齐 procps-ng 4.0.5 的行为和输出格式