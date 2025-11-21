//! 进程工作目录查询模块
//!
//! 提供查询进程当前工作目录（CWD）的核心功能

use std::fs;
use std::path::PathBuf;

/// 表示单个 PID 的查询结果
pub enum PwdxResult {
    /// 成功获取工作目录
    Success { pid: String, cwd: PathBuf },
    /// 进程不存在
    NoSuchProcess { pid: String },
    /// 权限不足
    PermissionDenied { pid: String },
}

/// 查询单个进程的工作目录
pub fn query_pid_cwd(pid_str: &str) -> PwdxResult {
    let link = format!("/proc/{}/cwd", pid_str);
    
    match fs::read_link(&link) {
        Ok(path) => PwdxResult::Success {
            pid: pid_str.to_string(),
            cwd: path,
        },
        Err(e) => {
            use std::io::ErrorKind;
            match e.kind() {
                ErrorKind::NotFound => PwdxResult::NoSuchProcess {
                    pid: pid_str.to_string(),
                },
                ErrorKind::PermissionDenied => PwdxResult::PermissionDenied {
                    pid: pid_str.to_string(),
                },
                _ => PwdxResult::NoSuchProcess {
                    pid: pid_str.to_string(),
                },
            }
        }
    }
}

/// 执行 pwdx 命令
pub fn run(pid_entries: &[crate::cli::PidEntry]) -> i32 {
    let mut exit_code = 0;
    
    for entry in pid_entries {
        match query_pid_cwd(&entry.original) {
            PwdxResult::Success { pid, cwd } => {
                println!("{}: {}", pid, cwd.display());
            }
            PwdxResult::NoSuchProcess { pid } => {
                eprintln!("{}: No such process", pid);
                exit_code = 1;
            }
            PwdxResult::PermissionDenied { pid } => {
                eprintln!("{}: Permission denied", pid);
                exit_code = 1;
            }
        }
    }
    
    exit_code
}