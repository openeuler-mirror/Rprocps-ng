//! # 数据收集器模块
//!
//! 负责从系统收集运行时间、用户数和负载信息。
//!
//! ## 示例
//!
//! ```rust
//! use uptime::collector::SystemCollector;
//!
//! let collector = SystemCollector::new(false);
//! let data = collector.collect().unwrap();
//! println!("Uptime: {} seconds", data.uptime_secs);
//! ```

use crate::error::{Error, Result};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

/// 系统数据
#[derive(Debug, Clone)]
pub struct SystemData {
    /// 系统运行时间（秒）
    pub uptime_secs: f64,
    /// 系统启动时间（Unix 时间戳）
    pub boot_time: u64,
    /// 当前登录用户数
    pub users: u32,
    /// 负载平均值
    pub load_avg: LoadAverage,
    /// 当前时间（Unix 时间戳）
    pub current_time: i64,
}

/// 负载平均值
#[derive(Debug, Clone, Copy)]
pub struct LoadAverage {
    /// 1分钟负载
    pub one_min: f64,
    /// 5分钟负载
    pub five_min: f64,
    /// 15分钟负载
    pub fifteen_min: f64,
}

/// 系统数据收集器
pub struct SystemCollector {
    /// 是否使用容器模式
    container_mode: bool,
}

impl SystemCollector {
    /// 创建新的收集器
    ///
    /// # 参数
    ///
    /// * `container_mode` - 是否使用容器模式
    pub fn new(container_mode: bool) -> Self {
        Self { container_mode }
    }

    /// 收集所有系统数据
    ///
    /// # 返回
    ///
    /// 返回包含所有系统数据的 `SystemData` 结构体
    ///
    /// # 错误
    ///
    /// 如果无法读取系统数据，返回错误
    pub fn collect(&self) -> Result<SystemData> {
        Ok(SystemData {
            uptime_secs: self.get_uptime()?,
            boot_time: self.get_boot_time()?,
            users: self.get_users()?,
            load_avg: self.get_load_avg()?,
            current_time: self.get_current_time(),
        })
    }

    /// 获取运行时间
    ///
    /// 根据容器模式选择获取系统运行时间或容器运行时间
    fn get_uptime(&self) -> Result<f64> {
        if self.container_mode {
            // 尝试获取容器运行时间，失败则降级到系统运行时间
            self.get_container_uptime()
                .or_else(|_| self.get_system_uptime())
        } else {
            self.get_system_uptime()
        }
    }

    /// 获取系统运行时间
    ///
    /// 从 /proc/uptime 读取系统运行时间
    fn get_system_uptime(&self) -> Result<f64> {
        let content = fs::read_to_string("/proc/uptime")?;
        let uptime = content
            .split_whitespace()
            .next()
            .ok_or(Error::ParseError("uptime"))?
            .parse::<f64>()?;
        Ok(uptime)
    }

    /// 获取容器运行时间
    ///
    /// 从 /proc/1/stat 读取 PID 1 的启动时间，计算容器运行时间
    fn get_container_uptime(&self) -> Result<f64> {
        let content = fs::read_to_string("/proc/1/stat")?;
        let parts: Vec<&str> = content.split_whitespace().collect();

        if parts.len() <= 21 {
            return Err(Error::ParseError("container uptime"));
        }

        let start_time = parts[21].parse::<u64>()?;
        let hz = self.get_clock_ticks();
        let system_uptime = self.get_system_uptime()?;

        // 容器运行时间 = 系统运行时间 - (进程启动时间 / HZ)
        Ok(system_uptime - (start_time as f64 / hz as f64))
    }

    /// 获取系统启动时间
    ///
    /// 从 /proc/stat 读取 btime 字段
    fn get_boot_time(&self) -> Result<u64> {
        let content = fs::read_to_string("/proc/stat")?;

        for line in content.lines() {
            if line.starts_with("btime ") {
                if let Some(time_str) = line.split_whitespace().nth(1) {
                    return time_str
                        .parse::<u64>()
                        .map_err(|_| Error::ParseError("boot time"));
                }
            }
        }

        Err(Error::NotFound("boot time"))
    }

    /// 获取登录用户数
    ///
    /// 从 /var/run/utmp 或 /run/utmp 读取用户信息
    fn get_users(&self) -> Result<u32> {
        let utmp_paths = ["/var/run/utmp", "/run/utmp"];

        for path in &utmp_paths {
            if let Ok(metadata) = fs::metadata(path) {
                // utmp 记录大小通常是 384 字节
                const UTMP_RECORD_SIZE: u64 = 384;
                let count = (metadata.len() / UTMP_RECORD_SIZE) as u32;
                return Ok(count);
            }
        }

        // 如果无法读取 utmp，返回 0
        Ok(0)
    }

    /// 获取负载平均值
    ///
    /// 从 /proc/loadavg 读取负载信息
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

    /// 获取当前时间
    ///
    /// 返回当前 Unix 时间戳（秒）
    fn get_current_time(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    /// 获取系统时钟频率
    ///
    /// 大多数系统使用 100 HZ
    fn get_clock_ticks(&self) -> u64 {
        100
    }

    /// 检测是否在容器环境中
    ///
    /// 检查多个标识来判断是否在容器中运行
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_collector_new() {
        let collector = SystemCollector::new(false);
        assert!(!collector.container_mode);

        let collector = SystemCollector::new(true);
        assert!(collector.container_mode);
    }

    #[test]
    fn test_get_system_uptime() {
        let collector = SystemCollector::new(false);
        let uptime = collector.get_system_uptime();
        assert!(uptime.is_ok());
        let uptime_val = uptime.unwrap();
        assert!(uptime_val > 0.0);
        assert!(uptime_val.is_finite());
    }

    #[test]
    fn test_get_boot_time() {
        let collector = SystemCollector::new(false);
        let boot_time = collector.get_boot_time();
        assert!(boot_time.is_ok());
        let boot_time_val = boot_time.unwrap();
        // 应该是一个合理的时间戳（2000年之后）
        assert!(boot_time_val > 946684800);
    }

    #[test]
    fn test_get_users() {
        let collector = SystemCollector::new(false);
        let users = collector.get_users();
        assert!(users.is_ok());
        // 用户数应该是非负数
        let users_val = users.unwrap();
        assert!(users_val >= 0);
    }

    #[test]
    fn test_get_load_avg() {
        let collector = SystemCollector::new(false);
        let load_avg = collector.get_load_avg();
        assert!(load_avg.is_ok());
        let load = load_avg.unwrap();
        assert!(load.one_min >= 0.0);
        assert!(load.five_min >= 0.0);
        assert!(load.fifteen_min >= 0.0);
        assert!(load.one_min.is_finite());
        assert!(load.five_min.is_finite());
        assert!(load.fifteen_min.is_finite());
    }

    #[test]
    fn test_get_current_time() {
        let collector = SystemCollector::new(false);
        let time = collector.get_current_time();
        // 应该是一个合理的时间戳（2020年之后）
        assert!(time > 1577836800);
        // 应该在 2100 年之前
        assert!(time < 4102444800);
    }

    #[test]
    fn test_get_clock_ticks() {
        let collector = SystemCollector::new(false);
        let hz = collector.get_clock_ticks();
        assert_eq!(hz, 100);
    }

    #[test]
    fn test_collect() {
        let collector = SystemCollector::new(false);
        let data = collector.collect();
        assert!(data.is_ok());

        let data = data.unwrap();
        assert!(data.uptime_secs > 0.0);
        assert!(data.boot_time > 946684800);
        assert!(data.users >= 0);
        assert!(data.load_avg.one_min >= 0.0);
        assert!(data.current_time > 1577836800);
    }

    #[test]
    fn test_detect_container() {
        // 这个测试的结果取决于运行环境
        let is_container = SystemCollector::detect_container();
        // 只验证函数能够正常执行
        assert!(is_container == true || is_container == false);
    }

    #[test]
    fn test_system_data_clone() {
        let collector = SystemCollector::new(false);
        let data = collector.collect().unwrap();
        let cloned = data.clone();

        assert_eq!(data.uptime_secs, cloned.uptime_secs);
        assert_eq!(data.boot_time, cloned.boot_time);
        assert_eq!(data.users, cloned.users);
        assert_eq!(data.current_time, cloned.current_time);
    }

    #[test]
    fn test_load_average_copy() {
        let load = LoadAverage {
            one_min: 1.0,
            five_min: 2.0,
            fifteen_min: 3.0,
        };
        let copied = load;
        assert_eq!(load.one_min, copied.one_min);
        assert_eq!(load.five_min, copied.five_min);
        assert_eq!(load.fifteen_min, copied.fifteen_min);
    }

    #[test]
    fn test_container_mode_fallback() {
        // 测试容器模式降级
        let collector = SystemCollector::new(true);
        let uptime = collector.get_uptime();
        // 即使在非容器环境中，也应该能够获取系统运行时间
        assert!(uptime.is_ok());
        assert!(uptime.unwrap() > 0.0);
    }
}