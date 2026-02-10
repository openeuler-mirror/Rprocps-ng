//! CPU 统计信息读取功能
//!
//! 提供从 /proc/stat 读取 CPU 统计信息的接口。

use crate::{Error, Result};
use std::fs;

/// CPU 时间统计数据
///
/// 包含 CPU 在各种状态下花费的时间（以时钟滴答数为单位）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CpuTime {
    /// 用户态时间（不包括 nice 时间）
    pub user: u64,
    /// 低优先级用户态时间
    pub nice: u64,
    /// 内核态时间
    pub system: u64,
    /// 空闲时间
    pub idle: u64,
    /// 等待 I/O 完成的时间
    pub iowait: u64,
    /// 处理硬件中断的时间
    pub irq: u64,
    /// 处理软件中断的时间
    pub softirq: u64,
    /// 虚拟机管理程序偷取的时间
    pub steal: u64,
    /// 运行虚拟 CPU 的时间（已包含在 user 中）
    pub guest: u64,
    /// 运行低优先级虚拟 CPU 的时间（已包含在 nice 中）
    pub guest_nice: u64,
}

impl CpuTime {
    /// 计算总 CPU 时间
    ///
    /// 返回所有时间字段的总和（不包括 guest 和 guest_nice，因为它们已包含在其他字段中）。
    pub fn total(&self) -> u64 {
        self.user
            + self.nice
            + self.system
            + self.idle
            + self.iowait
            + self.irq
            + self.softirq
            + self.steal
    }

    /// 计算非空闲时间
    ///
    /// 返回除空闲时间外的所有时间总和。
    pub fn non_idle(&self) -> u64 {
        self.user + self.nice + self.system + self.irq + self.softirq + self.steal
    }
}

/// 系统统计数据
///
/// 包含从 /proc/stat 读取的系统统计信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatData {
    /// 总 CPU 时间统计
    pub cpu: CpuTime,
    /// 自系统启动以来创建的进程数（fork 次数）
    pub processes: Option<u64>,
}

/// 读取系统统计信息
///
/// 从 /proc/stat 文件读取系统统计数据。
///
/// # 返回
///
/// 成功时返回包含 CPU 时间统计的 `StatData` 结构体。
///
/// # 错误
///
/// 当文件不存在、无法读取或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_stat;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let stat_data = read_stat()?;
/// println!("用户态时间: {}", stat_data.cpu.user);
/// println!("系统态时间: {}", stat_data.cpu.system);
/// println!("空闲时间: {}", stat_data.cpu.idle);
/// # Ok(())
/// # }
/// ```
pub fn read_stat() -> Result<StatData> {
    read_stat_from("/proc/stat")
}

/// 读取系统启动时间
///
/// 从 /proc/stat 文件读取系统启动时间戳（btime 字段）。
///
/// # 返回
///
/// 成功时返回系统启动时间的 Unix 时间戳（秒）。
///
/// # 错误
///
/// 当文件不存在、无法读取、btime 字段不存在或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_boot_time;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let boot_time = read_boot_time()?;
/// println!("系统启动时间戳: {}", boot_time);
/// # Ok(())
/// # }
/// ```
pub fn read_boot_time() -> Result<i64> {
    read_boot_time_from("/proc/stat")
}

/// 从指定路径读取统计信息（用于测试）
fn read_stat_from(path: &str) -> Result<StatData> {
    let content = fs::read_to_string(path)?;
    parse_stat(&content)
}

/// 从指定路径读取启动时间（用于测试）
fn read_boot_time_from(path: &str) -> Result<i64> {
    let content = fs::read_to_string(path)?;
    parse_boot_time(&content)
}

/// 解析 /proc/stat 文件内容
fn parse_stat(content: &str) -> Result<StatData> {
    let mut cpu = None;
    let mut processes = None;

    for line in content.lines() {
        if line.starts_with("cpu ") {
            cpu = Some(parse_cpu_line(line)?);
        } else if line.starts_with("processes ") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                processes = parts[1].parse::<u64>().ok();
            }
        }
    }

    let cpu = cpu.ok_or_else(|| Error::ParseError {
        field: "cpu".to_string(),
        message: "未找到 cpu 行".to_string(),
    })?;

    Ok(StatData { cpu, processes })
}

/// 解析 /proc/stat 文件内容获取启动时间
fn parse_boot_time(content: &str) -> Result<i64> {
    for line in content.lines() {
        if line.starts_with("btime ") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                return Err(Error::ParseError {
                    field: "btime".to_string(),
                    message: "btime 行格式不正确".to_string(),
                });
            }
            return parts[1].parse::<i64>().map_err(|e| Error::ParseError {
                field: "btime".to_string(),
                message: format!("无法解析 btime 值 '{}': {}", parts[1], e),
            });
        }
    }

    Err(Error::ParseError {
        field: "btime".to_string(),
        message: "未找到 btime 行".to_string(),
    })
}

/// 解析 CPU 行
fn parse_cpu_line(line: &str) -> Result<CpuTime> {
    let parts: Vec<&str> = line.split_whitespace().collect();

    if parts.len() < 8 {
        return Err(Error::ParseError {
            field: "cpu".to_string(),
            message: format!("期望至少 8 个字段，实际 {}", parts.len()),
        });
    }

    let parse_field = |index: usize, name: &str| -> Result<u64> {
        parts
            .get(index)
            .ok_or_else(|| Error::ParseError {
                field: name.to_string(),
                message: format!("字段 {} 不存在", name),
            })?
            .parse::<u64>()
            .map_err(|e| Error::ParseError {
                field: name.to_string(),
                message: format!("无法解析 '{}': {}", parts[index], e),
            })
    };

    Ok(CpuTime {
        user: parse_field(1, "user")?,
        nice: parse_field(2, "nice")?,
        system: parse_field(3, "system")?,
        idle: parse_field(4, "idle")?,
        iowait: parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(0),
        irq: parts.get(6).and_then(|s| s.parse().ok()).unwrap_or(0),
        softirq: parts.get(7).and_then(|s| s.parse().ok()).unwrap_or(0),
        steal: parts.get(8).and_then(|s| s.parse().ok()).unwrap_or(0),
        guest: parts.get(9).and_then(|s| s.parse().ok()).unwrap_or(0),
        guest_nice: parts.get(10).and_then(|s| s.parse().ok()).unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cpu_line_valid() {
        let line = "cpu  100 10 50 800 20 5 10 5 0 0";
        let result = parse_cpu_line(line);
        assert!(result.is_ok());

        let cpu = result.unwrap();
        assert_eq!(cpu.user, 100);
        assert_eq!(cpu.nice, 10);
        assert_eq!(cpu.system, 50);
        assert_eq!(cpu.idle, 800);
        assert_eq!(cpu.iowait, 20);
        assert_eq!(cpu.irq, 5);
        assert_eq!(cpu.softirq, 10);
        assert_eq!(cpu.steal, 5);
        assert_eq!(cpu.guest, 0);
        assert_eq!(cpu.guest_nice, 0);
    }

    #[test]
    fn test_parse_cpu_line_minimal() {
        let line = "cpu  100 10 50 800 20 5 10 5";
        let result = parse_cpu_line(line);
        assert!(result.is_ok());

        let cpu = result.unwrap();
        assert_eq!(cpu.user, 100);
        assert_eq!(cpu.steal, 5);
        assert_eq!(cpu.guest, 0);
        assert_eq!(cpu.guest_nice, 0);
    }

    #[test]
    fn test_parse_cpu_line_insufficient_fields() {
        let line = "cpu  100 10 50";
        let result = parse_cpu_line(line);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_cpu_line_invalid_number() {
        let line = "cpu  abc 10 50 800 20 5 10 5";
        let result = parse_cpu_line(line);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_stat_valid() {
        let content =
            "cpu  100 10 50 800 20 5 10 5 0 0\ncpu0 50 5 25 400 10 2 5 2 0 0\nprocesses 12345\n";
        let result = parse_stat(content);
        assert!(result.is_ok());

        let stat_data = result.unwrap();
        assert_eq!(stat_data.cpu.user, 100);
        assert_eq!(stat_data.cpu.idle, 800);
        assert_eq!(stat_data.processes, Some(12345));
    }

    #[test]
    fn test_parse_stat_without_processes() {
        let content = "cpu  100 10 50 800 20 5 10 5 0 0\ncpu0 50 5 25 400 10 2 5 2 0 0\n";
        let result = parse_stat(content);
        assert!(result.is_ok());

        let stat_data = result.unwrap();
        assert_eq!(stat_data.cpu.user, 100);
        assert_eq!(stat_data.processes, None);
    }

    #[test]
    fn test_parse_stat_no_cpu_line() {
        let content = "cpu0 50 5 25 400 10 2 5 2 0 0\n";
        let result = parse_stat(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_stat_empty() {
        let content = "";
        let result = parse_stat(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_cpu_time_total() {
        let cpu = CpuTime {
            user: 100,
            nice: 10,
            system: 50,
            idle: 800,
            iowait: 20,
            irq: 5,
            softirq: 10,
            steal: 5,
            guest: 0,
            guest_nice: 0,
        };
        assert_eq!(cpu.total(), 1000);
    }

    #[test]
    fn test_cpu_time_non_idle() {
        let cpu = CpuTime {
            user: 100,
            nice: 10,
            system: 50,
            idle: 800,
            iowait: 20,
            irq: 5,
            softirq: 10,
            steal: 5,
            guest: 0,
            guest_nice: 0,
        };
        assert_eq!(cpu.non_idle(), 180);
    }

    #[test]
    fn test_cpu_time_default() {
        let cpu = CpuTime::default();
        assert_eq!(cpu.user, 0);
        assert_eq!(cpu.total(), 0);
    }

    #[test]
    fn test_cpu_time_clone() {
        let cpu = CpuTime {
            user: 100,
            nice: 10,
            system: 50,
            idle: 800,
            iowait: 20,
            irq: 5,
            softirq: 10,
            steal: 5,
            guest: 0,
            guest_nice: 0,
        };
        let cloned = cpu.clone();
        assert_eq!(cpu, cloned);
    }

    #[test]
    fn test_stat_data_clone() {
        let stat_data = StatData {
            cpu: CpuTime::default(),
            processes: Some(12345),
        };
        let cloned = stat_data.clone();
        assert_eq!(stat_data, cloned);
    }

    #[test]
    fn test_read_stat_real() {
        let result = read_stat();
        assert!(result.is_ok());

        let stat_data = result.unwrap();
        assert!(stat_data.cpu.total() > 0);
    }

    #[test]
    fn test_parse_boot_time_valid() {
        let content = "cpu  100 10 50 800 20 5 10 5 0 0\nbtime 1704067200\nintr 12345\n";
        let result = parse_boot_time(content);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1704067200);
    }

    #[test]
    fn test_parse_boot_time_not_found() {
        let content = "cpu  100 10 50 800 20 5 10 5 0 0\nintr 12345\n";
        let result = parse_boot_time(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_boot_time_invalid_format() {
        let content = "cpu  100 10 50 800 20 5 10 5 0 0\nbtime\nintr 12345\n";
        let result = parse_boot_time(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_boot_time_invalid_number() {
        let content = "cpu  100 10 50 800 20 5 10 5 0 0\nbtime abc\nintr 12345\n";
        let result = parse_boot_time(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_read_boot_time_real() {
        let result = read_boot_time();
        assert!(result.is_ok());
        let boot_time = result.unwrap();
        assert!(boot_time > 0);
    }
}
