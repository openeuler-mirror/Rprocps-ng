//! 数据采集模块
//!
//! 提供用户会话和系统信息的采集功能。

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::error::WError;
use crate::types::{SystemInfo, UserSession};

/// 用户会话采集器
pub struct SessionCollector {
    /// /proc 路径
    proc_path: PathBuf,
}

impl SessionCollector {
    /// 创建新的采集器
    pub fn new() -> Self {
        Self {
            proc_path: PathBuf::from("/proc"),
        }
    }

    /// 使用指定路径创建采集器
    #[allow(dead_code)]
    pub fn with_path(path: PathBuf) -> Self {
        Self { proc_path: path }
    }

    /// 采集系统信息
    ///
    /// 读取 /proc/uptime 获取系统运行时间，
    /// 读取 /proc/loadavg 获取系统负载平均值。
    pub fn collect_system_info(&self) -> Result<SystemInfo, WError> {
        let uptime = self.read_uptime()?;
        let load_average = self.read_loadavg()?;

        Ok(SystemInfo {
            current_time: SystemTime::now(),
            uptime,
            users: 0, // 用户数将在 collect_sessions 中计算
            load_average,
        })
    }

    /// 读取系统运行时间
    ///
    /// 从 /proc/uptime 读取，格式为：
    /// uptime_seconds idle_seconds
    fn read_uptime(&self) -> Result<Duration, WError> {
        let path = self.proc_path.join("uptime");
        let content = fs::read_to_string(&path)?;

        let uptime_secs = content
            .split_whitespace()
            .next()
            .ok_or_else(|| WError::Parse("uptime: empty file".to_string()))?
            .parse::<f64>()
            .map_err(|e| WError::Parse(format!("uptime: {}", e)))?;

        Ok(Duration::from_secs_f64(uptime_secs))
    }

    /// 读取系统负载平均值
    ///
    /// 从 /proc/loadavg 读取，格式为：
    /// load1 load5 load15 running/total last_pid
    fn read_loadavg(&self) -> Result<(f64, f64, f64), WError> {
        let path = self.proc_path.join("loadavg");
        let content = fs::read_to_string(&path)?;

        let parts: Vec<&str> = content.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(WError::Parse("loadavg: insufficient fields".to_string()));
        }

        let load1 = parts[0]
            .parse::<f64>()
            .map_err(|e| WError::Parse(format!("loadavg[0]: {}", e)))?;
        let load5 = parts[1]
            .parse::<f64>()
            .map_err(|e| WError::Parse(format!("loadavg[1]: {}", e)))?;
        let load15 = parts[2]
            .parse::<f64>()
            .map_err(|e| WError::Parse(format!("loadavg[2]: {}", e)))?;

        Ok((load1, load5, load15))
    }

    /// 采集用户会话
    pub fn collect_sessions(&self) -> Result<Vec<UserSession>, WError> {
        // TODO: 实现用户会话采集
        Ok(Vec::new())
    }
}

impl Default for SessionCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_collector_new() {
        let collector = SessionCollector::new();
        assert_eq!(collector.proc_path, PathBuf::from("/proc"));
    }

    #[test]
    fn test_session_collector_with_path() {
        let path = PathBuf::from("/custom/proc");
        let collector = SessionCollector::with_path(path.clone());
        assert_eq!(collector.proc_path, path);
    }

    #[test]
    fn test_read_uptime() {
        let collector = SessionCollector::new();
        let uptime = collector.read_uptime();
        assert!(uptime.is_ok());
        let uptime_val = uptime.unwrap();
        // 运行时间应该大于 0
        assert!(uptime_val.as_secs() > 0 || uptime_val.as_nanos() > 0);
    }

    #[test]
    fn test_read_loadavg() {
        let collector = SessionCollector::new();
        let loadavg = collector.read_loadavg();
        assert!(loadavg.is_ok());
        let (load1, load5, load15) = loadavg.unwrap();
        // 负载值应该是非负的有限数
        assert!(load1 >= 0.0 && load1.is_finite());
        assert!(load5 >= 0.0 && load5.is_finite());
        assert!(load15 >= 0.0 && load15.is_finite());
    }

    #[test]
    fn test_collect_system_info() {
        let collector = SessionCollector::new();
        let info = collector.collect_system_info();
        assert!(info.is_ok());

        let info = info.unwrap();
        // 运行时间应该大于 0
        assert!(info.uptime.as_secs() > 0 || info.uptime.as_nanos() > 0);
        // 负载值应该是非负的有限数
        assert!(info.load_average.0 >= 0.0 && info.load_average.0.is_finite());
        assert!(info.load_average.1 >= 0.0 && info.load_average.1.is_finite());
        assert!(info.load_average.2 >= 0.0 && info.load_average.2.is_finite());
    }

    #[test]
    fn test_collect_system_info_current_time() {
        let collector = SessionCollector::new();
        let before = SystemTime::now();
        let info = collector.collect_system_info().unwrap();
        let after = SystemTime::now();

        // current_time 应该在 before 和 after 之间
        assert!(info.current_time >= before);
        assert!(info.current_time <= after);
    }
}
