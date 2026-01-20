//! pwdx 命令行参数解析（临时占位符）
//!
//! 此文件将在后续任务中重写

// 临时占位符，避免编译错误
pub fn parse() -> Result<crate::config::Config, String> {
    Ok(crate::config::Config::default())
}

pub fn print_help() {
    println!("pwdx - report current working directory of a process");
}

pub fn print_version() {
    println!("pwdx version 0.1.0");
}
