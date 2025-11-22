//! 进程格式化器

use super::Process;

/// 格式化后的行
#[derive(Debug, Clone)]
pub struct FormattedRow {
    pub fields: Vec<String>,
    pub full_command: String,
}

/// 进程格式化器 trait
pub trait ProcessFormatter: Send + Sync {
    fn format(&self, process: &Process) -> FormattedRow;
    fn headers(&self) -> Vec<String>;
}

/// 默认格式化器
pub struct DefaultFormatter;

impl ProcessFormatter for DefaultFormatter {
    fn format(&self, process: &Process) -> FormattedRow {
        FormattedRow {
            fields: vec![
                process.pid.to_string(),
                process.tty_name.clone().unwrap_or_else(|| "?".to_string()),
                format!("{:02}:{:02}", process.cpu_time / 60, process.cpu_time % 60),
                process.comm.clone(),
            ],
            full_command: process.display_command(false),
        }
    }
    
    fn headers(&self) -> Vec<String> {
        vec!["PID".to_string(), "TTY".to_string(), "TIME".to_string(), "CMD".to_string()]
    }
}

/// BSD 格式化器
pub struct BsdFormatter;

impl ProcessFormatter for BsdFormatter {
    fn format(&self, process: &Process) -> FormattedRow {
        FormattedRow {
            fields: vec![
                process.pid.to_string(),
                process.tty_name.clone().unwrap_or_else(|| "?".to_string()),
                process.state.to_char().to_string(),
                format!("{:02}:{:02}", process.cpu_time / 60, process.cpu_time % 60),
                process.comm.clone(),
            ],
            full_command: process.display_command(true),
        }
    }
    
    fn headers(&self) -> Vec<String> {
        vec!["PID".to_string(), "TT".to_string(), "STAT".to_string(), "TIME".to_string(), "COMMAND".to_string()]
    }
}