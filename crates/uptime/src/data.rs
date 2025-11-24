/// 系统数据模块
/// 负责从系统获取运行时间、用户数和负载信息

/// 系统数据结构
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
    fn test_get_system_uptime() {
        let uptime = SystemData::get_system_uptime();
        assert!(uptime >= 0.0);
    }
}