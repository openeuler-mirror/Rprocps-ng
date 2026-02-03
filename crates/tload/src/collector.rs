//! 负载数据收集
//!
//! 本模块负责从系统读取负载平均值数据。

use thiserror::Error;

/// 负载数据收集错误
#[derive(Debug, Error)]
pub enum CollectorError {
    /// 读取负载平均值失败
    #[error("读取负载平均值失败: {0}")]
    ReadFailed(String),
}

/// 负载数据收集器
///
/// 负责从系统读取负载平均值。
#[derive(Debug)]
pub struct LoadCollector;

impl LoadCollector {
    /// 创建新的负载收集器
    pub fn new() -> Self {
        LoadCollector
    }

    /// 收集当前系统负载数据
    ///
    /// 使用 libproc 读取 /proc/loadavg 并提取所有三个负载平均值。
    ///
    /// # 返回值
    ///
    /// - `Ok((f64, f64, f64))`: 成功收集的负载平均值 (1分钟, 5分钟, 15分钟)
    /// - `Err(CollectorError)`: 收集失败
    ///
    /// # 错误
    ///
    /// 当无法读取或解析负载数据时返回错误。
    pub fn collect(&self) -> Result<(f64, f64, f64), CollectorError> {
        let loadavg =
            libproc::read_loadavg().map_err(|e| CollectorError::ReadFailed(e.to_string()))?;

        Ok((loadavg.load1, loadavg.load5, loadavg.load15))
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

    #[test]
    fn test_collector_new() {
        let collector = LoadCollector::new();
        assert!(format!("{:?}", collector).contains("LoadCollector"));
    }

    #[test]
    fn test_collector_default() {
        let collector = LoadCollector::default();
        assert!(format!("{:?}", collector).contains("LoadCollector"));
    }

    #[test]
    fn test_collect_success() {
        let collector = LoadCollector::new();
        if std::path::Path::new("/proc/loadavg").exists() {
            let result = collector.collect();
            assert!(result.is_ok());

            let (load1, load5, load15) = result.unwrap();
            assert!(load1 >= 0.0);
            assert!(load5 >= 0.0);
            assert!(load15 >= 0.0);
            assert!(!load1.is_nan());
            assert!(!load1.is_infinite());
        }
    }

    #[test]
    fn test_collect_returns_all_loads() {
        let collector = LoadCollector::new();
        if std::path::Path::new("/proc/loadavg").exists() {
            let result = collector.collect();
            assert!(result.is_ok());
            let (load1, load5, load15) = result.unwrap();
            assert!(load1 >= 0.0);
            assert!(load5 >= 0.0);
            assert!(load15 >= 0.0);
        }
    }
}
