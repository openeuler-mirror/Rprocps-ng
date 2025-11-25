/// 系统数据模块
/// 负责从系统获取运行时间、用户数和负载信息

use std::fs;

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
        let uptime_secs = Self::get_system_uptime();
        let users = Self::count_users();
        let load_avg = Self::read_loadavg();
        
        Self {
            uptime_secs,
            users,
            load_avg,
        }
    }
    
    /// 获取系统运行时间（秒）
    pub fn get_system_uptime() -> f64 {
        fs::read_to_string("/proc/uptime")
            .ok()
            .and_then(|content| {
                content.split_whitespace()
                    .next()
                    .and_then(|s| s.parse::<f64>().ok())
            })
            .unwrap_or(0.0)
    }
    
    /// 获取容器运行时间（秒）
    pub fn get_container_uptime() -> Option<f64> {
        // 尝试从容器特定的位置读取
        fs::read_to_string("/proc/1/stat")
            .ok()
            .and_then(|content| {
                // 解析 stat 文件获取进程启动时间
                let parts: Vec<&str> = content.split_whitespace().collect();
                if parts.len() > 21 {
                    parts[21].parse::<u64>().ok().map(|start_time| {
                        let hz = Self::get_hz();
                        let uptime = Self::get_system_uptime();
                        uptime - (start_time as f64 / hz as f64)
                    })
                } else {
                    None
                }
            })
    }
    
    /// 获取系统启动时间（Unix 时间戳）
    pub fn get_boot_time() -> u64 {
        fs::read_to_string("/proc/stat")
            .ok()
            .and_then(|content| {
                for line in content.lines() {
                    if line.starts_with("btime ") {
                        return line.split_whitespace()
                            .nth(1)
                            .and_then(|s| s.parse::<u64>().ok());
                    }
                }
                None
            })
            .unwrap_or(0)
    }
    
    /// 根据配置获取实际使用的运行时间
    pub fn get_uptime(use_container: bool, fallback: f64) -> f64 {
        if use_container {
            Self::get_container_uptime().unwrap_or(fallback)
        } else {
            fallback
        }
    }
    
    /// 读取负载平均值
    fn read_loadavg() -> (f64, f64, f64) {
        fs::read_to_string("/proc/loadavg")
            .ok()
            .and_then(|content| {
                let parts: Vec<&str> = content.split_whitespace().collect();
                if parts.len() >= 3 {
                    let av1 = parts[0].parse::<f64>().ok()?;
                    let av5 = parts[1].parse::<f64>().ok()?;
                    let av15 = parts[2].parse::<f64>().ok()?;
                    Some((av1, av5, av15))
                } else {
                    None
                }
            })
            .unwrap_or((0.0, 0.0, 0.0))
    }
    
    /// 统计登录用户数
    fn count_users() -> u32 {
        // 读取 /var/run/utmp 或 /run/utmp
        let utmp_paths = ["/var/run/utmp", "/run/utmp"];
        
        for path in &utmp_paths {
            if let Ok(metadata) = fs::metadata(path) {
                // utmp 记录大小通常是 384 字节
                let record_size = 384;
                let count = (metadata.len() / record_size) as u32;
                if count > 0 {
                    return count;
                }
            }
        }
        
        // 如果无法读取 utmp，尝试通过 /proc 统计
        0
    }
    
    /// 获取系统 HZ 值
    fn get_hz() -> u64 {
        // 大多数系统使用 100 HZ
        100
    }
    
    /// 检查是否在容器环境中
    pub fn container_env_enabled() -> bool {
        // 检查常见的容器环境标识
        std::env::var("container").is_ok() ||
        fs::metadata("/.dockerenv").is_ok() ||
        fs::read_to_string("/proc/1/cgroup")
            .ok()
            .map(|content| content.contains("docker") || content.contains("lxc"))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_data_fetch() {
        let data = SystemData::fetch();
        assert!(data.uptime_secs >= 0.0);
        assert!(data.load_avg.0.is_finite());
        assert!(data.load_avg.1.is_finite());
        assert!(data.load_avg.2.is_finite());
    }

    #[test]
    fn test_get_system_uptime() {
        let uptime = SystemData::get_system_uptime();
        assert!(uptime >= 0.0);
        assert!(uptime.is_finite());
    }

    #[test]
    fn test_get_boot_time() {
        let boot_time = SystemData::get_boot_time();
        assert!(boot_time >= 946684800); // 2000-01-01
    }

    #[test]
    fn test_get_uptime_without_container() {
        let sys_uptime = SystemData::get_system_uptime();
        let uptime = SystemData::get_uptime(false, sys_uptime);
        assert_eq!(uptime, sys_uptime);
    }
}