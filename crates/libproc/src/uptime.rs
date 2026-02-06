//! 系统运行时间读取功能
//!
//! 提供从 /proc/uptime 读取系统运行时间的接口。

use crate::{Error, Result};
use std::fs;
use std::time::Duration;

/// 系统运行时间数据
///
/// 包含系统运行时间和空闲时间。
#[derive(Debug, Clone, PartialEq)]
pub struct UptimeData {
    /// 系统运行时间
    pub uptime: Duration,
    /// 系统空闲时间（所有 CPU 核心的累计空闲时间）
    pub idle: Duration,
}

/// 读取系统运行时间
///
/// 从 /proc/uptime 文件读取系统运行时间数据。
///
/// # 返回
///
/// 成功时返回包含系统运行时间和空闲时间的 `UptimeData` 结构体。
///
/// # 错误
///
/// 当文件不存在、无法读取或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_uptime;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let uptime_data = read_uptime()?;
/// println!("系统运行时间: {:?}", uptime_data.uptime);
/// println!("系统空闲时间: {:?}", uptime_data.idle);
/// # Ok(())
/// # }
/// ```
pub fn read_uptime() -> Result<UptimeData> {
    read_uptime_from("/proc/uptime")
}

/// 从指定路径读取运行时间（用于测试）
fn read_uptime_from(path: &str) -> Result<UptimeData> {
    let content = fs::read_to_string(path)?;
    parse_uptime(&content)
}

/// 解析 /proc/uptime 文件内容
fn parse_uptime(content: &str) -> Result<UptimeData> {
    let parts: Vec<&str> = content.split_whitespace().collect();

    if parts.len() < 2 {
        return Err(Error::ParseError {
            field: "uptime".to_string(),
            message: format!("期望至少 2 个字段，实际 {}", parts.len()),
        });
    }

    let uptime_secs = parts[0].parse::<f64>().map_err(|e| Error::ParseError {
        field: "uptime".to_string(),
        message: format!("无法解析 '{}': {}", parts[0], e),
    })?;

    let idle_secs = parts[1].parse::<f64>().map_err(|e| Error::ParseError {
        field: "idle".to_string(),
        message: format!("无法解析 '{}': {}", parts[1], e),
    })?;

    Ok(UptimeData {
        uptime: Duration::from_secs_f64(uptime_secs),
        idle: Duration::from_secs_f64(idle_secs),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_uptime_valid() {
        let content = "12345.67 98765.43\n";
        let result = parse_uptime(content);
        assert!(result.is_ok());

        let uptime_data = result.unwrap();
        assert_eq!(uptime_data.uptime.as_secs(), 12345);
        assert_eq!(uptime_data.idle.as_secs(), 98765);
    }

    #[test]
    fn test_parse_uptime_small_values() {
        let content = "1.23 4.56\n";
        let result = parse_uptime(content);
        assert!(result.is_ok());

        let uptime_data = result.unwrap();
        assert_eq!(uptime_data.uptime.as_secs(), 1);
        assert_eq!(uptime_data.idle.as_secs(), 4);
    }

    #[test]
    fn test_parse_uptime_zero_values() {
        let content = "0.00 0.00\n";
        let result = parse_uptime(content);
        assert!(result.is_ok());

        let uptime_data = result.unwrap();
        assert_eq!(uptime_data.uptime.as_secs(), 0);
        assert_eq!(uptime_data.idle.as_secs(), 0);
    }

    #[test]
    fn test_parse_uptime_insufficient_fields() {
        let content = "12345.67\n";
        let result = parse_uptime(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_uptime_invalid_number() {
        let content = "abc 98765.43\n";
        let result = parse_uptime(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_uptime_empty() {
        let content = "";
        let result = parse_uptime(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_uptime_data_clone() {
        let uptime_data = UptimeData {
            uptime: Duration::from_secs(100),
            idle: Duration::from_secs(200),
        };
        let cloned = uptime_data.clone();
        assert_eq!(uptime_data, cloned);
    }

    #[test]
    fn test_uptime_data_debug() {
        let uptime_data = UptimeData {
            uptime: Duration::from_secs(100),
            idle: Duration::from_secs(200),
        };
        let debug_str = format!("{:?}", uptime_data);
        assert!(debug_str.contains("UptimeData"));
        assert!(debug_str.contains("uptime"));
    }

    #[test]
    fn test_read_uptime_real() {
        let result = read_uptime();
        assert!(result.is_ok());

        let uptime_data = result.unwrap();
        assert!(uptime_data.uptime.as_secs() > 0);
    }
}
