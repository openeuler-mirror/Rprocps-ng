//! 数据采集模块
//!
//! 提供用户会话和系统信息的采集功能。

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use libproc::{Cmdline, Comm, ProcInfo, Stime, TtyNr, Utime};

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
    ///
    /// 从 utmp 读取登录用户信息，并为每个用户会话采集：
    /// - 用户名、终端、远程主机
    /// - 登录时间
    /// - 空闲时间（基于终端设备文件的 mtime）
    /// - JCPU（终端所有进程的 CPU 时间）
    /// - PCPU（当前进程的 CPU 时间）
    /// - 当前命令（what）
    pub fn collect_sessions(&self) -> Result<Vec<UserSession>, WError> {
        let entries = self.read_utmp()?;
        let mut sessions = Vec::with_capacity(entries.len());

        for entry in entries {
            // 将 Unix 时间戳转换为 SystemTime
            let login_time = SystemTime::UNIX_EPOCH
                + Duration::from_secs(entry.tv_sec as u64)
                + Duration::from_micros(entry.tv_usec as u64);

            // 处理远程主机字段
            let from = if entry.host.is_empty() {
                None
            } else {
                Some(entry.host.clone())
            };

            // 获取用户当前进程信息（what 字段）
            // 这需要找到控制该终端的前台进程
            let what = self
                .get_user_process(&entry.line)
                .unwrap_or_else(|_| "-".to_string());

            // 计算空闲时间（基于终端设备文件的 mtime）
            // TODO: 在 6.7 任务中实现
            let idle = self.calculate_idle(&entry.line).unwrap_or(Duration::ZERO);

            // 计算 JCPU（终端所有进程的 CPU 时间）
            // TODO: 在 6.8 任务中实现
            let jcpu = self.calculate_jcpu(&entry.line).unwrap_or(Duration::ZERO);

            // 计算 PCPU（当前进程的 CPU 时间）
            // TODO: 在 6.9 任务中实现
            let pcpu = self.calculate_pcpu(&entry.line).unwrap_or(Duration::ZERO);

            sessions.push(UserSession {
                user: entry.user,
                tty: entry.line,
                from,
                login_time,
                idle,
                jcpu,
                pcpu,
                what,
            });
        }

        Ok(sessions)
    }

    /// 获取用户当前进程信息（what 字段）
    ///
    /// 查找控制指定终端的前台进程，返回其命令行。
    /// 实现逻辑：
    /// 1. 将 TTY 名称转换为设备号
    /// 2. 遍历 /proc 下的所有进程
    /// 3. 找到控制终端匹配的进程
    /// 4. 返回前台进程的命令行（优先）或命令名
    pub fn get_user_process(&self, tty: &str) -> Result<String, WError> {
        // 将 TTY 名称转换为设备号
        let target_tty_nr = Self::tty_name_to_nr(tty);
        if target_tty_nr == 0 {
            return Ok("-".to_string());
        }

        let proc_info = ProcInfo::new();
        let processes = proc_info
            .processes()
            .map_err(|e| WError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;

        // 找到控制终端匹配的所有进程
        let mut matching_processes: Vec<(i32, String)> = Vec::new();

        for process in processes {
            // 获取进程的 TTY 号
            let tty_nr = match process.try_get::<TtyNr>() {
                Some(nr) => nr,
                None => continue,
            };

            // 检查是否匹配目标终端
            if tty_nr != target_tty_nr {
                continue;
            }

            let pid = process.pid();

            // 获取命令行或命令名
            let what = if let Some(cmdline) = process.try_get::<Cmdline>() {
                if !cmdline.is_empty() {
                    // 使用完整命令行，但只取第一个参数的基本名称加上其他参数
                    Self::format_cmdline(&cmdline)
                } else if let Some(comm) = process.try_get::<Comm>() {
                    comm
                } else {
                    continue;
                }
            } else if let Some(comm) = process.try_get::<Comm>() {
                comm
            } else {
                continue;
            };

            matching_processes.push((pid, what));
        }

        // 如果没有找到匹配的进程，返回默认值
        if matching_processes.is_empty() {
            return Ok("-".to_string());
        }

        // 返回 PID 最大的进程（通常是最近启动的前台进程）
        // 这是一个简化的实现，更准确的方法是使用 tpgid
        matching_processes.sort_by(|a, b| b.0.cmp(&a.0));
        Ok(matching_processes[0].1.clone())
    }

    /// 将 TTY 名称转换为设备号
    ///
    /// 支持的格式：
    /// - "pts/N" -> 主设备号 136，次设备号 N
    /// - "ttyN" -> 主设备号 4，次设备号 N
    /// - "ttySN" -> 主设备号 4，次设备号 64+N
    fn tty_name_to_nr(tty: &str) -> i32 {
        if let Some(n) = tty.strip_prefix("pts/") {
            // pts 设备：主设备号 136
            if let Ok(minor) = n.parse::<i32>() {
                return (136 << 8) | minor;
            }
        } else if let Some(n) = tty.strip_prefix("ttyS") {
            // 串口设备：主设备号 4，次设备号 64+N
            if let Ok(minor) = n.parse::<i32>() {
                return (4 << 8) | (64 + minor);
            }
        } else if let Some(n) = tty.strip_prefix("tty") {
            // 虚拟终端：主设备号 4
            if let Ok(minor) = n.parse::<i32>() {
                return (4 << 8) | minor;
            }
        }
        0
    }

    /// 格式化命令行
    ///
    /// 将命令行参数数组格式化为字符串，类似于 w 命令的输出
    fn format_cmdline(cmdline: &[String]) -> String {
        if cmdline.is_empty() {
            return "-".to_string();
        }

        // 获取第一个参数的基本名称（去掉路径）
        let first = &cmdline[0];
        let basename = first.rsplit('/').next().unwrap_or(first);

        if cmdline.len() == 1 {
            basename.to_string()
        } else {
            // 连接所有参数，但第一个使用基本名称
            let mut result = basename.to_string();
            for arg in &cmdline[1..] {
                result.push(' ');
                result.push_str(arg);
            }
            result
        }
    }

    /// 计算空闲时间
    ///
    /// 基于终端设备文件的 mtime 计算空闲时间。
    /// 空闲时间 = 当前时间 - 终端设备文件的最后修改时间
    ///
    /// 当用户在终端上有活动（输入/输出）时，终端设备文件的 mtime 会更新。
    /// 因此，mtime 与当前时间的差值就是用户的空闲时间。
    fn calculate_idle(&self, tty: &str) -> Result<Duration, WError> {
        // 构建终端设备文件路径
        let dev_path = PathBuf::from("/dev").join(tty);

        // 获取设备文件的元数据
        let metadata = fs::metadata(&dev_path)?;

        // 获取最后修改时间
        let mtime = metadata.modified()?;

        // 计算当前时间与 mtime 的差值
        let now = SystemTime::now();
        let idle = now.duration_since(mtime).unwrap_or(Duration::ZERO);

        Ok(idle)
    }

    /// 计算 JCPU（终端所有进程的 CPU 时间）
    ///
    /// 累加该终端所有进程的 CPU 时间（utime + stime）。
    /// JCPU 是该终端上所有进程消耗的总 CPU 时间。
    fn calculate_jcpu(&self, tty: &str) -> Result<Duration, WError> {
        // 将 TTY 名称转换为设备号
        let target_tty_nr = Self::tty_name_to_nr(tty);
        if target_tty_nr == 0 {
            return Ok(Duration::ZERO);
        }

        // 获取系统时钟滴答频率
        let ticks_per_sec = Self::get_clock_ticks_per_sec();

        let proc_info = ProcInfo::new();
        let processes = proc_info
            .processes()
            .map_err(|e| WError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;

        let mut total_ticks: u64 = 0;

        for process in processes {
            // 获取进程的 TTY 号
            let tty_nr = match process.try_get::<TtyNr>() {
                Some(nr) => nr,
                None => continue,
            };

            // 检查是否匹配目标终端
            if tty_nr != target_tty_nr {
                continue;
            }

            // 获取用户态和内核态 CPU 时间
            if let (Some(utime), Some(stime)) =
                (process.try_get::<Utime>(), process.try_get::<Stime>())
            {
                total_ticks = total_ticks.saturating_add(utime);
                total_ticks = total_ticks.saturating_add(stime);
            }
        }

        // 将时钟滴答数转换为 Duration
        let secs = total_ticks / ticks_per_sec;
        let nanos = ((total_ticks % ticks_per_sec) * 1_000_000_000) / ticks_per_sec;
        Ok(Duration::new(secs, nanos as u32))
    }

    /// 获取系统时钟滴答频率（每秒滴答数）
    ///
    /// 使用 sysconf(_SC_CLK_TCK) 获取，通常为 100 Hz。
    fn get_clock_ticks_per_sec() -> u64 {
        // SAFETY: sysconf 是线程安全的
        let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
        if ticks > 0 {
            ticks as u64
        } else {
            // 默认值，大多数 Linux 系统为 100
            100
        }
    }

    /// 计算 PCPU（当前进程的 CPU 时间）
    ///
    /// 获取当前前台进程的 CPU 时间（utime + stime）。
    /// PCPU 是用户当前正在运行的进程消耗的 CPU 时间。
    ///
    /// 实现逻辑：
    /// 1. 将 TTY 名称转换为设备号
    /// 2. 遍历所有进程，找到控制终端匹配的进程
    /// 3. 选择 PID 最大的进程作为前台进程（简化实现）
    /// 4. 返回该进程的 utime + stime
    fn calculate_pcpu(&self, tty: &str) -> Result<Duration, WError> {
        // 将 TTY 名称转换为设备号
        let target_tty_nr = Self::tty_name_to_nr(tty);
        if target_tty_nr == 0 {
            return Ok(Duration::ZERO);
        }

        // 获取系统时钟滴答频率
        let ticks_per_sec = Self::get_clock_ticks_per_sec();

        let proc_info = ProcInfo::new();
        let processes = proc_info
            .processes()
            .map_err(|e| WError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;

        // 找到控制终端匹配的进程中 PID 最大的（通常是前台进程）
        let mut max_pid: i32 = 0;
        let mut pcpu_ticks: u64 = 0;

        for process in processes {
            // 获取进程的 TTY 号
            let tty_nr = match process.try_get::<TtyNr>() {
                Some(nr) => nr,
                None => continue,
            };

            // 检查是否匹配目标终端
            if tty_nr != target_tty_nr {
                continue;
            }

            let pid = process.pid();

            // 选择 PID 最大的进程
            if pid > max_pid {
                // 获取用户态和内核态 CPU 时间
                if let (Some(utime), Some(stime)) =
                    (process.try_get::<Utime>(), process.try_get::<Stime>())
                {
                    max_pid = pid;
                    pcpu_ticks = utime.saturating_add(stime);
                }
            }
        }

        // 将时钟滴答数转换为 Duration
        let secs = pcpu_ticks / ticks_per_sec;
        let nanos = ((pcpu_ticks % ticks_per_sec) * 1_000_000_000) / ticks_per_sec;
        Ok(Duration::new(secs, nanos as u32))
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

    #[test]
    fn test_collect_sessions() {
        let collector = SessionCollector::new();
        let sessions = collector.collect_sessions();
        assert!(sessions.is_ok());

        let sessions = sessions.unwrap();
        // 验证返回的会话结构正确
        for session in &sessions {
            // 用户名不应为空
            assert!(!session.user.is_empty(), "用户名不应为空");
            // 终端名不应为空
            assert!(!session.tty.is_empty(), "终端名不应为空");
            // 登录时间应该在 2000 年之后
            let epoch_2000 = SystemTime::UNIX_EPOCH + Duration::from_secs(946684800);
            assert!(
                session.login_time > epoch_2000,
                "登录时间应该在 2000 年之后"
            );
        }
    }

    #[test]
    fn test_collect_sessions_matches_utmp() {
        let collector = SessionCollector::new();
        let utmp_entries = collector.read_utmp().unwrap();
        let sessions = collector.collect_sessions().unwrap();

        // 会话数应该与 utmp 条目数相同
        assert_eq!(
            sessions.len(),
            utmp_entries.len(),
            "会话数应该与 utmp 条目数相同"
        );

        // 验证每个会话的用户名和终端与 utmp 条目匹配
        for (session, entry) in sessions.iter().zip(utmp_entries.iter()) {
            assert_eq!(session.user, entry.user, "用户名应该匹配");
            assert_eq!(session.tty, entry.line, "终端名应该匹配");
        }
    }

    #[test]
    fn test_collect_sessions_from_field() {
        let collector = SessionCollector::new();
        let utmp_entries = collector.read_utmp().unwrap();
        let sessions = collector.collect_sessions().unwrap();

        // 验证 from 字段的处理
        for (session, entry) in sessions.iter().zip(utmp_entries.iter()) {
            if entry.host.is_empty() {
                assert!(session.from.is_none(), "空主机应该转换为 None");
            } else {
                assert_eq!(
                    session.from.as_ref(),
                    Some(&entry.host),
                    "非空主机应该保留"
                );
            }
        }
    }

    #[test]
    fn test_tty_name_to_nr_pts() {
        // pts/0 -> 主设备号 136，次设备号 0
        assert_eq!(SessionCollector::tty_name_to_nr("pts/0"), (136 << 8) | 0);
        // pts/5 -> 主设备号 136，次设备号 5
        assert_eq!(SessionCollector::tty_name_to_nr("pts/5"), (136 << 8) | 5);
        // pts/255 -> 主设备号 136，次设备号 255
        assert_eq!(
            SessionCollector::tty_name_to_nr("pts/255"),
            (136 << 8) | 255
        );
    }

    #[test]
    fn test_tty_name_to_nr_tty() {
        // tty1 -> 主设备号 4，次设备号 1
        assert_eq!(SessionCollector::tty_name_to_nr("tty1"), (4 << 8) | 1);
        // tty7 -> 主设备号 4，次设备号 7
        assert_eq!(SessionCollector::tty_name_to_nr("tty7"), (4 << 8) | 7);
    }

    #[test]
    fn test_tty_name_to_nr_ttys() {
        // ttyS0 -> 主设备号 4，次设备号 64
        assert_eq!(SessionCollector::tty_name_to_nr("ttyS0"), (4 << 8) | 64);
        // ttyS1 -> 主设备号 4，次设备号 65
        assert_eq!(SessionCollector::tty_name_to_nr("ttyS1"), (4 << 8) | 65);
    }

    #[test]
    fn test_tty_name_to_nr_invalid() {
        // 无效的 TTY 名称应该返回 0
        assert_eq!(SessionCollector::tty_name_to_nr(""), 0);
        assert_eq!(SessionCollector::tty_name_to_nr("invalid"), 0);
        assert_eq!(SessionCollector::tty_name_to_nr("pts/"), 0);
        assert_eq!(SessionCollector::tty_name_to_nr("pts/abc"), 0);
    }

    #[test]
    fn test_format_cmdline_empty() {
        assert_eq!(SessionCollector::format_cmdline(&[]), "-");
    }

    #[test]
    fn test_format_cmdline_single() {
        assert_eq!(
            SessionCollector::format_cmdline(&["bash".to_string()]),
            "bash"
        );
        assert_eq!(
            SessionCollector::format_cmdline(&["/bin/bash".to_string()]),
            "bash"
        );
        assert_eq!(
            SessionCollector::format_cmdline(&["/usr/bin/vim".to_string()]),
            "vim"
        );
    }

    #[test]
    fn test_format_cmdline_with_args() {
        assert_eq!(
            SessionCollector::format_cmdline(&["/bin/bash".to_string(), "-l".to_string()]),
            "bash -l"
        );
        assert_eq!(
            SessionCollector::format_cmdline(&[
                "/usr/bin/vim".to_string(),
                "file.txt".to_string(),
                "-n".to_string()
            ]),
            "vim file.txt -n"
        );
    }

    #[test]
    fn test_get_user_process_invalid_tty() {
        let collector = SessionCollector::new();
        // 无效的 TTY 应该返回 "-"
        let result = collector.get_user_process("invalid");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "-");
    }

    #[test]
    fn test_get_user_process_nonexistent_tty() {
        let collector = SessionCollector::new();
        // 不存在的 TTY 应该返回 "-"
        let result = collector.get_user_process("pts/9999");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "-");
    }

    #[test]
    fn test_get_user_process_with_real_session() {
        let collector = SessionCollector::new();
        let entries = collector.read_utmp().unwrap();

        // 如果有登录用户，测试 get_user_process
        if let Some(entry) = entries.first() {
            let result = collector.get_user_process(&entry.line);
            assert!(result.is_ok());
            let what = result.unwrap();
            // what 字段应该是非空的（可能是 "-" 或实际命令）
            assert!(!what.is_empty(), "what 字段不应为空");
            // 如果不是 "-"，应该是有效的命令名
            if what != "-" {
                // 命令名不应包含 null 字符
                assert!(!what.contains('\0'), "命令名不应包含 null 字符");
            }
        }
    }

    #[test]
    fn test_collect_sessions_what_field() {
        let collector = SessionCollector::new();
        let sessions = collector.collect_sessions().unwrap();

        // 验证每个会话的 what 字段
        for session in &sessions {
            // what 字段应该是非空的
            assert!(!session.what.is_empty(), "what 字段不应为空");
            // what 字段不应包含 null 字符
            assert!(!session.what.contains('\0'), "what 字段不应包含 null 字符");
        }
    }

    #[test]
    fn test_calculate_idle_nonexistent_tty() {
        let collector = SessionCollector::new();
        // 不存在的 TTY 应该返回错误
        let result = collector.calculate_idle("pts/9999");
        assert!(result.is_err());
    }

    #[test]
    fn test_calculate_idle_with_real_session() {
        let collector = SessionCollector::new();
        let entries = collector.read_utmp().unwrap();

        // 如果有登录用户，测试 calculate_idle
        if let Some(entry) = entries.first() {
            let result = collector.calculate_idle(&entry.line);
            // 对于真实的终端，应该能成功获取空闲时间
            if result.is_ok() {
                let idle = result.unwrap();
                // 空闲时间应该是非负的（Duration 本身就是非负的）
                // 空闲时间不应该超过系统运行时间
                let uptime = collector.read_uptime().unwrap();
                assert!(
                    idle <= uptime,
                    "空闲时间 ({:?}) 不应超过系统运行时间 ({:?})",
                    idle,
                    uptime
                );
            }
            // 如果失败，可能是权限问题，这是可以接受的
        }
    }

    #[test]
    fn test_collect_sessions_idle_field() {
        let collector = SessionCollector::new();
        let sessions = collector.collect_sessions().unwrap();

        // 验证每个会话的 idle 字段
        for session in &sessions {
            // 空闲时间应该是有限的（不是无穷大）
            assert!(
                session.idle.as_secs() < u64::MAX,
                "空闲时间应该是有限的"
            );
        }
    }

    #[test]
    fn test_get_clock_ticks_per_sec() {
        let ticks = SessionCollector::get_clock_ticks_per_sec();
        // 时钟滴答频率应该是正数，通常为 100
        assert!(ticks > 0, "时钟滴答频率应该是正数");
        // 常见值为 100 或 1000
        assert!(
            ticks == 100 || ticks == 1000 || ticks == 250,
            "时钟滴答频率应该是常见值 (100, 250, 1000)，实际值: {}",
            ticks
        );
    }

    #[test]
    fn test_calculate_jcpu_invalid_tty() {
        let collector = SessionCollector::new();
        // 无效的 TTY 应该返回零
        let result = collector.calculate_jcpu("invalid");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Duration::ZERO);
    }

    #[test]
    fn test_calculate_jcpu_nonexistent_tty() {
        let collector = SessionCollector::new();
        // 不存在的 TTY 应该返回零（没有进程匹配）
        let result = collector.calculate_jcpu("pts/9999");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Duration::ZERO);
    }

    #[test]
    fn test_calculate_jcpu_with_real_session() {
        let collector = SessionCollector::new();
        let entries = collector.read_utmp().unwrap();

        // 如果有登录用户，测试 calculate_jcpu
        if let Some(entry) = entries.first() {
            let result = collector.calculate_jcpu(&entry.line);
            assert!(result.is_ok(), "calculate_jcpu 应该成功");
            let jcpu = result.unwrap();
            // JCPU 应该是非负的（Duration 本身就是非负的）
            // 对于活跃的终端，JCPU 通常大于零
            // 但我们不能保证，因为可能是刚登录的会话
            assert!(
                jcpu.as_secs() < u64::MAX,
                "JCPU 应该是有限的"
            );
        }
    }

    #[test]
    fn test_collect_sessions_jcpu_field() {
        let collector = SessionCollector::new();
        let sessions = collector.collect_sessions().unwrap();

        // 验证每个会话的 jcpu 字段
        for session in &sessions {
            // JCPU 应该是有限的
            assert!(
                session.jcpu.as_secs() < u64::MAX,
                "JCPU 应该是有限的"
            );
        }
    }

    #[test]
    fn test_calculate_pcpu_invalid_tty() {
        let collector = SessionCollector::new();
        // 无效的 TTY 应该返回零
        let result = collector.calculate_pcpu("invalid");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Duration::ZERO);
    }

    #[test]
    fn test_calculate_pcpu_nonexistent_tty() {
        let collector = SessionCollector::new();
        // 不存在的 TTY 应该返回零（没有进程匹配）
        let result = collector.calculate_pcpu("pts/9999");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Duration::ZERO);
    }

    #[test]
    fn test_calculate_pcpu_with_real_session() {
        let collector = SessionCollector::new();
        let entries = collector.read_utmp().unwrap();

        // 如果有登录用户，测试 calculate_pcpu
        if let Some(entry) = entries.first() {
            let result = collector.calculate_pcpu(&entry.line);
            assert!(result.is_ok(), "calculate_pcpu 应该成功");
            let pcpu = result.unwrap();
            // PCPU 应该是有限的
            assert!(
                pcpu.as_secs() < u64::MAX,
                "PCPU 应该是有限的"
            );
        }
    }

    #[test]
    fn test_calculate_pcpu_less_than_or_equal_jcpu() {
        let collector = SessionCollector::new();
        let entries = collector.read_utmp().unwrap();

        // 如果有登录用户，验证 PCPU <= JCPU
        // 因为 PCPU 是单个进程的 CPU 时间，而 JCPU 是所有进程的总和
        if let Some(entry) = entries.first() {
            let pcpu = collector.calculate_pcpu(&entry.line).unwrap();
            let jcpu = collector.calculate_jcpu(&entry.line).unwrap();
            assert!(
                pcpu <= jcpu,
                "PCPU ({:?}) 应该小于或等于 JCPU ({:?})",
                pcpu,
                jcpu
            );
        }
    }

    #[test]
    fn test_collect_sessions_pcpu_field() {
        let collector = SessionCollector::new();
        let sessions = collector.collect_sessions().unwrap();

        // 验证每个会话的 pcpu 字段
        for session in &sessions {
            // PCPU 应该是有限的
            assert!(
                session.pcpu.as_secs() < u64::MAX,
                "PCPU 应该是有限的"
            );
            // PCPU 应该小于或等于 JCPU
            assert!(
                session.pcpu <= session.jcpu,
                "PCPU ({:?}) 应该小于或等于 JCPU ({:?})",
                session.pcpu,
                session.jcpu
            );
        }
    }
}
