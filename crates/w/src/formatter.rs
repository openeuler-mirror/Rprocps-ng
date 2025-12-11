//! 输出格式化模块
//!
//! 提供 w 命令的输出格式化功能。

use crate::types::{OutputFormat, SystemInfo, UserSession};
use chrono::{DateTime, Local, Timelike};

/// W 输出格式化器
pub struct WFormatter {
    /// 输出格式
    format: OutputFormat,
    /// 是否显示标题
    show_header: bool,
    /// 是否显示 FROM 字段
    show_from: bool,
}

impl WFormatter {
    /// 创建新的格式化器
    pub fn new(format: OutputFormat, show_header: bool, show_from: bool) -> Self {
        Self {
            format,
            show_header,
            show_from,
        }
    }

    /// 格式化输出
    ///
    /// 组合标题行、列标题和会话列表，生成完整的输出字符串。
    /// 根据配置决定是否显示标题行和 FROM 字段。
    pub fn format(&self, system: &SystemInfo, sessions: &[UserSession]) -> String {
        let mut output = String::new();

        // 添加系统信息标题行（如果启用）
        if self.show_header {
            output.push_str(&self.format_header(system));
            output.push('\n');
        }

        // 添加列标题
        output.push_str(&self.format_column_header());
        output.push('\n');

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
        format!(
            "load average: {:.2}, {:.2}, {:.2}",
            load.0, load.1, load.2
        )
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
            (OutputFormat::Short, true) => "USER     TTY      FROM              IDLE WHAT".to_string(),
        }
    }

    /// 格式化用户会话
    fn format_session(&self, _session: &UserSession) -> String {
        // TODO: 任务 7.5 实现
        String::new()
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
