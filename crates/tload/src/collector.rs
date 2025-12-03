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