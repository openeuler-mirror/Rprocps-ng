//! 数据采集模块
//!
//! 通过 libproc 采集系统运行时间、用户数和负载信息。

use crate::error::Result;
use crate::types::UptimeInfo;
use std::fs;

/// 数据采集器
///
/// 负责从系统采集 uptime 工具需要的所有数据。
pub struct Collector {
    /// 是否为容器模式
    container_mode: bool,
}

impl Collector {
    /// 创建新的采集器
    ///
    /// # 参数
    ///
    /// * `container_mode` - 是否为容器模式
    ///
    /// # 示例
    ///
    /// ```rust
    /// use uptime::collector::Collector;
    ///
    /// let collector = Collector::new(false);
    /// ```
    pub fn new(container_mode: bool) -> Self {
        Self { container_mode }
    }

    /// 采集系统运行时间数据
    ///
    /// 调用 libproc 接口采集所有需要的系统数据。
    ///
    /// # 返回
    ///
    /// 成功时返回包含所有系统信息的 `UptimeInfo` 结构体。
    ///
    /// # 错误
    ///
    /// 当无法读取系统数据时返回错误。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use uptime::collector::Collector;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let collector = Collector::new(false);
    /// let info = collector.collect()?;
    /// println!("系统运行时间: {} 秒", info.uptime_secs);
    /// # Ok(())
    /// # }
    /// ```
    pub fn collect(&self) -> Result<UptimeInfo> {
        let uptime_secs = self.get_uptime()?;
        let boot_time = self.get_boot_time()?;
        let user_count = self.get_user_count()?;
        let (load1, load5, load15) = self.get_load_average()?;

        Ok(UptimeInfo {
            uptime_secs,
            boot_time,
            user_count,
            load1,
            load5,
            load15,
        })
    }

    /// 获取系统运行时间（秒）
    ///
    /// 根据容器模式选择获取系统运行时间或容器运行时间。
    fn get_uptime(&self) -> Result<f64> {
        if self.container_mode {
            self.get_container_uptime()
        } else {
            let uptime_data = libproc::read_uptime()?;
            Ok(uptime_data.uptime.as_secs_f64())
        }
    }

    /// 获取系统启动时间（Unix 时间戳）
    ///
    /// 调用 libproc::read_boot_time() 获取系统启动时间。
    fn get_boot_time(&self) -> Result<i64> {
        let boot_time = libproc::read_boot_time()?;
        Ok(boot_time)
    }

    /// 获取登录用户数
    ///
    /// 调用 libproc::read_user_count() 获取登录用户数。
    fn get_user_count(&self) -> Result<usize> {
        let user_count = libproc::read_user_count()?;
        Ok(user_count)
    }

    /// 获取系统负载
    ///
    /// 调用 libproc::read_loadavg() 获取系统负载平均值。
    fn get_load_average(&self) -> Result<(f64, f64, f64)> {
        let loadavg = libproc::read_loadavg()?;
        Ok((loadavg.load1, loadavg.load5, loadavg.load15))
    }

    /// 获取容器运行时间（从 PID 1 启动时间计算）
    ///
    /// 读取 /proc/1/stat 获取 PID 1 的启动时间，
    /// 然后计算容器运行时间。
    fn get_container_uptime(&self) -> Result<f64> {
        // 读取 /proc/1/stat
        let content = fs::read_to_string("/proc/1/stat")?;

        // 解析 starttime 字段（第 22 个字段，索引 21）
        let parts: Vec<&str> = content.split_whitespace().collect();
        if parts.len() <= 21 {
            return Err(crate::error::UptimeError::Container(
                "无法解析 /proc/1/stat".to_string(),
            ));
        }

        let starttime = parts[21]
            .parse::<u64>()
            .map_err(|_| crate::error::UptimeError::Container("无法解析 starttime".to_string()))?;

        // 获取系统启动时间
        let boot_time = libproc::read_boot_time()?;

        // 获取系统时钟频率（通常是 100）
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;

        // 计算 PID 1 的启动时间戳
        let pid1_start_time = boot_time as f64 + (starttime as f64 / hz);

        // 获取当前时间
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);

        // 容器运行时间 = 当前时间 - PID 1 启动时间
        Ok(current_time - pid1_start_time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collector_new() {
        let collector = Collector::new(false);
        assert!(!collector.container_mode);

        let collector = Collector::new(true);
        assert!(collector.container_mode);
    }

    #[test]
    fn test_collect_standard_mode() {
        let collector = Collector::new(false);
        let result = collector.collect();
        assert!(result.is_ok());

        let info = result.unwrap();
        assert!(info.uptime_secs > 0.0);
        assert!(info.boot_time > 946684800); // 2000年之后
        assert!(info.load1 >= 0.0);
        assert!(info.load5 >= 0.0);
        assert!(info.load15 >= 0.0);
    }

    #[test]
    fn test_get_uptime() {
        let collector = Collector::new(false);
        let result = collector.get_uptime();
        assert!(result.is_ok());

        let uptime = result.unwrap();
        assert!(uptime > 0.0);
        assert!(uptime.is_finite());
    }

    #[test]
    fn test_get_boot_time() {
        let collector = Collector::new(false);
        let result = collector.get_boot_time();
        assert!(result.is_ok());

        let boot_time = result.unwrap();
        assert!(boot_time > 946684800); // 2000年之后
    }

    #[test]
    fn test_get_user_count() {
        let collector = Collector::new(false);
        let result = collector.get_user_count();
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_load_average() {
        let collector = Collector::new(false);
        let result = collector.get_load_average();
        assert!(result.is_ok());

        let (load1, load5, load15) = result.unwrap();
        assert!(load1 >= 0.0);
        assert!(load5 >= 0.0);
        assert!(load15 >= 0.0);
        assert!(load1.is_finite());
        assert!(load5.is_finite());
        assert!(load15.is_finite());
    }

    #[test]
    fn test_container_mode() {
        let collector = Collector::new(true);
        let result = collector.get_uptime();
        // 即使在非容器环境中，也应该能够获取运行时间
        assert!(result.is_ok());
        assert!(result.unwrap() > 0.0);
    }

    #[test]
    fn test_uptime_info_fields() {
        let collector = Collector::new(false);
        let info = collector.collect().unwrap();

        // 验证所有字段都有合理的值
        assert!(info.uptime_secs > 0.0);
        assert!(info.boot_time > 0);
        assert!(info.load1.is_finite());
        assert!(info.load5.is_finite());
        assert!(info.load15.is_finite());
    }
}
