//! 数据采集模块
//!
//! 提供用户会话和系统信息的采集功能。

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::error::WError;
use crate::types::{SystemInfo, UserSession};

/// utmp 条目，从 libc::utmpx 解析得到
#[derive(Clone, Debug)]
pub struct UtmpEntry {
    /// 用户名
    pub user: String,
    /// 终端设备名（不含 /dev/ 前缀）
    pub line: String,
    /// 远程主机名或 IP
    pub host: String,
    /// 登录时间（Unix 时间戳秒）
    pub tv_sec: i64,
    /// 登录时间（微秒部分）
    pub tv_usec: i64,
}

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

    /// 读取 utmp 文件获取登录用户信息
    ///
    /// 使用 libc 的 utmpx API 读取 /var/run/utmp 或 /run/utmp，
    /// 返回所有 USER_PROCESS 类型的条目。
    pub fn read_utmp(&self) -> Result<Vec<UtmpEntry>, WError> {
        let mut entries = Vec::new();

        // SAFETY: 使用 libc 的 utmpx API 读取 utmp 文件
        // setutxent/getutxent/endutxent 是线程不安全的，但在单线程环境中使用是安全的
        unsafe {
            // 重置 utmp 文件指针到开头
            libc::setutxent();

            loop {
                let entry = libc::getutxent();
                if entry.is_null() {
                    break;
                }

                let ut = &*entry;

                // 只处理 USER_PROCESS 类型的条目（表示登录用户）
                if ut.ut_type != libc::USER_PROCESS {
                    continue;
                }

                // 从 C 字符串转换为 Rust String
                let user = cstr_to_string(&ut.ut_user);
                let line = cstr_to_string(&ut.ut_line);
                let host = cstr_to_string(&ut.ut_host);

                // 获取登录时间
                let tv_sec = ut.ut_tv.tv_sec as i64;
                let tv_usec = ut.ut_tv.tv_usec as i64;

                entries.push(UtmpEntry {
                    user,
                    line,
                    host,
                    tv_sec,
                    tv_usec,
                });
            }

            // 关闭 utmp 文件
            libc::endutxent();
        }

        Ok(entries)
    }
}

/// 将 C 字符数组转换为 Rust String
///
/// 处理 null 终止符，并截断到第一个 null 字节
fn cstr_to_string(chars: &[libc::c_char]) -> String {
    // 找到第一个 null 字节的位置
    let len = chars.iter().position(|&c| c == 0).unwrap_or(chars.len());

    // 将 c_char 数组转换为 u8 切片
    // 在 Linux 上 c_char 是 i8，需要转换为 u8
    #[allow(clippy::unnecessary_cast)]
    let bytes: Vec<u8> = chars[..len].iter().map(|&c| c as u8).collect();

    // 转换为 String，无效 UTF-8 字符替换为 ?
    String::from_utf8_lossy(&bytes).into_owned()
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

    #[test]
    fn test_read_utmp() {
        let collector = SessionCollector::new();
        let entries = collector.read_utmp();
        assert!(entries.is_ok());

        // 验证返回的条目结构正确
        let entries = entries.unwrap();
        for entry in &entries {
            // 用户名不应为空
            assert!(!entry.user.is_empty(), "用户名不应为空");
            // 终端名不应为空
            assert!(!entry.line.is_empty(), "终端名不应为空");
            // 登录时间应该是合理的（2000年之后）
            assert!(entry.tv_sec > 946684800, "登录时间应该在 2000 年之后");
        }
    }

    #[test]
    fn test_read_utmp_entry_fields() {
        let collector = SessionCollector::new();
        let entries = collector.read_utmp().unwrap();

        // 如果有登录用户，验证字段格式
        if let Some(entry) = entries.first() {
            // 用户名应该是有效的（不含 null 字符）
            assert!(!entry.user.contains('\0'));
            // 终端名应该是有效的（不含 null 字符）
            assert!(!entry.line.contains('\0'));
            // host 可以为空（本地登录），但不应含 null 字符
            assert!(!entry.host.contains('\0'));
        }
    }

    #[test]
    fn test_cstr_to_string_basic() {
        let chars: [libc::c_char; 8] = [
            b'h' as libc::c_char,
            b'e' as libc::c_char,
            b'l' as libc::c_char,
            b'l' as libc::c_char,
            b'o' as libc::c_char,
            0,
            0,
            0,
        ];
        let result = cstr_to_string(&chars);
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_cstr_to_string_empty() {
        let chars: [libc::c_char; 4] = [0, 0, 0, 0];
        let result = cstr_to_string(&chars);
        assert_eq!(result, "");
    }

    #[test]
    fn test_cstr_to_string_full() {
        let chars: [libc::c_char; 4] = [
            b'a' as libc::c_char,
            b'b' as libc::c_char,
            b'c' as libc::c_char,
            b'd' as libc::c_char,
        ];
        let result = cstr_to_string(&chars);
        assert_eq!(result, "abcd");
    }
}
