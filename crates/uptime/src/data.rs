/// 系统数据模块
/// 负责从系统获取运行时间、用户数和负载信息

/// 系统数据结构
#[derive(Debug)]
pub struct SystemData {
    /// 系统运行时间（秒）
    pub uptime_secs: f64,
    /// 当前登录用户数
    pub users: u32,
    /// 负载平均值 (1分钟, 5分钟, 15分钟)
    pub load_avg: (f64, f64, f64),
}

impl SystemData {
    /// 从系统获取所有数据
    pub fn fetch() -> Self {
        let uptime_secs = libproc::read_uptime()
            .map(|u| u.uptime_secs)
            .unwrap_or(0.0);
        
        let users = libproc::users().unwrap_or_default();
        
        let load_avg = libproc::read_loadavg()
            .map(|l| (l.av1, l.av5, l.av15))
            .unwrap_or((0.0, 0.0, 0.0));
        
        Self {
            uptime_secs,
            users,
            load_avg,
        }
    }
    
    /// 获取系统运行时间（秒）
    pub fn get_system_uptime() -> f64 {
        libproc::read_uptime()
            .map(|u| u.uptime_secs)
            .unwrap_or(0.0)
    }
    
    /// 获取容器运行时间（秒）
    pub fn get_container_uptime() -> Option<f64> {
        libproc::read_container_uptime().ok()
    }
    
    /// 获取系统启动时间（Unix 时间戳）
    pub fn get_boot_time() -> u64 {
        libproc::read_btime().unwrap_or_default()
    }
    
    /// 根据配置获取实际使用的运行时间
    /// 
    /// # 参数
    /// * `use_container` - 是否使用容器运行时间
    /// * `fallback` - 容器运行时间不可用时的回退值
    pub fn get_uptime(use_container: bool, fallback: f64) -> f64 {
        if use_container {
            Self::get_container_uptime().unwrap_or(fallback)
        } else {
            fallback
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========== SystemData::fetch 测试 ==========

    #[test]
    fn test_system_data_fetch() {
        let data = SystemData::fetch();
        // 运行时间应该是正数
        assert!(data.uptime_secs >= 0.0);
        // 负载值应该是有限的数字
        assert!(data.load_avg.0.is_finite());
        assert!(data.load_avg.1.is_finite());
        assert!(data.load_avg.2.is_finite());
    }

    #[test]
    fn test_system_data_fetch_uptime_is_finite() {
        let data = SystemData::fetch();
        assert!(data.uptime_secs.is_finite());
    }

    #[test]
    fn test_system_data_fetch_users_count() {
        let data = SystemData::fetch();
        // 用户数应该是合理的范围
        assert!(data.users < 10000); // 不太可能有超过10000个用户
    }

    #[test]
    fn test_system_data_fetch_load_avg_non_negative() {
        let data = SystemData::fetch();
        // 负载平均值通常不应该是负数
        assert!(data.load_avg.0 >= 0.0 || data.load_avg.0.is_nan());
        assert!(data.load_avg.1 >= 0.0 || data.load_avg.1.is_nan());
        assert!(data.load_avg.2 >= 0.0 || data.load_avg.2.is_nan());
    }

    #[test]
    fn test_system_data_fetch_multiple_calls() {
        let data1 = SystemData::fetch();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let data2 = SystemData::fetch();
        
        // 第二次调用的运行时间应该大于等于第一次
        assert!(data2.uptime_secs >= data1.uptime_secs);
    }

    // ========== SystemData::get_system_uptime 测试 ==========

    #[test]
    fn test_get_system_uptime() {
        let uptime = SystemData::get_system_uptime();
        assert!(uptime >= 0.0);
    }

    #[test]
    fn test_get_system_uptime_is_finite() {
        let uptime = SystemData::get_system_uptime();
        assert!(uptime.is_finite());
    }

    #[test]
    fn test_get_system_uptime_reasonable_value() {
        let uptime = SystemData::get_system_uptime();
        // 运行时间应该小于 10 年（315360000 秒）
        assert!(uptime < 315360000.0);
    }

    #[test]
    fn test_get_system_uptime_consistency() {
        let uptime1 = SystemData::get_system_uptime();
        let uptime2 = SystemData::get_system_uptime();
        
        // 两次调用的差异应该很小（小于1秒）
        let diff = (uptime2 - uptime1).abs();
        assert!(diff < 1.0);
    }

    // ========== SystemData::get_container_uptime 测试 ==========

    #[test]
    fn test_get_container_uptime_returns_option() {
        let result = SystemData::get_container_uptime();
        // 应该返回 Some 或 None，不应该 panic
        match result {
            Some(uptime) => assert!(uptime >= 0.0),
            None => {} // 没有容器环境是正常的
        }
    }

    #[test]
    fn test_get_container_uptime_when_available() {
        if let Some(uptime) = SystemData::get_container_uptime() {
            assert!(uptime.is_finite());
            assert!(uptime >= 0.0);
        }
    }

    // ========== SystemData::get_boot_time 测试 ==========

    #[test]
    fn test_get_boot_time() {
        let boot_time = SystemData::get_boot_time();
        // 启动时间应该是一个合理的 Unix 时间戳
        // 应该在 2000-01-01 之后（946684800）
        assert!(boot_time >= 946684800);
    }

    #[test]
    fn test_get_boot_time_before_now() {
        let boot_time = SystemData::get_boot_time();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // 启动时间应该在当前时间之前
        assert!(boot_time <= now);
    }

    #[test]
    fn test_get_boot_time_consistency() {
        let boot_time1 = SystemData::get_boot_time();
        let boot_time2 = SystemData::get_boot_time();
        
        // 启动时间应该是固定的
        assert_eq!(boot_time1, boot_time2);
    }

    // ========== SystemData::get_uptime 测试 ==========

    #[test]
    fn test_get_uptime_without_container() {
        let sys_uptime = SystemData::get_system_uptime();
        let uptime = SystemData::get_uptime(false, sys_uptime);
        
        // 不使用容器时应该返回系统运行时间
        assert_eq!(uptime, sys_uptime);
    }

    #[test]
    fn test_get_uptime_with_container_fallback() {
        let sys_uptime = SystemData::get_system_uptime();
        let uptime = SystemData::get_uptime(true, sys_uptime);
        
        // 应该返回容器运行时间或回退到系统运行时间
        assert!(uptime >= 0.0);
        assert!(uptime.is_finite());
    }

    #[test]
    fn test_get_uptime_fallback_value() {
        let fallback = 12345.0;
        let uptime = SystemData::get_uptime(false, fallback);
        
        // 不使用容器时应该返回 fallback 值
        assert_eq!(uptime, fallback);
    }

    #[test]
    fn test_get_uptime_zero_fallback() {
        let uptime = SystemData::get_uptime(false, 0.0);
        assert_eq!(uptime, 0.0);
    }

    #[test]
    fn test_get_uptime_large_fallback() {
        let large_value = 31536000.0; // 1 year
        let uptime = SystemData::get_uptime(false, large_value);
        assert_eq!(uptime, large_value);
    }

    // ========== 边界值和异常测试 ==========

    #[test]
    fn test_system_data_structure_size() {
        use std::mem::size_of;
        // 确保结构体大小合理
        assert!(size_of::<SystemData>() < 1024);
    }

    #[test]
    fn test_multiple_concurrent_fetches() {
        use std::thread;
        
        let handles: Vec<_> = (0..10)
            .map(|_| {
                thread::spawn(|| {
                    let data = SystemData::fetch();
                    assert!(data.uptime_secs >= 0.0);
                })
            })
            .collect();
        
        for handle in handles {
            handle.join().unwrap();
        }
    }

    #[test]
    fn test_system_data_debug_format() {
        let data = SystemData::fetch();
        let debug_str = format!("{:?}", data);
        // 应该能够正常格式化为调试字符串
        assert!(!debug_str.is_empty());
    }
}