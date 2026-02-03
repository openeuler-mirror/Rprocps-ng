//! 系统负载平均值读取功能
//!
//! 提供从 /proc/loadavg 读取系统负载平均值的接口。

use crate::{Error, Result};
use std::fs;

/// 系统负载平均值数据
///
/// 包含系统在过去 1 分钟、5 分钟、15 分钟内的平均负载。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadAvg {
    /// 1 分钟负载平均值
    pub load1: f64,
    /// 5 分钟负载平均值
    pub load5: f64,
    /// 15 分钟负载平均值
    pub load15: f64,
}

/// 读取系统负载平均值
///
/// 从 /proc/loadavg 文件读取负载平均值数据。
///
/// # 返回
///
/// 成功时返回包含 1、5、15 分钟负载平均值的 `LoadAvg` 结构体。
///
/// # 错误
///
/// 当文件不存在、无法读取或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_loadavg;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let loadavg = read_loadavg()?;
/// println!("1 分钟负载: {}", loadavg.load1);
/// println!("5 分钟负载: {}", loadavg.load5);
/// println!("15 分钟负载: {}", loadavg.load15);
/// # Ok(())
/// # }
/// ```
pub fn read_loadavg() -> Result<LoadAvg> {
    read_loadavg_from("/proc/loadavg")
}

/// 从指定路径读取负载平均值（用于测试）
fn read_loadavg_from(path: &str) -> Result<LoadAvg> {
    let content = fs::read_to_string(path)?;

    parse_loadavg(&content)
}

/// 解析 /proc/loadavg 文件内容
fn parse_loadavg(content: &str) -> Result<LoadAvg> {
    let parts: Vec<&str> = content.split_whitespace().collect();

    if parts.len() < 3 {
        return Err(Error::ParseError {
            field: "loadavg".to_string(),
            message: format!("期望至少 3 个字段，实际 {}", parts.len()),
        });
    }

    let load1 = parts[0].parse::<f64>().map_err(|e| Error::ParseError {
        field: "load1".to_string(),
        message: format!("无法解析 '{}': {}", parts[0], e),
    })?;

    let load5 = parts[1].parse::<f64>().map_err(|e| Error::ParseError {
        field: "load5".to_string(),
        message: format!("无法解析 '{}': {}", parts[1], e),
    })?;

    let load15 = parts[2].parse::<f64>().map_err(|e| Error::ParseError {
        field: "load15".to_string(),
        message: format!("无法解析 '{}': {}", parts[2], e),
    })?;

    Ok(LoadAvg {
        load1,
        load5,
        load15,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_loadavg_valid() {
        let content = "0.52 0.58 0.59 1/285 12345\n";
        let result = parse_loadavg(content);
        assert!(result.is_ok());

        let loadavg = result.unwrap();
        assert_eq!(loadavg.load1, 0.52);
        assert_eq!(loadavg.load5, 0.58);
        assert_eq!(loadavg.load15, 0.59);
    }

    #[test]
    fn test_parse_loadavg_high_values() {
        let content = "10.25 8.50 6.75 5/1024 99999\n";
        let result = parse_loadavg(content);
        assert!(result.is_ok());

        let loadavg = result.unwrap();
        assert_eq!(loadavg.load1, 10.25);
        assert_eq!(loadavg.load5, 8.50);
        assert_eq!(loadavg.load15, 6.75);
    }

    #[test]
    fn test_parse_loadavg_zero_values() {
        let content = "0.00 0.00 0.00 1/100 1000\n";
        let result = parse_loadavg(content);
        assert!(result.is_ok());

        let loadavg = result.unwrap();
        assert_eq!(loadavg.load1, 0.00);
        assert_eq!(loadavg.load5, 0.00);
        assert_eq!(loadavg.load15, 0.00);
    }

    #[test]
    fn test_parse_loadavg_insufficient_fields() {
        let content = "0.52 0.58\n";
        let result = parse_loadavg(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_loadavg_invalid_number() {
        let content = "abc 0.58 0.59 1/285 12345\n";
        let result = parse_loadavg(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_loadavg_empty() {
        let content = "";
        let result = parse_loadavg(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_loadavg_clone() {
        let loadavg = LoadAvg {
            load1: 1.0,
            load5: 2.0,
            load15: 3.0,
        };
        let cloned = loadavg.clone();
        assert_eq!(loadavg, cloned);
    }

    #[test]
    fn test_loadavg_debug() {
        let loadavg = LoadAvg {
            load1: 1.0,
            load5: 2.0,
            load15: 3.0,
        };
        let debug_str = format!("{:?}", loadavg);
        assert!(debug_str.contains("LoadAvg"));
        assert!(debug_str.contains("load1"));
    }
}
