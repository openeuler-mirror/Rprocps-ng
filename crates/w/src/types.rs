//! 核心类型定义模块
//!
//! 定义 w 命令使用的核心类型。

use std::time::{Duration, SystemTime};

/// 输出格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// 标准格式
    #[default]
    Standard,
    /// 短格式
    Short,
}

/// 用户会话信息
#[derive(Clone, Debug)]
pub struct UserSession {
    /// 用户名
    pub user: String,
    /// 终端
    pub tty: String,
    /// 来源（远程主机）
    pub from: Option<String>,
    /// 登录时间
    pub login_time: SystemTime,
    /// 空闲时间
    pub idle: Duration,
    /// JCPU（终端所有进程的 CPU 时间）
    pub jcpu: Duration,
    /// PCPU（当前进程的 CPU 时间）
    pub pcpu: Duration,
    /// 当前命令
    pub what: String,
}

/// 系统信息
#[derive(Clone, Debug)]
pub struct SystemInfo {
    /// 当前时间
    pub current_time: SystemTime,
    /// 运行时间
    pub uptime: Duration,
    /// 用户数
    pub users: u32,
    /// 负载平均值
    pub load_average: (f64, f64, f64),
}
