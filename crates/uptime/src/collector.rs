//! 数据采集模块
//!
//! 通过 libproc 采集系统运行时间、用户数和负载信息。

use crate::error::Result;
use crate::types::UptimeInfo;

/// 数据采集器
///
/// 负责从系统采集 uptime 工具需要的所有数据。
#[derive(Default)]
pub struct Collector {}

impl Collector {
    /// 创建新的采集器
    ///
    /// # 示例
    ///
    /// ```rust
    /// use uptime::collector::Collector;
    ///
    /// let collector = Collector::new();
    /// ```
    pub fn new() -> Self {
        Self {}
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
    /// let collector = Collector::new();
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
    fn get_uptime(&self) -> Result<f64> {
        let uptime_data = libproc::read_uptime()?;
        Ok(uptime_data.uptime.as_secs_f64())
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collector_new() {
        let _collector = Collector::new();
    }

    #[test]
    fn test_collect_standard_mode() {
        let collector = Collector::new();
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
        let collector = Collector::new();
        let result = collector.get_uptime();
        assert!(result.is_ok());

        let uptime = result.unwrap();
        assert!(uptime > 0.0);
        assert!(uptime.is_finite());
    }

    #[test]
    fn test_get_boot_time() {
        let collector = Collector::new();
        let result = collector.get_boot_time();
        assert!(result.is_ok());

        let boot_time = result.unwrap();
        assert!(boot_time > 946684800); // 2000年之后
    }

    #[test]
    fn test_get_user_count() {
        let collector = Collector::new();
        let result = collector.get_user_count();
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_load_average() {
        let collector = Collector::new();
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
    fn test_uptime_info_fields() {
        let collector = Collector::new();
        let info = collector.collect().unwrap();

        // 验证所有字段都有合理的值
        assert!(info.uptime_secs > 0.0);
        assert!(info.boot_time > 0);
        assert!(info.load1.is_finite());
        assert!(info.load5.is_finite());
        assert!(info.load15.is_finite());
    }
}
