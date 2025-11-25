//! 进程格式化器
//!
//! 提供各种进程输出格式，支持不同的显示风格。

use super::Process;
use crate::config::{FormatConfig, FormatStyle};

/// 格式化后的行
#[derive(Debug, Clone)]
pub struct FormattedRow {
    pub fields: Vec<String>,
    pub full_command: String,
}

/// 进程格式化器 trait
pub trait ProcessFormatter: Send + Sync {
    /// 格式化进程为一行输出
    fn format(&self, process: &Process) -> FormattedRow;
    
    /// 获取表头
    fn headers(&self) -> Vec<String>;
    
    /// 获取列宽（可选）
    fn column_widths(&self) -> Option<Vec<usize>> {
        None
    }
}

/// 从配置创建格式化器
pub fn create_formatter(config: &FormatConfig) -> Box<dyn ProcessFormatter> {
    match config.style {
        FormatStyle::Default => Box::new(DefaultFormatter),
        FormatStyle::BsdShort => Box::new(BsdShortFormatter),
        FormatStyle::BsdLong => Box::new(BsdLongFormatter),
        FormatStyle::SysVLong => Box::new(SysVLongFormatter),
        FormatStyle::User => Box::new(UserFormatter),
        FormatStyle::Jobs => Box::new(JobsFormatter),
        FormatStyle::Custom => Box::new(DefaultFormatter), // 自定义格式需要额外处理
    }
}

/// 默认格式化器
/// 输出：PID TTY TIME CMD
pub struct DefaultFormatter;

impl ProcessFormatter for DefaultFormatter {
    fn format(&self, process: &Process) -> FormattedRow {
        FormattedRow {
            fields: vec![
                process.pid.to_string(),
                process.tty_name.clone().unwrap_or_else(|| "?".to_string()),
                format_time(process.cpu_time),
                process.comm.clone(),
            ],
            full_command: process.display_command(false),
        }
    }
    
    fn headers(&self) -> Vec<String> {
        vec![
            "PID".to_string(),
            "TTY".to_string(),
            "TIME".to_string(),
            "CMD".to_string(),
        ]
    }
    
    fn column_widths(&self) -> Option<Vec<usize>> {
        Some(vec![7, 8, 10, 0]) // 最后一列自动扩展
    }
}

/// BSD 短格式化器
/// 输出：PID TT STAT TIME COMMAND
pub struct BsdShortFormatter;

impl ProcessFormatter for BsdShortFormatter {
    fn format(&self, process: &Process) -> FormattedRow {
        FormattedRow {
            fields: vec![
                process.pid.to_string(),
                format_tty_short(&process.tty_name),
                process.state.to_char().to_string(),
                format_time(process.cpu_time),
                process.comm.clone(),
            ],
            full_command: process.display_command(true),
        }
    }
    
    fn headers(&self) -> Vec<String> {
        vec![
            "PID".to_string(),
            "TT".to_string(),
            "STAT".to_string(),
            "TIME".to_string(),
            "COMMAND".to_string(),
        ]
    }
    
    fn column_widths(&self) -> Option<Vec<usize>> {
        Some(vec![7, 7, 4, 10, 0])
    }
}

/// BSD 长格式化器
/// 输出：UID PID PPID C STIME TTY TIME CMD
pub struct BsdLongFormatter;

impl ProcessFormatter for BsdLongFormatter {
    fn format(&self, process: &Process) -> FormattedRow {
        FormattedRow {
            fields: vec![
                process.uid.to_string(),
                process.pid.to_string(),
                process.ppid.to_string(),
                format!("{:.1}", process.cpu_percent),
                format_start_time(process.start_time),
                format_tty_short(&process.tty_name),
                format_time(process.cpu_time),
                process.comm.clone(),
            ],
            full_command: process.display_command(true),
        }
    }
    
    fn headers(&self) -> Vec<String> {
        vec![
            "UID".to_string(),
            "PID".to_string(),
            "PPID".to_string(),
            "C".to_string(),
            "STIME".to_string(),
            "TTY".to_string(),
            "TIME".to_string(),
            "CMD".to_string(),
        ]
    }
    
    fn column_widths(&self) -> Option<Vec<usize>> {
        Some(vec![7, 7, 7, 4, 5, 8, 10, 0])
    }
}

/// System V 长格式化器
/// 输出：F S UID PID PPID C PRI NI ADDR SZ WCHAN TTY TIME CMD
pub struct SysVLongFormatter;

impl ProcessFormatter for SysVLongFormatter {
    fn format(&self, process: &Process) -> FormattedRow {
        FormattedRow {
            fields: vec![
                format!("{:x}", process.flags),
                process.state.to_char().to_string(),
                process.user.clone(),
                process.pid.to_string(),
                process.ppid.to_string(),
                format!("{:.0}", process.cpu_percent),
                process.priority.to_string(),
                process.nice.to_string(),
                "-".to_string(), // ADDR
                format!("{}", process.vsize / 1024), // SZ in KB
                process.wchan.clone().unwrap_or_else(|| "-".to_string()),
                process.tty_name.clone().unwrap_or_else(|| "?".to_string()),
                format_time(process.cpu_time),
                process.comm.clone(),
            ],
            full_command: process.display_command(false),
        }
    }
    
    fn headers(&self) -> Vec<String> {
        vec![
            "F".to_string(),
            "S".to_string(),
            "UID".to_string(),
            "PID".to_string(),
            "PPID".to_string(),
            "C".to_string(),
            "PRI".to_string(),
            "NI".to_string(),
            "ADDR".to_string(),
            "SZ".to_string(),
            "WCHAN".to_string(),
            "TTY".to_string(),
            "TIME".to_string(),
            "CMD".to_string(),
        ]
    }
}

/// 用户导向格式化器
/// 输出：USER PID %CPU %MEM VSZ RSS TTY STAT START TIME COMMAND
pub struct UserFormatter;

impl ProcessFormatter for UserFormatter {
    fn format(&self, process: &Process) -> FormattedRow {
        FormattedRow {
            fields: vec![
                process.user.clone(),
                process.pid.to_string(),
                format!("{:.1}", process.cpu_percent),
                format!("{:.1}", process.mem_percent),
                (process.vsize / 1024).to_string(),
                (process.rss / 1024).to_string(),
                process.tty_name.clone().unwrap_or_else(|| "?".to_string()),
                process.state.to_char().to_string(),
                format_start_time(process.start_time),
                format_time(process.cpu_time),
                process.comm.clone(),
            ],
            full_command: process.display_command(true),
        }
    }
    
    fn headers(&self) -> Vec<String> {
        vec![
            "USER".to_string(),
            "PID".to_string(),
            "%CPU".to_string(),
            "%MEM".to_string(),
            "VSZ".to_string(),
            "RSS".to_string(),
            "TTY".to_string(),
            "STAT".to_string(),
            "START".to_string(),
            "TIME".to_string(),
            "COMMAND".to_string(),
        ]
    }
    
    fn column_widths(&self) -> Option<Vec<usize>> {
        Some(vec![8, 7, 5, 5, 8, 8, 8, 4, 5, 10, 0])
    }
}

/// Jobs 格式化器
/// 输出：PGID SID TTY TIME CMD
pub struct JobsFormatter;

impl ProcessFormatter for JobsFormatter {
    fn format(&self, process: &Process) -> FormattedRow {
        FormattedRow {
            fields: vec![
                process.pgid.to_string(),
                process.sid.to_string(),
                process.tty_name.clone().unwrap_or_else(|| "?".to_string()),
                format_time(process.cpu_time),
                process.comm.clone(),
            ],
            full_command: process.display_command(false),
        }
    }
    
    fn headers(&self) -> Vec<String> {
        vec![
            "PGID".to_string(),
            "SID".to_string(),
            "TTY".to_string(),
            "TIME".to_string(),
            "CMD".to_string(),
        ]
    }
    
    fn column_widths(&self) -> Option<Vec<usize>> {
        Some(vec![7, 7, 8, 10, 0])
    }
}

// 辅助函数

/// 格式化时间为 MM:SS 或 HH:MM:SS
fn format_time(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    
    if hours > 0 {
        format!("{:02}:{:02}:{:02}", hours, minutes, secs)
    } else {
        format!("{:02}:{:02}", minutes, secs)
    }
}

/// 格式化启动时间
fn format_start_time(timestamp: u64) -> String {
    // TODO: 实现实际的时间格式化
    // 这里简化处理，实际应该根据当前时间和进程启动时间计算
    if timestamp == 0 {
        "?".to_string()
    } else {
        // 简化显示为小时:分钟
        let hours = (timestamp / 3600) % 24;
        let minutes = (timestamp % 3600) / 60;
        format!("{:02}:{:02}", hours, minutes)
    }
}

/// 格式化 TTY 为短格式
fn format_tty_short(tty_name: &Option<String>) -> String {
    match tty_name {
        Some(name) => {
            // 移除 "pts/" 前缀
            if let Some(stripped) = name.strip_prefix("pts/") {
                format!("p{}", stripped)
            } else if let Some(stripped) = name.strip_prefix("tty") {
                stripped.to_string()
            } else {
                name.clone()
            }
        }
        None => "?".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ProcessState;
    
    fn create_test_process() -> Process {
        let mut p = Process::default();
        p.pid = 1234;
        p.ppid = 1;
        p.pgid = 1234;
        p.sid = 1234;
        p.uid = 1000;
        p.euid = 1000;
        p.user = "testuser".to_string();
        p.state = ProcessState::Running;
        p.cpu_time = 125; // 2:05
        p.cpu_percent = 5.5;
        p.vsize = 102400 * 1024; // 100 MB
        p.rss = 10240 * 1024; // 10 MB
        p.mem_percent = 2.5;
        p.tty_name = Some("pts/0".to_string());
        p.comm = "test_process".to_string();
        p.cmdline = vec!["test_process".to_string(), "--arg".to_string()];
        p
    }
    
    #[test]
    fn test_default_formatter() {
        let formatter = DefaultFormatter;
        let process = create_test_process();
        
        let row = formatter.format(&process);
        assert_eq!(row.fields.len(), 4);
        assert_eq!(row.fields[0], "1234"); // PID
        assert_eq!(row.fields[1], "pts/0"); // TTY
        assert_eq!(row.fields[2], "02:05"); // TIME
        assert_eq!(row.fields[3], "test_process"); // CMD
        
        let headers = formatter.headers();
        assert_eq!(headers, vec!["PID", "TTY", "TIME", "CMD"]);
    }
    
    #[test]
    fn test_bsd_short_formatter() {
        let formatter = BsdShortFormatter;
        let process = create_test_process();
        
        let row = formatter.format(&process);
        assert_eq!(row.fields.len(), 5);
        assert_eq!(row.fields[0], "1234"); // PID
        assert_eq!(row.fields[1], "p0"); // TT (短格式)
        assert_eq!(row.fields[2], "R"); // STAT
        assert_eq!(row.fields[3], "02:05"); // TIME
        
        let headers = formatter.headers();
        assert_eq!(headers.len(), 5);
    }
    
    #[test]
    fn test_bsd_long_formatter() {
        let formatter = BsdLongFormatter;
        let process = create_test_process();
        
        let row = formatter.format(&process);
        assert_eq!(row.fields.len(), 8);
        assert_eq!(row.fields[0], "1000"); // UID
        assert_eq!(row.fields[1], "1234"); // PID
        assert_eq!(row.fields[2], "1"); // PPID
        
        let headers = formatter.headers();
        assert_eq!(headers.len(), 8);
    }
    
    #[test]
    fn test_user_formatter() {
        let formatter = UserFormatter;
        let process = create_test_process();
        
        let row = formatter.format(&process);
        assert_eq!(row.fields.len(), 11);
        assert_eq!(row.fields[0], "testuser"); // USER
        assert_eq!(row.fields[1], "1234"); // PID
        assert_eq!(row.fields[2], "5.5"); // %CPU
        assert_eq!(row.fields[3], "2.5"); // %MEM
        
        let headers = formatter.headers();
        assert_eq!(headers.len(), 11);
    }
    
    #[test]
    fn test_jobs_formatter() {
        let formatter = JobsFormatter;
        let process = create_test_process();
        
        let row = formatter.format(&process);
        assert_eq!(row.fields.len(), 5);
        assert_eq!(row.fields[0], "1234"); // PGID
        assert_eq!(row.fields[1], "1234"); // SID
        
        let headers = formatter.headers();
        assert_eq!(headers, vec!["PGID", "SID", "TTY", "TIME", "CMD"]);
    }
    
    #[test]
    fn test_format_time() {
        assert_eq!(format_time(0), "00:00");
        assert_eq!(format_time(65), "01:05");
        assert_eq!(format_time(3665), "01:01:05");
        assert_eq!(format_time(125), "02:05");
    }
    
    #[test]
    fn test_format_tty_short() {
        assert_eq!(format_tty_short(&Some("pts/0".to_string())), "p0");
        assert_eq!(format_tty_short(&Some("tty1".to_string())), "1");
        assert_eq!(format_tty_short(&None), "?");
    }
    
    #[test]
    fn test_sysv_long_formatter() {
        let formatter = SysVLongFormatter;
        let process = create_test_process();
        
        let row = formatter.format(&process);
        assert_eq!(row.fields.len(), 14);
        assert_eq!(row.fields[3], "1234"); // PID
        assert_eq!(row.fields[4], "1"); // PPID
        
        let headers = formatter.headers();
        assert_eq!(headers.len(), 14);
    }
}