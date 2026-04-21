//! 输出格式化模块
//!
//! 提供 w 命令的输出格式化功能。

use std::time::{Duration, SystemTime};

use crate::types::{OutputFormat, SystemInfo, UserSession};
use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};

/// W 输出格式化器
pub struct WFormatter {
    /// 输出格式
    format: OutputFormat,
    /// 是否显示标题
    show_header: bool,
    /// 是否显示 FROM 字段
    show_from: bool,
    /// 是否显示 IP 地址
    #[allow(dead_code)]
    show_ip: bool,
    /// 是否使用旧格式
    #[allow(dead_code)]
    old_style: bool,
}

impl WFormatter {
    /// 创建新的格式化器
    pub fn new(
        format: OutputFormat,
        show_header: bool,
        show_from: bool,
        show_ip: bool,
        old_style: bool,
    ) -> Self {
        Self {
            format,
            show_header,
            show_from,
            show_ip,
            old_style,
        }
    }

    /// 格式化输出
    ///
    /// 组合标题行、列标题和会话列表，生成完整的输出字符串。
    /// 根据配置决定是否显示标题行和 FROM 字段。
    ///
    /// 注意：当 show_header 为 false 时，同时省略系统信息行和列标题行，
    /// 这与系统 w -h 的行为一致。
    pub fn format(&self, system: &SystemInfo, sessions: &[UserSession]) -> String {
        let mut output = String::new();

        // 添加系统信息标题行和列标题（如果启用）
        if self.show_header {
            output.push_str(&self.format_header(system));
            output.push('\n');
            // 添加列标题
            output.push_str(&self.format_column_header());
            output.push('\n');
        }

        // 添加每个用户会话
        for session in sessions {
            output.push_str(&self.format_session(session));
            output.push('\n');
        }

        output
    }

    /// 格式化标题行（系统运行时间和负载）
    ///
    /// 格式: " HH:MM:SS up X days, HH:MM, N users, load average: X.XX, X.XX, X.XX"
    fn format_header(&self, system: &SystemInfo) -> String {
        let (h, m, s) = Self::get_current_hms();
        let uptime = Self::format_uptime_compact(system.uptime);
        let users = Self::format_users(system.users);
        let load = Self::format_load_avg(system.load_average);

        format!(" {h:02}:{m:02}:{s:02} {uptime},  {users},  {load}")
    }

    /// 获取当前时间的时分秒
    fn get_current_hms() -> (u32, u32, u32) {
        let local: DateTime<Local> = Local::now();
        (local.hour(), local.minute(), local.second())
    }

    /// 格式化运行时间为紧凑格式
    ///
    /// # 示例
    /// - "up 2 days, 3:45"
    /// - "up 1:23"
    /// - "up 5 min"
    fn format_uptime_compact(uptime: std::time::Duration) -> String {
        let secs = uptime.as_secs();

        let days = secs / 86_400;
        let rem = secs % 86_400;
        let hours = rem / 3_600;
        let minutes = (rem % 3_600) / 60;

        if days > 0 {
            let day_text = if days == 1 { "day" } else { "days" };
            format!("up {days} {day_text}, {hours:>2}:{minutes:02}")
        } else if hours > 0 {
            format!("up {hours:>2}:{minutes:02}")
        } else {
            format!("up {minutes} min")
        }
    }

    /// 格式化用户数
    fn format_users(count: u32) -> String {
        if count == 1 {
            "1 user".to_string()
        } else {
            format!("{count} users")
        }
    }

    /// 格式化负载平均值
    fn format_load_avg(load: (f64, f64, f64)) -> String {
        format!("load average: {:.2}, {:.2}, {:.2}", load.0, load.1, load.2)
    }

    /// 格式化列标题
    ///
    /// 根据输出格式和 FROM 字段设置生成列标题行。
    ///
    /// # 格式说明
    /// - 标准格式: USER TTY [FROM] LOGIN@ IDLE JCPU PCPU WHAT
    /// - 短格式:   USER TTY [FROM] IDLE WHAT
    fn format_column_header(&self) -> String {
        match (self.format, self.show_from) {
            // 标准格式，不显示 FROM
            (OutputFormat::Standard, false) => {
                "USER     TTY        LOGIN@   IDLE   JCPU   PCPU WHAT".to_string()
            }
            // 标准格式，显示 FROM
            (OutputFormat::Standard, true) => {
                "USER     TTY      FROM             LOGIN@   IDLE   JCPU   PCPU WHAT".to_string()
            }
            // 短格式，不显示 FROM
            (OutputFormat::Short, false) => "USER     TTY         IDLE WHAT".to_string(),
            // 短格式，显示 FROM
            (OutputFormat::Short, true) => {
                "USER     TTY      FROM              IDLE WHAT".to_string()
            }
        }
    }

    /// 格式化用户会话
    ///
    /// 根据输出格式和 FROM 字段设置格式化单个用户会话。
    ///
    /// # 格式说明
    /// - 标准格式: USER TTY [FROM] LOGIN@ IDLE JCPU PCPU WHAT
    /// - 短格式:   USER TTY [FROM] IDLE WHAT
    fn format_session(&self, session: &UserSession) -> String {
        // 格式化各字段
        let user = Self::truncate_field(&session.user, 8);
        let tty = Self::truncate_field(&session.tty, 8);
        let from = session.from.as_deref().unwrap_or("-");
        let from = Self::truncate_field(from, 16);
        let login = Self::format_login_time(&session.login_time);
        let idle = if session.tty.starts_with(':') {
            " ?xdm? ".to_string()
        } else {
            Self::format_idle(&session.idle)
        };
        let jcpu = Self::format_cpu_time(&session.jcpu);
        let pcpu = Self::format_cpu_time_pcpu(&session.pcpu);
        let what = &session.what;

        match (self.format, self.show_from) {
            // 标准格式，不显示 FROM
            // 格式对齐系统 w 输出
            (OutputFormat::Standard, false) => {
                format!(
                    "{:<9}{:<9}{}{:>7}{:>7}{:>7} {}",
                    user, tty, login, idle, jcpu, pcpu, what
                )
            }
            // 标准格式，显示 FROM
            (OutputFormat::Standard, true) => {
                format!(
                    "{:<9}{:<9}{:<16}{}{:>7}{:>7}{:>7} {}",
                    user, tty, from, login, idle, jcpu, pcpu, what
                )
            }
            // 短格式，不显示 FROM
            (OutputFormat::Short, false) => {
                format!("{:<9}{:<9}{:>7} {}", user, tty, idle, what)
            }
            // 短格式，显示 FROM
            (OutputFormat::Short, true) => {
                format!("{:<9}{:<9}{:<16}{:>7} {}", user, tty, from, idle, what)
            }
        }
    }

    /// 截断字段到指定长度
    fn truncate_field(s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else {
            // 截断并添加 + 表示被截断
            let mut result = s[..max_len - 1].to_string();
            result.push('+');
            result
        }
    }

    /// 格式化登录时间
    ///
    /// 根据登录时间与当前时间的差异选择不同的格式：
    /// - 今天: HH:MM
    /// - 本周: DayHH (如 Mon08)
    /// - 更早: DD Mon YY (如 21Nov24)
    fn format_login_time(login_time: &SystemTime) -> String {
        let now = Local::now();
        let login_dt = Self::system_time_to_local(login_time);

        // 判断是否是今天
        if login_dt.date_naive() == now.date_naive() {
            // 今天：显示 HH:MM
            format!(" {:02}:{:02}  ", login_dt.hour(), login_dt.minute())
        } else if now.signed_duration_since(login_dt).num_days() < 7 {
            // 本周内：显示 DayHH (如 Mon08)
            let day = match login_dt.weekday() {
                chrono::Weekday::Mon => "Mon",
                chrono::Weekday::Tue => "Tue",
                chrono::Weekday::Wed => "Wed",
                chrono::Weekday::Thu => "Thu",
                chrono::Weekday::Fri => "Fri",
                chrono::Weekday::Sat => "Sat",
                chrono::Weekday::Sun => "Sun",
            };
            format!(" {}{:02}  ", day, login_dt.hour())
        } else {
            // 更早：显示 DDMonYY (如 21Nov24)
            let month = match login_dt.month() {
                1 => "Jan",
                2 => "Feb",
                3 => "Mar",
                4 => "Apr",
                5 => "May",
                6 => "Jun",
                7 => "Jul",
                8 => "Aug",
                9 => "Sep",
                10 => "Oct",
                11 => "Nov",
                12 => "Dec",
                _ => "???",
            };
            format!(" {:02}{}{:02}", login_dt.day(), month, login_dt.year() % 100)
        }
    }

    /// 将 SystemTime 转换为本地时间
    fn system_time_to_local(time: &SystemTime) -> DateTime<Local> {
        let duration = time
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or(Duration::ZERO);
        Local
            .timestamp_opt(duration.as_secs() as i64, duration.subsec_nanos())
            .single()
            .unwrap_or_else(Local::now)
    }

    /// 格式化空闲时间
    ///
    /// 格式：
    /// - < 1 分钟: 显示秒数带小数 (如 "45.00s")
    /// - < 1 小时: 显示分:秒 (如 "5:23")
    /// - < 1 天: 显示时:分 (如 "2:30")
    /// - >= 1 天: 显示天数+时 (如 "3days")
    fn format_idle(idle: &Duration) -> String {
        let secs = idle.as_secs();

        if secs < 60 {
            // 小于 1 分钟：显示秒数带小数（与原生 w 一致）
            let secs_f64 = idle.as_secs_f64();
            format!("{:.2}s", secs_f64)
        } else if secs < 3600 {
            // 小于 1 小时：显示分:秒，尾部带一个空格
            let mins = secs / 60;
            let s = secs % 60;
            format!("{:>2}:{:02} ", mins, s)
        } else if secs < 172800 {
            // 小于 2 天：显示时:分
            let hours = secs / 3600;
            let mins = (secs % 3600) / 60;
            format!("{:>2}:{:02}m", hours, mins)
        } else {
            // 大于等于 2 天：显示天数
            let days = secs / 86400;
            format!("{}days", days)
        }
    }

    /// 格式化 CPU 时间（JCPU）
    ///
    /// 格式：秒数带 s 后缀（如 "0.00s", "12.34s"）
    fn format_cpu_time(time: &Duration) -> String {
        Self::format_idle(time)
    }

    /// 格式化 CPU 时间（PCPU）
    ///
    /// 如果无法获取（为零），显示 "?"
    /// 否则显示格式化时间
    fn format_cpu_time_pcpu(time: &Duration) -> String {
        if time.is_zero() {
            "   ?   ".to_string()
        } else {
            Self::format_idle(time)
        }
    }

    /// 获取输出格式
    pub fn output_format(&self) -> OutputFormat {
        self.format
    }

    /// 是否显示 FROM 字段
    pub fn show_from(&self) -> bool {
        self.show_from
    }
}
