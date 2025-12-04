//! 负载数据收集
//!
//! 本模块负责从系统读取负载平均值数据。
//! 主要功能：
//! - 读取 `/proc/loadavg` 文件
//! - 解析负载数据（1分钟、5分钟、15分钟平均值）
//! - 记录采集时间戳
//! - 错误处理

use crate::types::{LoadData, TloadError};
use std::fs;

/// 负载数据收集器
///
/// 负责从系统读取负载平均值。
///
/// # 示例
///
/// ```
/// use tload::collector::LoadCollector;
///
/// let collector = LoadCollector::new();
/// match collector.collect() {
///     Ok(load) => println!("1分钟负载: {}", load.one_min),
///     Err(e) => eprintln!("收集失败: {}", e),
/// }
/// ```
#[derive(Debug)]
pub struct LoadCollector {
    /// /proc/loadavg 文件路径
    loadavg_path: String,
}

impl LoadCollector {
    /// 创建新的负载收集器
    ///
    /// 使用默认的 `/proc/loadavg` 路径。
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::collector::LoadCollector;
    ///
    /// let collector = LoadCollector::new();
    /// ```
    pub fn new() -> Self {
        Self {
            loadavg_path: "/proc/loadavg".to_string(),
        }
    }

    /// 创建新的负载收集器（指定路径）
    ///
    /// 用于测试或特殊场景。
    ///
    /// # 参数
    ///
    /// - `path`: loadavg 文件路径
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::collector::LoadCollector;
    ///
    /// let collector = LoadCollector::with_path("/custom/loadavg");
    /// ```
    pub fn with_path(path: &str) -> Self {
        Self {
            loadavg_path: path.to_string(),
        }
    }

    /// 收集当前系统负载数据
    ///
    /// 读取 `/proc/loadavg` 文件并解析负载平均值。
    ///
    /// # 返回值
    ///
    /// - `Ok(LoadData)`: 成功收集的负载数据
    /// - `Err(TloadError)`: 收集失败，包含错误信息
    ///
    /// # 错误
    ///
    /// - 文件不存在或无法读取
    /// - 文件格式不正确
    /// - 数据解析失败
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use tload::collector::LoadCollector;
    ///
    /// let collector = LoadCollector::new();
    /// let load = collector.collect().unwrap();
    /// println!("负载: {} {} {}", load.one_min, load.five_min, load.fifteen_min);
    /// ```
    pub fn collect(&self) -> Result<LoadData, TloadError> {
        // 读取文件内容
        let content = self.read_loadavg()?;
        
        // 解析负载数据
        let load_data = self.parse_loadavg(&content)?;
        
        Ok(load_data)
    }

    /// 读取 loadavg 文件内容
    ///
    /// # 返回值
    ///
    /// - `Ok(String)`: 文件内容
    /// - `Err(TloadError)`: 读取失败
    fn read_loadavg(&self) -> Result<String, TloadError> {
        fs::read_to_string(&self.loadavg_path)
            .map_err(|e| {
                TloadError::CollectorError(format!(
                    "Failed to read {}: {}",
                    self.loadavg_path, e
                ))
            })
    }

    /// 解析 loadavg 文件内容
    ///
    /// `/proc/loadavg` 文件格式示例：
    /// ```text
    /// 0.52 0.58 0.59 1/285 12345
    /// ```
    ///
    /// 前三个字段分别是 1分钟、5分钟、15分钟的负载平均值。
    ///
    /// # 参数
    ///
    /// - `content`: 文件内容
    ///
    /// # 返回值
    ///
    /// - `Ok(LoadData)`: 解析成功的负载数据
    /// - `Err(TloadError)`: 解析失败
    fn parse_loadavg(&self, content: &str) -> Result<LoadData, TloadError> {
        // 按空白字符分割
        let parts: Vec<&str> = content.split_whitespace().collect();
        
        // 检查是否有足够的字段
        if parts.len() < 3 {
            return Err(TloadError::CollectorError(format!(
                "Invalid loadavg format: expected at least 3 fields, got {}",
                parts.len()
            )));
        }
        
        // 解析三个负载值
        let one_min = self.parse_load_value(parts[0], "1-minute")?;
        let five_min = self.parse_load_value(parts[1], "5-minute")?;
        let fifteen_min = self.parse_load_value(parts[2], "15-minute")?;
        
        // 验证负载值的合理性
        self.validate_load_values(one_min, five_min, fifteen_min)?;
        
        // 创建 LoadData
        Ok(LoadData::new(one_min, five_min, fifteen_min))
    }

    /// 解析单个负载值
    ///
    /// # 参数
    ///
    /// - `value`: 字符串形式的负载值
    /// - `field_name`: 字段名称（用于错误消息）
    ///
    /// # 返回值
    ///
    /// - `Ok(f64)`: 解析成功的负载值
    /// - `Err(TloadError)`: 解析失败
    fn parse_load_value(&self, value: &str, field_name: &str) -> Result<f64, TloadError> {
        value.parse::<f64>().map_err(|e| {
            TloadError::CollectorError(format!(
                "Failed to parse {} load value '{}': {}",
                field_name, value, e
            ))
        })
    }

    /// 验证负载值的合理性
    ///
    /// # 参数
    ///
    /// - `one_min`: 1分钟负载
    /// - `five_min`: 5分钟负载
    /// - `fifteen_min`: 15分钟负载
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 验证通过
    /// - `Err(TloadError)`: 验证失败
    fn validate_load_values(
        &self,
        one_min: f64,
        five_min: f64,
        fifteen_min: f64,
    ) -> Result<(), TloadError> {
        // 检查是否为负数
        if one_min < 0.0 || five_min < 0.0 || fifteen_min < 0.0 {
            return Err(TloadError::CollectorError(
                "Load values cannot be negative".to_string(),
            ));
        }
        
        // 检查是否为 NaN
        if one_min.is_nan() || five_min.is_nan() || fifteen_min.is_nan() {
            return Err(TloadError::CollectorError(
                "Load values cannot be NaN".to_string(),
            ));
        }
        
        // 检查是否为无限大
        if one_min.is_infinite() || five_min.is_infinite() || fifteen_min.is_infinite() {
            return Err(TloadError::CollectorError(
                "Load values cannot be infinite".to_string(),
            ));
        }
        
        Ok(())
    }
}

impl Default for LoadCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    // 辅助函数：创建临时 loadavg 文件
    fn create_temp_loadavg(content: &str) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(content.as_bytes()).unwrap();
        file.flush().unwrap();
        file
    }

    // LoadCollector 基础测试
    #[test]
    fn test_collector_new() {
        let collector = LoadCollector::new();
        assert_eq!(collector.loadavg_path, "/proc/loadavg");
    }

    #[test]
    fn test_collector_with_path() {
        let collector = LoadCollector::with_path("/custom/path");
        assert_eq!(collector.loadavg_path, "/custom/path");
    }

    #[test]
    fn test_collector_default() {
        let collector = LoadCollector::default();
        assert_eq!(collector.loadavg_path, "/proc/loadavg");
    }

    // collect() 方法测试
    #[test]
    fn test_collect_success() {
        // 在真实系统上测试（如果 /proc/loadavg 存在）
        let collector = LoadCollector::new();
        if std::path::Path::new("/proc/loadavg").exists() {
            let result = collector.collect();
            assert!(result.is_ok());
            
            let load = result.unwrap();
            assert!(load.one_min >= 0.0);
            assert!(load.five_min >= 0.0);
            assert!(load.fifteen_min >= 0.0);
        }
    }

    #[test]
    fn test_collect_with_temp_file() {
        let temp_file = create_temp_loadavg("1.23 2.34 3.45 2/567 12345\n");
        let collector = LoadCollector::with_path(temp_file.path().to_str().unwrap());
        
        let result = collector.collect();
        assert!(result.is_ok());
        
        let load = result.unwrap();
        assert_eq!(load.one_min, 1.23);
        assert_eq!(load.five_min, 2.34);
        assert_eq!(load.fifteen_min, 3.45);
    }

    #[test]
    fn test_collect_file_not_found() {
        let collector = LoadCollector::with_path("/nonexistent/loadavg");
        let result = collector.collect();
        assert!(result.is_err());
        
        let err = result.unwrap_err();
        assert!(matches!(err, TloadError::CollectorError(_)));
        assert!(err.to_string().contains("Failed to read"));
    }

    // LoadData 验证测试
    #[test]
    fn test_load_data_valid() {
        let temp_file = create_temp_loadavg("0.50 0.75 1.00 1/100 1000\n");
        let collector = LoadCollector::with_path(temp_file.path().to_str().unwrap());
        
        let load = collector.collect().unwrap();
        assert!(load.one_min >= 0.0);
        assert!(load.five_min >= 0.0);
        assert!(load.fifteen_min >= 0.0);
        assert!(!load.one_min.is_nan());
        assert!(!load.five_min.is_nan());
        assert!(!load.fifteen_min.is_nan());
    }

    #[test]
    fn test_load_data_timestamp() {
        let temp_file = create_temp_loadavg("1.0 2.0 3.0 1/100 1000\n");
        let collector = LoadCollector::with_path(temp_file.path().to_str().unwrap());
        
        let before = std::time::Instant::now();
        let load = collector.collect().unwrap();
        let after = std::time::Instant::now();
        
        // 时间戳应该在收集前后之间
        assert!(load.timestamp >= before);
        assert!(load.timestamp <= after);
    }

    // parse_loadavg() 测试
    #[test]
    fn test_parse_loadavg_valid() {
        let collector = LoadCollector::new();
        
        // 标准格式
        let result = collector.parse_loadavg("1.23 2.34 3.45 2/567 12345");
        assert!(result.is_ok());
        let load = result.unwrap();
        assert_eq!(load.one_min, 1.23);
        assert_eq!(load.five_min, 2.34);
        assert_eq!(load.fifteen_min, 3.45);
    }

    #[test]
    fn test_parse_loadavg_with_newline() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("0.50 0.75 1.00 1/100 1000\n");
        assert!(result.is_ok());
        let load = result.unwrap();
        assert_eq!(load.one_min, 0.50);
        assert_eq!(load.five_min, 0.75);
        assert_eq!(load.fifteen_min, 1.00);
    }

    #[test]
    fn test_parse_loadavg_zero_values() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("0.00 0.00 0.00 1/100 1000");
        assert!(result.is_ok());
        let load = result.unwrap();
        assert_eq!(load.one_min, 0.0);
        assert_eq!(load.five_min, 0.0);
        assert_eq!(load.fifteen_min, 0.0);
    }

    #[test]
    fn test_parse_loadavg_high_values() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("100.50 200.75 300.99 1/100 1000");
        assert!(result.is_ok());
        let load = result.unwrap();
        assert_eq!(load.one_min, 100.50);
        assert_eq!(load.five_min, 200.75);
        assert_eq!(load.fifteen_min, 300.99);
    }

    // parse_loadavg() 无效输入测试
    #[test]
    fn test_parse_loadavg_invalid_too_few_fields() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("1.23 2.34");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("expected at least 3 fields"));
    }

    #[test]
    fn test_parse_loadavg_invalid_empty() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_loadavg_invalid_not_number() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("abc def ghi 1/100 1000");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Failed to parse"));
    }

    #[test]
    fn test_parse_loadavg_invalid_partial_number() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("1.23 abc 3.45 1/100 1000");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("5-minute"));
    }

    // validate_load_values() 测试
    #[test]
    fn test_parse_loadavg_negative_values() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("-1.0 2.0 3.0 1/100 1000");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("cannot be negative"));
    }

    #[test]
    fn test_validate_load_values_valid() {
        let collector = LoadCollector::new();
        let result = collector.validate_load_values(1.0, 2.0, 3.0);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_load_values_zero() {
        let collector = LoadCollector::new();
        let result = collector.validate_load_values(0.0, 0.0, 0.0);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_load_values_negative() {
        let collector = LoadCollector::new();
        let result = collector.validate_load_values(-1.0, 2.0, 3.0);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("negative"));
    }

    #[test]
    fn test_validate_load_values_nan() {
        let collector = LoadCollector::new();
        let result = collector.validate_load_values(f64::NAN, 2.0, 3.0);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("NaN"));
    }

    #[test]
    fn test_validate_load_values_infinite() {
        let collector = LoadCollector::new();
        let result = collector.validate_load_values(f64::INFINITY, 2.0, 3.0);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("infinite"));
    }

    // parse_load_value() 测试
    #[test]
    fn test_parse_load_value_valid() {
        let collector = LoadCollector::new();
        let result = collector.parse_load_value("1.23", "test");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1.23);
    }

    #[test]
    fn test_parse_load_value_integer() {
        let collector = LoadCollector::new();
        let result = collector.parse_load_value("5", "test");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 5.0);
    }

    #[test]
    fn test_parse_load_value_invalid() {
        let collector = LoadCollector::new();
        let result = collector.parse_load_value("abc", "test-field");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("test-field"));
    }

    // 边界情况测试
    #[test]
    fn test_collect_multiple_times() {
        let temp_file = create_temp_loadavg("1.0 2.0 3.0 1/100 1000\n");
        let collector = LoadCollector::with_path(temp_file.path().to_str().unwrap());
        
        // 多次收集应该都成功
        for _ in 0..3 {
            let result = collector.collect();
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_parse_loadavg_extra_whitespace() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("  1.23   2.34   3.45  1/100 1000  ");
        assert!(result.is_ok());
        let load = result.unwrap();
        assert_eq!(load.one_min, 1.23);
        assert_eq!(load.five_min, 2.34);
        assert_eq!(load.fifteen_min, 3.45);
    }

    #[test]
    fn test_parse_loadavg_tabs() {
        let collector = LoadCollector::new();
        let result = collector.parse_loadavg("1.23\t2.34\t3.45\t1/100\t1000");
        assert!(result.is_ok());
        let load = result.unwrap();
        assert_eq!(load.one_min, 1.23);
        assert_eq!(load.five_min, 2.34);
        assert_eq!(load.fifteen_min, 3.45);
    }
}