# uptime 重构实现计划

## 概述

本文档描述了将 uptime 从当前实现重构为新架构的详细步骤。重构将分阶段进行，确保每个阶段都可以独立测试和验证。

## 实现原则

1. **渐进式重构**：逐步替换模块，保持功能可用
2. **测试驱动**：每个模块完成后立即编写测试
3. **向后兼容**：确保输出格式与原版完全一致
4. **代码审查**：每个阶段完成后进行代码审查

## 实现阶段

### 阶段 0：准备工作（预计 1 小时）

**目标**：创建新的分支和基础结构

**任务清单**：
- [ ] 创建新分支 `refactor/uptime-new-architecture`
- [ ] 备份当前实现到 `src.backup/` 目录
- [ ] 创建新的模块文件结构
- [ ] 更新 `Cargo.toml` 依赖（如需要）

**文件操作**：
```bash
# 创建分支
git checkout -b refactor/uptime-new-architecture

# 备份当前实现
mkdir -p crates/uptime/src.backup
cp -r crates/uptime/src/* crates/uptime/src.backup/

# 创建新模块文件
touch crates/uptime/src/error.rs
touch crates/uptime/src/collector.rs
touch crates/uptime/src/formatter.rs
touch crates/uptime/src/runner.rs
# cli.rs 和 main.rs 已存在，将被重构
```

**验证标准**：
- ✅ 分支创建成功
- ✅ 备份完整
- ✅ 新文件创建成功
- ✅ 项目可以编译（即使是空模块）

---

### 阶段 1：实现错误处理模块（预计 30 分钟）

**目标**：创建统一的错误处理系统

**实现文件**：[`src/error.rs`](src/error.rs)

**实现步骤**：

1. **定义错误类型**（10分钟）
```rust
use std::fmt;
use std::io;
use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    ParseError(&'static str),
    NotFound(&'static str),
    ParseFloat(ParseFloatError),
    ParseInt(ParseIntError),
}

pub type Result<T> = std::result::Result<T, Error>;
```

2. **实现 Display trait**（10分钟）
```rust
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "I/O error: {}", e),
            Error::ParseError(field) => write!(f, "failed to parse {}", field),
            Error::NotFound(field) => write!(f, "{} not found", field),
            Error::ParseFloat(e) => write!(f, "float parse error: {}", e),
            Error::ParseInt(e) => write!(f, "int parse error: {}", e),
        }
    }
}

impl std::error::Error for Error {}
```

3. **实现 From trait**（10分钟）
```rust
impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<ParseFloatError> for Error {
    fn from(e: ParseFloatError) -> Self {
        Error::ParseFloat(e)
    }
}

impl From<ParseIntError> for Error {
    fn from(e: ParseIntError) -> Self {
        Error::ParseInt(e)
    }
}
```

**测试**：
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = Error::ParseError("uptime");
        assert_eq!(err.to_string(), "failed to parse uptime");
    }

    #[test]
    fn test_error_from_io() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let err: Error = io_err.into();
        assert!(matches!(err, Error::Io(_)));
    }
}
```

**验证标准**：
- ✅ 所有测试通过
- ✅ 代码通过 clippy 检查
- ✅ 文档注释完整

---

### 阶段 2：实现数据收集器（预计 2 小时）

**目标**：创建系统数据收集模块

**实现文件**：[`src/collector.rs`](src/collector.rs)

**实现步骤**：

1. **定义数据结构**（20分钟）
```rust
use crate::error::{Error, Result};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct SystemData {
    pub uptime_secs: f64,
    pub boot_time: u64,
    pub users: u32,
    pub load_avg: LoadAverage,
    pub current_time: i64,
}

#[derive(Debug, Clone, Copy)]
pub struct LoadAverage {
    pub one_min: f64,
    pub five_min: f64,
    pub fifteen_min: f64,
}

pub struct SystemCollector {
    container_mode: bool,
}
```

2. **实现基础方法**（30分钟）
```rust
impl SystemCollector {
    pub fn new(container_mode: bool) -> Self {
        Self { container_mode }
    }

    pub fn collect(&self) -> Result<SystemData> {
        Ok(SystemData {
            uptime_secs: self.get_uptime()?,
            boot_time: self.get_boot_time()?,
            users: self.get_users()?,
            load_avg: self.get_load_avg()?,
            current_time: self.get_current_time(),
        })
    }

    fn get_current_time(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }
}
```

3. **实现系统运行时间读取**（20分钟）
```rust
impl SystemCollector {
    fn get_system_uptime(&self) -> Result<f64> {
        let content = fs::read_to_string("/proc/uptime")?;
        let uptime = content
            .split_whitespace()
            .next()
            .ok_or(Error::ParseError("uptime"))?
            .parse::<f64>()?;
        Ok(uptime)
    }

    fn get_uptime(&self) -> Result<f64> {
        if self.container_mode {
            self.get_container_uptime()
                .or_else(|_| self.get_system_uptime())
        } else {
            self.get_system_uptime()
        }
    }
}
```

4. **实现容器支持**（30分钟）
```rust
impl SystemCollector {
    pub fn detect_container() -> bool {
        // 检查环境变量
        if std::env::var("container").is_ok() {
            return true;
        }
        
        // 检查 Docker 标识
        if fs::metadata("/.dockerenv").is_ok() {
            return true;
        }
        
        // 检查 cgroup
        if let Ok(content) = fs::read_to_string("/proc/1/cgroup") {
            if content.contains("docker") || content.contains("lxc") {
                return true;
            }
        }
        
        false
    }

    fn get_container_uptime(&self) -> Result<f64> {
        let content = fs::read_to_string("/proc/1/stat")?;
        let parts: Vec<&str> = content.split_whitespace().collect();
        
        if parts.len() <= 21 {
            return Err(Error::ParseError("container uptime"));
        }
        
        let start_time = parts[21].parse::<u64>()?;
        let hz = self.get_clock_ticks();
        let system_uptime = self.get_system_uptime()?;
        
        Ok(system_uptime - (start_time as f64 / hz as f64))
    }

    fn get_clock_ticks(&self) -> u64 {
        100  // 大多数系统使用 100 HZ
    }
}
```

5. **实现其他数据读取**（20分钟）
```rust
impl SystemCollector {
    fn get_boot_time(&self) -> Result<u64> {
        let content = fs::read_to_string("/proc/stat")?;
        
        for line in content.lines() {
            if line.starts_with("btime ") {
                if let Some(time_str) = line.split_whitespace().nth(1) {
                    return time_str.parse::<u64>()
                        .map_err(|_| Error::ParseError("boot time"));
                }
            }
        }
        
        Err(Error::NotFound("boot time"))
    }

    fn get_users(&self) -> Result<u32> {
        let utmp_paths = ["/var/run/utmp", "/run/utmp"];
        
        for path in &utmp_paths {
            if let Ok(metadata) = fs::metadata(path) {
                const UTMP_RECORD_SIZE: u64 = 384;
                let count = (metadata.len() / UTMP_RECORD_SIZE) as u32;
                return Ok(count);
            }
        }
        
        Ok(0)
    }

    fn get_load_avg(&self) -> Result<LoadAverage> {
        let content = fs::read_to_string("/proc/loadavg")?;
        let parts: Vec<&str> = content.split_whitespace().collect();
        
        if parts.len() < 3 {
            return Err(Error::ParseError("load average"));
        }
        
        Ok(LoadAverage {
            one_min: parts[0].parse()?,
            five_min: parts[1].parse()?,
            fifteen_min: parts[2].parse()?,
        })
    }
}
```

6. **添加便捷函数**（10分钟）
```rust
use crate::cli::Config;

pub fn collect(config: &Config) -> SystemData {
    let collector = SystemCollector::new(
        config.container_mode || SystemCollector::detect_container()
    );
    
    collector.collect().unwrap_or_else(|e| {
        eprintln!("uptime: error collecting system data: {}", e);
        std::process::exit(1);
    })
}
```

**测试**：
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_system_uptime() {
        let collector = SystemCollector::new(false);
        let uptime = collector.get_system_uptime();
        assert!(uptime.is_ok());
        assert!(uptime.unwrap() > 0.0);
    }

    #[test]
    fn test_get_boot_time() {
        let collector = SystemCollector::new(false);
        let boot_time = collector.get_boot_time();
        assert!(boot_time.is_ok());
        assert!(boot_time.unwrap() > 946684800); // 2000-01-01
    }

    #[test]
    fn test_get_load_avg() {
        let collector = SystemCollector::new(false);
        let load_avg = collector.get_load_avg();
        assert!(load_avg.is_ok());
    }

    #[test]
    fn test_collect() {
        let collector = SystemCollector::new(false);
        let data = collector.collect();
        assert!(data.is_ok());
    }
}
```

**验证标准**：
- ✅ 所有测试通过
- ✅ 可以正确读取系统数据
- ✅ 容器检测工作正常
- ✅ 错误处理正确

---

### 阶段 3：实现输出格式化器（预计 1.5 小时）

**目标**：创建输出格式化模块

**实现文件**：[`src/formatter.rs`](src/formatter.rs)

**实现步骤**：

1. **定义格式化器结构**（10分钟）
```rust
use crate::collector::{SystemData, LoadAverage};
use chrono::{Local, TimeZone};

pub struct OutputFormatter;
```

2. **实现默认格式**（20分钟）
```rust
impl OutputFormatter {
    pub fn format_default(data: &SystemData) -> String {
        let time = Self::format_current_time(data.current_time);
        let uptime = Self::format_uptime_compact(data.uptime_secs);
        let users = Self::format_users(data.users);
        let load = Self::format_load_avg(&data.load_avg);
        
        format!(" {} {}, {}, {}", time, uptime, users, load)
    }

    fn format_current_time(timestamp: i64) -> String {
        let datetime = Local.timestamp_opt(timestamp, 0)
            .single()
            .unwrap_or_else(|| Local::now());
        datetime.format("%H:%M:%S").to_string()
    }

    fn format_users(count: u32) -> String {
        if count == 1 {
            "1 user".to_string()
        } else {
            format!("{} users", count)
        }
    }

    fn format_load_avg(load: &LoadAverage) -> String {
        format!(
            "load average: {:.2}, {:.2}, {:.2}",
            load.one_min, load.five_min, load.fifteen_min
        )
    }
}
```

3. **实现运行时间格式化**（30分钟）
```rust
impl OutputFormatter {
    fn format_uptime_compact(uptime_secs: f64) -> String {
        let secs = uptime_secs.max(0.0) as u64;
        let days = secs / 86_400;
        let hours = (secs % 86_400) / 3_600;
        let minutes = (secs % 3_600) / 60;
        
        if days > 0 {
            let day_text = if days == 1 { "day" } else { "days" };
            format!("up {} {}, {:>2}:{:02}", days, day_text, hours, minutes)
        } else if hours > 0 {
            format!("up {:>2}:{:02}", hours, minutes)
        } else {
            format!("up {} min", minutes)
        }
    }

    fn format_uptime_pretty(uptime_secs: f64) -> String {
        let secs = uptime_secs.max(0.0) as u64;
        let days = secs / 86_400;
        let hours = (secs % 86_400) / 3_600;
        let minutes = (secs % 3_600) / 60;
        
        let mut parts = Vec::new();
        
        if days > 0 {
            let text = if days == 1 { "day" } else { "days" };
            parts.push(format!("{} {}", days, text));
        }
        
        if hours > 0 {
            let text = if hours == 1 { "hour" } else { "hours" };
            parts.push(format!("{} {}", hours, text));
        }
        
        if minutes > 0 {
            let text = if minutes == 1 { "minute" } else { "minutes" };
            parts.push(format!("{} {}", minutes, text));
        }
        
        if parts.is_empty() {
            "up less than a minute".to_string()
        } else {
            format!("up {}", parts.join(", "))
        }
    }
}
```

4. **实现其他格式**（30分钟）
```rust
impl OutputFormatter {
    pub fn format_pretty(data: &SystemData) -> String {
        Self::format_uptime_pretty(data.uptime_secs)
    }

    pub fn format_since(data: &SystemData) -> String {
        Self::format_timestamp(data.boot_time)
    }

    pub fn format_raw(data: &SystemData) -> String {
        format!(
            "{} {:.6} {} {:.2} {:.2} {:.2}",
            data.current_time,
            data.uptime_secs,
            data.users,
            data.load_avg.one_min,
            data.load_avg.five_min,
            data.load_avg.fifteen_min
        )
    }

    fn format_timestamp(timestamp: u64) -> String {
        let datetime = Local.timestamp_opt(timestamp as i64, 0)
            .single()
            .unwrap_or_else(|| Local::now());
        datetime.format("%Y-%m-%d %H:%M:%S").to_string()
    }
}
```

5. **添加便捷函数**（10分钟）
```rust
pub fn format_default(data: &SystemData) -> String {
    OutputFormatter::format_default(data)
}

pub fn format_pretty(data: &SystemData) -> String {
    OutputFormatter::format_pretty(data)
}

pub fn format_since(data: &SystemData) -> String {
    OutputFormatter::format_since(data)
}

pub fn format_raw(data: &SystemData) -> String {
    OutputFormatter::format_raw(data)
}
```

**测试**：
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_uptime_compact() {
        assert_eq!(
            OutputFormatter::format_uptime_compact(0.0),
            "up 0 min"
        );
        assert_eq!(
            OutputFormatter::format_uptime_compact(3600.0),
            "up  1:00"
        );
        assert_eq!(
            OutputFormatter::format_uptime_compact(90061.0),
            "up 1 day,  1:01"
        );
    }

    #[test]
    fn test_format_uptime_pretty() {
        assert_eq!(
            OutputFormatter::format_uptime_pretty(0.0),
            "up less than a minute"
        );
        assert_eq!(
            OutputFormatter::format_uptime_pretty(3600.0),
            "up 1 hour"
        );
        assert_eq!(
            OutputFormatter::format_uptime_pretty(90061.0),
            "up 1 day, 1 hour, 1 minute"
        );
    }

    #[test]
    fn test_format_users() {
        assert_eq!(OutputFormatter::format_users(0), "0 users");
        assert_eq!(OutputFormatter::format_users(1), "1 user");
        assert_eq!(OutputFormatter::format_users(5), "5 users");
    }
}
```

**验证标准**：
- ✅ 所有测试通过
- ✅ 输出格式与原版一致
- ✅ 单复数处理正确

---

### 阶段 4：重构 CLI 模块（预计 1 小时）

**目标**：重构命令行解析模块

**实现文件**：[`src/cli.rs`](src/cli.rs)

**实现步骤**：

1. **定义新的数据结构**（15分钟）
```rust
use clap::Parser;

#[derive(Debug, Clone)]
pub struct Config {
    pub output_mode: OutputMode,
    pub container_mode: bool,
    pub help: bool,
    pub version: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Default,
    Pretty,
    Since,
    Raw,
}

#[derive(Clone, Debug, Parser)]
#[command(name = "uptime", disable_help_flag = true, disable_version_flag = true)]
struct Cli {
    #[arg(short = 'h', long = "help")]
    help: bool,

    #[arg(short = 'c', long = "container")]
    container: bool,

    #[arg(short = 'p', long = "pretty")]
    pretty: bool,

    #[arg(short = 'r', long = "raw")]
    raw: bool,

    #[arg(short = 's', long = "since")]
    since: bool,

    #[arg(short = 'V', long = "version")]
    version: bool,
}
```

2. **实现模式选择逻辑**（15分钟）
```rust
impl OutputMode {
    fn from_cli(cli: &Cli) -> Self {
        if cli.raw {
            OutputMode::Raw
        } else if cli.since {
            OutputMode::Since
        } else if cli.pretty {
            OutputMode::Pretty
        } else {
            OutputMode::Default
        }
    }
}
```

3. **实现解析函数**（15分钟）
```rust
pub fn parse() -> Config {
    if let Err(err) = validate_args() {
        if err.starts_with("invalid option -- ") {
            println!("uptime: {}", err);
        }
        print_help();
        std::process::exit(1);
    }
    
    let cli = Cli::parse();
    
    Config {
        output_mode: OutputMode::from_cli(&cli),
        container_mode: cli.container,
        help: cli.help,
        version: cli.version,
    }
}

fn validate_args() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    
    for arg in args.iter().skip(1) {
        if arg.is_empty() {
            return Err("Empty argument".to_string());
        }
        
        if let Some(long_opt) = arg.strip_prefix("--") {
            if !matches!(
                long_opt,
                "help" | "version" | "container" | "pretty" | "raw" | "since"
            ) {
                return Err(format!("unrecognized option '{}'", arg));
            }
        } else if let Some(short_opts) = arg.strip_prefix('-') {
            if short_opts.is_empty() {
                return Err("Invalid option '-'".to_string());
            }
            
            for ch in short_opts.chars() {
                if !matches!(ch, 'h' | 'V' | 'c' | 'p' | 'r' | 's') {
                    return Err(format!("invalid option -- '{}'", ch));
                }
            }
        } else {
            return Err(format!("unexpected argument: {}", arg));
        }
    }
    
    Ok(())
}
```

4. **保留帮助和版本函数**（15分钟）
```rust
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" uptime [options]");
    println!();
    println!("Options:");
    println!(" -c, --container show container uptime");
    println!(" -p, --pretty   show uptime in pretty format");
    println!(" -r, --raw      show uptime values in raw format");
    println!(" -s, --since    system up since");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see uptime(1).");
}

pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}
```

**测试**：
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_mode_priority() {
        let cli = Cli {
            help: false,
            container: false,
            pretty: true,
            raw: true,
            since: true,
            version: false,
        };
        assert_eq!(OutputMode::from_cli(&cli), OutputMode::Raw);
    }

    #[test]
    fn test_config_creation() {
        let cli = Cli {
            help: false,
            container: true,
            pretty: true,
            raw: false,
            since: false,
            version: false,
        };
        let config = Config {
            output_mode: OutputMode::from_cli(&cli),
            container_mode: cli.container,
            help: cli.help,
            version: cli.version,
        };
        assert_eq!(config.output_mode, OutputMode::Pretty);
        assert!(config.container_mode);
    }
}
```

**验证标准**：
- ✅ 所有测试通过
- ✅ 参数解析正确
- ✅ 优先级规则正确

---

### 阶段 5：实现执行控制器（预计 45 分钟）

**目标**：创建执行控制器模块

**实现文件**：[`src/runner.rs`](src/runner.rs)

**实现步骤**：

1. **实现主执行函数**（15分钟）
```rust
use crate::cli::{Config, OutputMode};
use crate::collector;
use crate::formatter;

pub fn run(config: &Config) {
    match config.output_mode {
        OutputMode::Default => run_default(config),
        OutputMode::Pretty => run_pretty(config),
        OutputMode::Since => run_since(config),
        OutputMode::Raw => run_raw(config),
    }
}
```

2. **实现各模式执行函数**（30分钟）
```rust
fn run_default(config: &Config) {
    let data = collector::collect(config);
    let output = formatter::format_default(&data);
    println!("{}", output);
}

fn run_pretty(config: &Config) {
    let data = collector::collect(config);
    let output = formatter::format_pretty(&data);
    println!("{}", output);
}

fn run_since(config: &Config) {
    let data = collector::collect(config);
    let output = formatter::format_since(&data);
    println!("{}", output);
}

fn run_raw(config: &Config) {
    let data = collector::collect(config);
    let output = formatter::format_raw(&data);
    println!("{}", output);
}
```

**测试**：
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::OutputMode;

    #[test]
    fn test_run_default() {
        let config = Config {
            output_mode: OutputMode::Default,
            container_mode: false,
            help: false,
            version: false,
        };
        // 这个测试会产生输出，但不应该 panic
        run(&config);
    }

    #[test]
    fn test_run_all_modes() {
        let modes = vec![
            OutputMode::Default,
            OutputMode::Pretty,
            OutputMode::Since,
            OutputMode::Raw,
        ];
        
        for mode in modes {
            let config = Config {
                output_mode: mode,
                container_mode: false,
                help: false,
                version: false,
            };
            run(&config);
        }
    }
}
```

**验证标准**：
- ✅ 所有测试通过
- ✅ 各模式正确执行
- ✅ 输出正确

---

### 阶段 6：重构 main.rs（预计 30 分钟）

**目标**：更新程序入口

**实现文件**：[`src/main.rs`](src/main.rs)

**实现步骤**：

1. **更新模块声明**（10分钟）
```rust
mod cli;
mod collector;
mod error;
mod formatter;
mod runner;

fn main() {
    let config = cli::parse();
    
    if config.help {
        cli::print_help();
        return;
    }
    
    if config.version {
        cli::print_version();
        return;
    }
    
    runner::run(&config);
}
```

2. **删除旧模块**（10分钟）
```rust
// 删除或注释掉旧的模块声明
// mod app;
// mod data;
// mod output;
// mod time;
```

3. **验证编译**（10分钟）
```bash
cargo build --package uptime
cargo test --package uptime
```

**验证标准**：
- ✅ 编译成功
- ✅ 所有测试通过
- ✅ 功能正常

---

### 阶段 7：集成测试（预计 1 小时）

**目标**：编写和运行集成测试

**实现文件**：[`tests/integration_test.rs`](tests/integration_test.rs)

**实现步骤**：

1. **测试默认输出**（15分钟）
```rust
use std::process::Command;

#[test]
fn test_default_output() {
    let output = Command::new("cargo")
        .args(&["run", "--package", "uptime", "--"])
        .output()
        .expect("failed to execute uptime");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("up"));
    assert!(stdout.contains("user"));
    assert!(stdout.contains("load average"));
}
```

2. **测试各种选项**（30分钟）
```rust
#[test]
fn test_pretty_output() {
    let output = Command::new("cargo")
        .args(&["run", "--package", "uptime", "--", "-p"])
        .output()
        .expect("failed to execute uptime");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("up"));
}

#[test]
fn test_since_output() {
    let output =
    Command::new("cargo")
        .args(&["run", "--package", "uptime", "--", "-s"])
        .output()
        .expect("failed to execute uptime");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // 应该是日期时间格式
    assert!(stdout.contains("-"));
    assert!(stdout.contains(":"));
}

#[test]
fn test_raw_output() {
    let output = Command::new("cargo")
        .args(&["run", "--package", "uptime", "--", "-r"])
        .output()
        .expect("failed to execute uptime");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parts: Vec<&str> = stdout.trim().split_whitespace().collect();
    assert_eq!(parts.len(), 6); // epoch uptime users load1 load5 load15
}

#[test]
fn test_help_option() {
    let output = Command::new("cargo")
        .args(&["run", "--package", "uptime", "--", "-h"])
        .output()
        .expect("failed to execute uptime");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("Options:"));
}

#[test]
fn test_version_option() {
    let output = Command::new("cargo")
        .args(&["run", "--package", "uptime", "--", "-V"])
        .output()
        .expect("failed to execute uptime");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("uptime"));
}
```

3. **对比测试**（15分钟）
```rust
#[test]
#[ignore] // 需要系统 uptime 命令
fn test_compare_with_system() {
    let system_output = Command::new("uptime")
        .output()
        .expect("failed to execute system uptime");
    
    let our_output = Command::new("cargo")
        .args(&["run", "--package", "uptime", "--"])
        .output()
        .expect("failed to execute our uptime");
    
    assert!(system_output.status.success());
    assert!(our_output.status.success());
    
    // 输出格式应该相似（时间会略有不同）
    let system_str = String::from_utf8_lossy(&system_output.stdout);
    let our_str = String::from_utf8_lossy(&our_output.stdout);
    
    assert!(system_str.contains("up"));
    assert!(our_str.contains("up"));
}
```

**验证标准**：
- ✅ 所有集成测试通过
- ✅ 与系统 uptime 输出格式一致
- ✅ 所有选项工作正常

---

### 阶段 8：清理和文档（预计 1 小时）

**目标**：清理代码，完善文档

**任务清单**：

1. **删除旧代码**（15分钟）
```bash
# 删除备份目录（确认新实现工作正常后）
rm -rf crates/uptime/src.backup/

# 删除不再使用的文件
rm -f crates/uptime/src/app.rs
rm -f crates/uptime/src/data.rs
rm -f crates/uptime/src/output.rs
rm -f crates/uptime/src/time.rs
```

2. **添加模块文档**（20分钟）
```rust
// 在每个模块顶部添加文档注释
//! # Error Handling Module
//!
//! This module provides unified error handling for the uptime command.
//!
//! ## Example
//!
//! ```rust
//! use uptime::error::{Error, Result};
//!
//! fn read_data() -> Result<String> {
//!     // ...
//! }
//! ```
```

3. **运行代码质量检查**（15分钟）
```bash
# 格式化代码
cargo fmt --package uptime

# 运行 clippy
cargo clippy --package uptime -- -D warnings

# 运行所有测试
cargo test --package uptime

# 检查文档
cargo doc --package uptime --no-deps
```

4. **更新 README**（10分钟）
```markdown
# uptime

显示系统运行时间、用户数和负载信息。

## 特性

- 完全兼容 procps-ng uptime
- 支持多种输出格式
- 支持容器环境
- 高性能实现

## 使用方法

```bash
# 默认输出
uptime

# 友好格式
uptime -p

# 启动时间
uptime -s

# 原始数据
uptime -r

# 容器模式
uptime -c
```

## 架构

参见 [ARCHITECTURE.md](ARCHITECTURE.md)

## 实现计划

参见 [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md)
```

**验证标准**：
- ✅ 代码格式化完成
- ✅ 无 clippy 警告
- ✅ 所有测试通过
- ✅ 文档完整

---

## 时间估算

| 阶段 | 任务 | 预计时间 | 累计时间 |
|------|------|----------|----------|
| 0 | 准备工作 | 1 小时 | 1 小时 |
| 1 | 错误处理模块 | 0.5 小时 | 1.5 小时 |
| 2 | 数据收集器 | 2 小时 | 3.5 小时 |
| 3 | 输出格式化器 | 1.5 小时 | 5 小时 |
| 4 | CLI 模块重构 | 1 小时 | 6 小时 |
| 5 | 执行控制器 | 0.75 小时 | 6.75 小时 |
| 6 | main.rs 重构 | 0.5 小时 | 7.25 小时 |
| 7 | 集成测试 | 1 小时 | 8.25 小时 |
| 8 | 清理和文档 | 1 小时 | 9.25 小时 |

**总计**：约 9-10 小时

## 风险和缓解措施

### 风险 1：容器检测不准确
**影响**：中等  
**概率**：低  
**缓解措施**：
- 参考 procps-ng 的实现
- 在多种容器环境中测试
- 提供降级机制

### 风险 2：输出格式不一致
**影响**：高  
**概率**：中  
**缓解措施**：
- 编写详细的对比测试
- 逐字符比较输出
- 参考原版实现

### 风险 3：性能下降
**影响**：低  
**概率**：低  
**缓解措施**：
- 编写性能基准测试
- 优化热点代码
- 使用 profiler 分析

### 风险 4：测试覆盖不足
**影响**：中  
**概率**：中  
**缓解措施**：
- 每个模块都有单元测试
- 编写集成测试
- 使用 coverage 工具检查

## 验收标准

### 功能验收
- ✅ 所有命令行选项工作正常
- ✅ 输出格式与 procps-ng 一致
- ✅ 容器检测正确
- ✅ 错误处理正确

### 性能验收
- ✅ 执行时间 < 1ms
- ✅ 内存使用 < 5MB
- ✅ 无内存泄漏

### 代码质量验收
- ✅ 所有测试通过（单元测试 + 集成测试）
- ✅ 代码覆盖率 > 80%
- ✅ 无 clippy 警告
- ✅ 文档完整

### 兼容性验收
- ✅ 与系统 uptime 输出一致
- ✅ 支持所有原版选项
- ✅ 错误消息一致

## 回滚计划

如果重构失败，可以快速回滚：

```bash
# 1. 切换回主分支
git checkout main

# 2. 或者从备份恢复
cp -r crates/uptime/src.backup/* crates/uptime/src/

# 3. 重新编译
cargo build --package uptime
```

## 后续优化

重构完成后的优化方向：

1. **性能优化**
   - 添加性能基准测试
   - 优化字符串分配
   - 缓存容器检测结果

2. **功能扩展**
   - 支持 JSON 输出格式
   - 支持自定义格式字符串
   - 增强容器支持

3. **代码质量**
   - 提高测试覆盖率到 90%+
   - 添加更多边界测试
   - 改进错误消息

4. **文档完善**
   - 添加更多使用示例
   - 编写开发者指南
   - 创建贡献指南

## 检查清单

### 开始前
- [ ] 创建新分支
- [ ] 备份当前代码
- [ ] 阅读架构文档
- [ ] 准备测试环境

### 实现过程
- [ ] 阶段 0：准备工作
- [ ] 阶段 1：错误处理模块
- [ ] 阶段 2：数据收集器
- [ ] 阶段 3：输出格式化器
- [ ] 阶段 4：CLI 模块重构
- [ ] 阶段 5：执行控制器
- [ ] 阶段 6：main.rs 重构
- [ ] 阶段 7：集成测试
- [ ] 阶段 8：清理和文档

### 完成后
- [ ] 所有测试通过
- [ ] 代码审查完成
- [ ] 文档更新完成
- [ ] 性能验证通过
- [ ] 合并到主分支

## 参考资料

- [ARCHITECTURE.md](ARCHITECTURE.md) - 架构设计文档
- [procps-ng 源码](https://gitlab.com/procps-ng/procps)
- [Rust 最佳实践](https://rust-lang.github.io/api-guidelines/)
- [/proc 文件系统文档](https://man7.org/linux/man-pages/man5/proc.5.html)

---

**文档版本**: 1.0  
**创建日期**: 2025-11-22  
**预计完成时间**: 9-10 小时  
**状态**: 📋 待实施