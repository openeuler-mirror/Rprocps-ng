//! 虚拟内存统计信息读取功能
//!
//! 提供从 /proc/vmstat 读取虚拟内存统计信息的接口。

use crate::{Error, Result};
use std::collections::HashMap;
use std::fs;

/// 虚拟内存统计数据
///
/// 包含从 /proc/vmstat 读取的虚拟内存统计信息。
/// 该结构体使用 HashMap 存储所有字段，因为 /proc/vmstat 包含大量字段，
/// 且不同内核版本可能有不同的字段。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VmstatData {
    /// 所有 vmstat 字段的键值对
    pub fields: HashMap<String, u64>,
}

impl VmstatData {
    /// 获取指定字段的值
    ///
    /// # 参数
    ///
    /// * `key` - 字段名称
    ///
    /// # 返回
    ///
    /// 如果字段存在，返回 Some(value)，否则返回 None。
    pub fn get(&self, key: &str) -> Option<u64> {
        self.fields.get(key).copied()
    }

    /// 获取指定字段的值，如果不存在则返回默认值 0
    ///
    /// # 参数
    ///
    /// * `key` - 字段名称
    ///
    /// # 返回
    ///
    /// 字段值，如果不存在则返回 0。
    pub fn get_or_zero(&self, key: &str) -> u64 {
        self.get(key).unwrap_or(0)
    }
}

/// 读取虚拟内存统计信息
///
/// 从 /proc/vmstat 文件读取虚拟内存统计数据。
///
/// # 返回
///
/// 成功时返回包含所有 vmstat 字段的 `VmstatData` 结构体。
///
/// # 错误
///
/// 当文件不存在、无法读取或格式不正确时返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::read_vmstat;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let vmstat_data = read_vmstat()?;
/// if let Some(pgpgin) = vmstat_data.get("pgpgin") {
///     println!("页面换入: {}", pgpgin);
/// }
/// if let Some(pgpgout) = vmstat_data.get("pgpgout") {
///     println!("页面换出: {}", pgpgout);
/// }
/// # Ok(())
/// # }
/// ```
pub fn read_vmstat() -> Result<VmstatData> {
    read_vmstat_from("/proc/vmstat")
}

/// 从指定路径读取虚拟内存统计信息（用于测试）
fn read_vmstat_from(path: &str) -> Result<VmstatData> {
    let content = fs::read_to_string(path)?;
    parse_vmstat(&content)
}

/// 解析 /proc/vmstat 文件内容
fn parse_vmstat(content: &str) -> Result<VmstatData> {
    let mut fields = HashMap::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 2 {
            return Err(Error::ParseError {
                field: "vmstat".to_string(),
                message: format!("行格式不正确: '{}'", line),
            });
        }

        let key = parts[0].to_string();
        let value = parts[1].parse::<u64>().map_err(|e| Error::ParseError {
            field: key.clone(),
            message: format!("无法解析值 '{}': {}", parts[1], e),
        })?;

        fields.insert(key, value);
    }

    Ok(VmstatData { fields })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_vmstat_valid() {
        let content = "nr_free_pages 123456\n\
                       nr_zone_inactive_anon 78901\n\
                       nr_zone_active_anon 234567\n\
                       pgpgin 1000\n\
                       pgpgout 2000\n";
        let result = parse_vmstat(content);
        assert!(result.is_ok());

        let vmstat = result.unwrap();
        assert_eq!(vmstat.get("nr_free_pages"), Some(123456));
        assert_eq!(vmstat.get("nr_zone_inactive_anon"), Some(78901));
        assert_eq!(vmstat.get("nr_zone_active_anon"), Some(234567));
        assert_eq!(vmstat.get("pgpgin"), Some(1000));
        assert_eq!(vmstat.get("pgpgout"), Some(2000));
    }

    #[test]
    fn test_parse_vmstat_empty() {
        let content = "";
        let result = parse_vmstat(content);
        assert!(result.is_ok());
        let vmstat = result.unwrap();
        assert!(vmstat.fields.is_empty());
    }

    #[test]
    fn test_parse_vmstat_with_empty_lines() {
        let content = "nr_free_pages 123456\n\n\npgpgin 1000\n\n";
        let result = parse_vmstat(content);
        assert!(result.is_ok());

        let vmstat = result.unwrap();
        assert_eq!(vmstat.get("nr_free_pages"), Some(123456));
        assert_eq!(vmstat.get("pgpgin"), Some(1000));
    }

    #[test]
    fn test_parse_vmstat_invalid_format() {
        let content = "nr_free_pages 123456 extra\n";
        let result = parse_vmstat(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_parse_vmstat_invalid_number() {
        let content = "nr_free_pages abc\n";
        let result = parse_vmstat(content);
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::ParseError { .. })));
    }

    #[test]
    fn test_vmstat_data_get() {
        let mut fields = HashMap::new();
        fields.insert("pgpgin".to_string(), 1000);
        fields.insert("pgpgout".to_string(), 2000);
        let vmstat = VmstatData { fields };

        assert_eq!(vmstat.get("pgpgin"), Some(1000));
        assert_eq!(vmstat.get("pgpgout"), Some(2000));
        assert_eq!(vmstat.get("nonexistent"), None);
    }

    #[test]
    fn test_vmstat_data_get_or_zero() {
        let mut fields = HashMap::new();
        fields.insert("pgpgin".to_string(), 1000);
        let vmstat = VmstatData { fields };

        assert_eq!(vmstat.get_or_zero("pgpgin"), 1000);
        assert_eq!(vmstat.get_or_zero("nonexistent"), 0);
    }

    #[test]
    fn test_vmstat_data_default() {
        let vmstat = VmstatData::default();
        assert!(vmstat.fields.is_empty());
        assert_eq!(vmstat.get("any_key"), None);
        assert_eq!(vmstat.get_or_zero("any_key"), 0);
    }

    #[test]
    fn test_vmstat_data_clone() {
        let mut fields = HashMap::new();
        fields.insert("pgpgin".to_string(), 1000);
        let vmstat = VmstatData { fields };
        let cloned = vmstat.clone();
        assert_eq!(vmstat, cloned);
    }

    #[test]
    fn test_read_vmstat_real() {
        let result = read_vmstat();
        assert!(result.is_ok());

        let vmstat = result.unwrap();
        // 验证至少有一些常见字段
        assert!(!vmstat.fields.is_empty());
    }
}
