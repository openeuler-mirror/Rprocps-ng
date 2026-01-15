//! ps 核心类型定义
//!
//! 本模块定义了 ps 命令使用的所有核心数据类型，包括：
//! - `ProcessInfo` - 进程信息结构体
//! - `ProcessState` - 进程状态枚举
//! - `FormatSpecifier` - 格式说明符枚举
//! - `SortKey` - 排序键结构体

use std::str::FromStr;

use crate::error::{PsError, Result};

/// 进程信息
#[derive(Debug, Clone, Default)]
pub struct ProcessInfo {
    // 基本信息
    /// 进程 ID
    pub pid: i32,
    /// 父进程 ID
    pub ppid: i32,
    /// 进程组 ID
    pub pgid: i32,
    /// 会话 ID
    pub sid: i32,
    /// 终端前台进程组 ID
    pub tpgid: i32,

    // 用户和组
    /// 真实用户 ID
    pub uid: u32,
    /// 有效用户 ID
    pub euid: u32,
    /// 真实组 ID
    pub gid: u32,
    /// 有效组 ID
    pub egid: u32,
    /// 用户名（有效用户）
    pub user: String,
    /// 真实用户名
    pub ruser: String,
    /// 组名（有效组）
    pub group: String,
    /// 真实组名
    pub rgroup: String,

    // 状态
    /// 进程状态
    pub state: ProcessState,
    /// nice 值
    pub nice: i32,
    /// 优先级
    pub priority: i32,

    // 时间
    /// 启动时间（自系统启动以来的时钟滴答数）
    pub start_time: u64,
    /// 用户态 CPU 时间（时钟滴答）
    pub utime: u64,
    /// 内核态 CPU 时间（时钟滴答）
    pub stime: u64,
    /// CPU 时间（用户时间 + 系统时间，单位：时钟滴答）
    pub cpu_time: u64,
    /// CPU 使用率百分比
    pub cpu_percent: f64,

    // 内存
    /// 虚拟内存大小（字节）
    pub vsize: u64,
    /// 常驻内存大小（字节）
    pub rss: u64,
    /// 锁定内存大小（KB）
    pub vm_lck: u64,
    /// 内存使用率百分比
    pub mem_percent: f64,
    /// 主要页面错误数
    pub majflt: u64,

    // TTY
    /// TTY 设备号
    pub tty_nr: i32,
    /// TTY 名称
    pub tty_name: Option<String>,

    // 命令
    /// 命令名（不含路径）
    pub comm: String,
    /// 完整命令行
    pub cmdline: Vec<String>,
    /// 可执行文件路径
    pub exe: Option<String>,

    // 线程
    /// 线程数
    pub num_threads: i32,
    /// 轻量级进程 ID（线程 ID）
    pub lwp: Option<i32>,
    /// 是否是线程（而非主进程）
    pub is_thread: bool,

    // 其他
    /// 等待通道
    pub wchan: Option<String>,
    /// 进程标志
    pub flags: u32,
    /// 处理器编号
    pub processor: Option<i32>,
    /// 调度策略
    pub policy: Option<i32>,
    /// 环境变量
    pub environ: Option<Vec<String>>,
}

impl ProcessInfo {
    /// 检查进程是否有控制终端
    pub fn has_tty(&self) -> bool {
        self.tty_nr != 0
    }

    /// 检查进程是否是会话领导者
    pub fn is_session_leader(&self) -> bool {
        self.pid == self.sid
    }

    /// 检查进程是否是进程组领导者
    pub fn is_process_group_leader(&self) -> bool {
        self.pid == self.pgid
    }

    /// 检查进程是否正在运行
    pub fn is_running(&self) -> bool {
        self.state == ProcessState::Running
    }

    /// 检查进程是否是僵尸进程
    pub fn is_zombie(&self) -> bool {
        self.state == ProcessState::Zombie
    }

    /// 检查进程是否已停止
    pub fn is_stopped(&self) -> bool {
        matches!(
            self.state,
            ProcessState::Stopped | ProcessState::TracingStop
        )
    }

    /// 检查进程是否在睡眠
    pub fn is_sleeping(&self) -> bool {
        matches!(self.state, ProcessState::Sleeping | ProcessState::DiskSleep)
    }

    /// 获取格式化的命令行字符串
    pub fn cmdline_string(&self) -> String {
        if self.cmdline.is_empty() {
            format!("[{}]", self.comm)
        } else {
            self.cmdline.join(" ")
        }
    }

    /// 获取带环境变量的命令行字符串
    pub fn cmdline_with_environ(&self) -> String {
        let cmd = self.cmdline_string();
        if let Some(ref env) = self.environ {
            if !env.is_empty() {
                return format!("{} {}", cmd, env.join(" "));
            }
        }
        cmd
    }

    /// 获取状态字符串（包含附加标志）
    pub fn stat_string(&self) -> String {
        let mut stat = String::new();
        stat.push(self.state.to_char());

        // 添加附加状态标志（顺序与原生 ps 一致）
        if self.is_session_leader() {
            stat.push('s');
        }
        // 'L' 表示进程有页面被锁定在内存中
        if self.vm_lck > 0 {
            stat.push('L');
        }
        if self.nice < 0 {
            stat.push('<');
        } else if self.nice > 0 {
            stat.push('N');
        }
        if self.num_threads > 1 {
            stat.push('l');
        }
        // '+' 表示进程在前台进程组中（放在最后）
        // 当进程的进程组 ID 等于终端的前台进程组 ID 时
        if self.has_tty() && self.tpgid > 0 && self.pgid == self.tpgid {
            stat.push('+');
        }

        stat
    }

    /// 获取真实用户名（如果有）
    pub fn real_user(&self) -> &str {
        if self.ruser.is_empty() {
            &self.user
        } else {
            &self.ruser
        }
    }

    /// 获取真实组名（如果有）
    pub fn real_group(&self) -> &str {
        if self.rgroup.is_empty() {
            &self.group
        } else {
            &self.rgroup
        }
    }
}

/// 进程状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProcessState {
    /// 运行中 (R)
    Running,
    /// 可中断睡眠 (S)
    Sleeping,
    /// 不可中断睡眠 (D)
    DiskSleep,
    /// 僵尸进程 (Z)
    Zombie,
    /// 已停止 (T)
    Stopped,
    /// 跟踪停止 (t)
    TracingStop,
    /// 死亡 (X)
    Dead,
    /// 空闲 (I)
    Idle,
    /// 未知状态
    #[default]
    Unknown,
}

impl ProcessState {
    /// 从状态字符解析
    pub fn from_char(c: char) -> Self {
        match c {
            'R' => Self::Running,
            'S' => Self::Sleeping,
            'D' => Self::DiskSleep,
            'Z' => Self::Zombie,
            'T' => Self::Stopped,
            't' => Self::TracingStop,
            'X' | 'x' => Self::Dead,
            'I' => Self::Idle,
            _ => Self::Unknown,
        }
    }

    /// 转换为状态字符
    pub fn to_char(self) -> char {
        match self {
            Self::Running => 'R',
            Self::Sleeping => 'S',
            Self::DiskSleep => 'D',
            Self::Zombie => 'Z',
            Self::Stopped => 'T',
            Self::TracingStop => 't',
            Self::Dead => 'X',
            Self::Idle => 'I',
            Self::Unknown => '?',
        }
    }

    /// 获取状态描述
    pub fn description(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Sleeping => "sleeping",
            Self::DiskSleep => "disk sleep",
            Self::Zombie => "zombie",
            Self::Stopped => "stopped",
            Self::TracingStop => "tracing stop",
            Self::Dead => "dead",
            Self::Idle => "idle",
            Self::Unknown => "unknown",
        }
    }
}

impl std::fmt::Display for ProcessState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

/// 格式说明符
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormatSpecifier {
    /// 进程 ID
    Pid,
    /// 父进程 ID
    Ppid,
    /// 进程组 ID
    Pgid,
    /// 会话 ID
    Sid,
    /// 用户 ID
    Uid,
    /// 有效用户 ID
    Euid,
    /// 真实用户 ID
    Ruid,
    /// 用户名
    User,
    /// 有效用户名
    Euser,
    /// 真实用户名
    Ruser,
    /// 用户名（表头为 UID，用于 -f/-F/-l 格式）
    Fuser,
    /// 组 ID
    Gid,
    /// 有效组 ID
    Egid,
    /// 真实组 ID
    Rgid,
    /// 组名
    Group,
    /// 有效组名
    Egroup,
    /// 真实组名
    Rgroup,
    /// 终端
    Tty,
    /// 进程状态
    Stat,
    /// 进程状态（单字符）
    State,
    /// CPU 时间
    Time,
    /// 运行时间
    Etime,
    /// 启动时间
    Stime,
    /// 命令名
    Comm,
    /// 完整命令行（表头 COMMAND）
    Args,
    /// 短命令名（表头 CMD，用于默认格式）
    Cmd,
    /// 完整命令行（表头 CMD，用于 -f/-F 等格式）
    CmdFull,
    /// CPU 使用率
    Pcpu,
    /// 内存使用率
    Pmem,
    /// 虚拟内存大小
    Vsz,
    /// 常驻内存大小
    Rss,
    /// 内存大小（页）
    Sz,
    /// nice 值
    Nice,
    /// 优先级
    Pri,
    /// 线程数
    Nlwp,
    /// 线程 ID
    Lwp,
    /// 等待通道
    Wchan,
    /// 进程标志
    Flags,
    /// 调度类
    Cls,
    /// 处理器编号
    Psr,
    /// C 值（CPU 使用率整数）
    C,
    /// 地址
    Addr,
}

impl FormatSpecifier {
    /// 获取表头名称
    pub fn header(&self) -> &'static str {
        match self {
            Self::Pid => "PID",
            Self::Ppid => "PPID",
            Self::Pgid => "PGID",
            Self::Sid => "SID",
            Self::Uid | Self::Euid | Self::Ruid => "UID",
            Self::User | Self::Euser | Self::Ruser => "USER",
            Self::Fuser => "UID",
            Self::Gid | Self::Egid | Self::Rgid => "GID",
            Self::Group | Self::Egroup | Self::Rgroup => "GROUP",
            Self::Tty => "TTY",
            Self::Stat => "STAT",
            Self::State => "S",
            Self::Time => "TIME",
            Self::Etime => "ELAPSED",
            Self::Stime => "STIME",
            Self::Comm => "COMMAND",
            Self::Args => "COMMAND",
            Self::Cmd => "CMD",
            Self::CmdFull => "CMD",
            Self::Pcpu => "%CPU",
            Self::Pmem => "%MEM",
            Self::Vsz => "VSZ",
            Self::Rss => "RSS",
            Self::Sz => "SZ",
            Self::Nice => "NI",
            Self::Pri => "PRI",
            Self::Nlwp => "NLWP",
            Self::Lwp => "LWP",
            Self::Wchan => "WCHAN",
            Self::Flags => "F",
            Self::Cls => "CLS",
            Self::Psr => "PSR",
            Self::C => "C",
            Self::Addr => "ADDR",
        }
    }

    /// 获取默认宽度
    pub fn default_width(&self) -> usize {
        match self {
            Self::Pid => 7,
            Self::Ppid => 7,
            Self::Pgid => 7,
            Self::Sid => 7,
            Self::Lwp => 7,
            Self::Uid | Self::Euid | Self::Ruid | Self::Gid | Self::Egid | Self::Rgid => 5,
            Self::User | Self::Euser | Self::Ruser => 8,
            Self::Fuser => 8,
            Self::Group | Self::Egroup | Self::Rgroup => 8,
            Self::Tty => 8,
            Self::Stat => 6, // 原生 ps 的 STAT 列宽度是 6
            Self::State => 1,
            Self::Time => 4, // 原生 ps 的 TIME 列宽度是 4
            Self::Etime => 11,
            Self::Stime => 5,
            Self::Comm => 15,
            Self::Args | Self::Cmd | Self::CmdFull => 0, // 无限宽度
            Self::Pcpu | Self::Pmem => 4,
            Self::Vsz => 6,
            Self::Rss => 5,
            Self::Sz => 2, // 原生 ps -l 格式中 SZ 列宽度是 2
            Self::Nice => 3,
            Self::Pri => 3,
            Self::Nlwp => 4,
            Self::Wchan => 6, // 原生 ps -l 格式中 WCHAN 列宽度是 6
            Self::Flags => 1,
            Self::C => 2,
            Self::Cls => 3,
            Self::Psr => 3,
            Self::Addr => 4,
        }
    }

    /// 获取对齐方式（true 为右对齐，false 为左对齐）
    pub fn is_right_aligned(&self) -> bool {
        matches!(
            self,
            Self::Pid
                | Self::Ppid
                | Self::Pgid
                | Self::Sid
                | Self::Uid
                | Self::Euid
                | Self::Ruid
                | Self::Gid
                | Self::Egid
                | Self::Rgid
                | Self::Time
                | Self::Etime
                | Self::Pcpu
                | Self::Pmem
                | Self::Vsz
                | Self::Rss
                | Self::Sz
                | Self::Nice
                | Self::Pri
                | Self::Nlwp
                | Self::Lwp
                | Self::Flags
                | Self::C
                | Self::Psr
        )
    }

    /// 获取对齐方式
    pub fn alignment(&self) -> Alignment {
        if self.is_right_aligned() {
            Alignment::Right
        } else {
            Alignment::Left
        }
    }

    /// 检查是否使用固定宽度（不根据数据自动扩展）
    ///
    /// 某些列在原生 ps 中使用固定宽度。对于右对齐的列（如 SZ），
    /// 数据会向左扩展而不是扩展列宽；对于左对齐的列，数据可能被截断。
    pub fn is_fixed_width(&self) -> bool {
        matches!(
            self,
            Self::Wchan | Self::Addr | Self::Flags | Self::State | Self::C | Self::Sz
        )
    }

    /// 检查是否允许数据向左扩展（不填充空格）
    ///
    /// 某些列（如 ADDR）在原生 ps 中不会填充空格到固定宽度，
    /// 而是让后续列的数据向左扩展。
    pub fn allows_left_expansion(&self) -> bool {
        matches!(self, Self::Addr)
    }

    /// 获取所有格式说明符
    pub fn all() -> &'static [FormatSpecifier] {
        &[
            Self::Pid,
            Self::Ppid,
            Self::Pgid,
            Self::Sid,
            Self::Uid,
            Self::Euid,
            Self::Ruid,
            Self::User,
            Self::Euser,
            Self::Ruser,
            Self::Fuser,
            Self::Gid,
            Self::Egid,
            Self::Rgid,
            Self::Group,
            Self::Egroup,
            Self::Rgroup,
            Self::Tty,
            Self::Stat,
            Self::State,
            Self::Time,
            Self::Etime,
            Self::Stime,
            Self::Comm,
            Self::Args,
            Self::Cmd,
            Self::CmdFull,
            Self::Pcpu,
            Self::Pmem,
            Self::Vsz,
            Self::Rss,
            Self::Sz,
            Self::Nice,
            Self::Pri,
            Self::Nlwp,
            Self::Lwp,
            Self::Wchan,
            Self::Flags,
            Self::Cls,
            Self::Psr,
            Self::C,
            Self::Addr,
        ]
    }

    /// 获取格式说明符的名称（用于 -o 选项）
    pub fn name(&self) -> &'static str {
        match self {
            Self::Pid => "pid",
            Self::Ppid => "ppid",
            Self::Pgid => "pgid",
            Self::Sid => "sid",
            Self::Uid => "uid",
            Self::Euid => "euid",
            Self::Ruid => "ruid",
            Self::User => "user",
            Self::Euser => "euser",
            Self::Ruser => "ruser",
            Self::Fuser => "fuser",
            Self::Gid => "gid",
            Self::Egid => "egid",
            Self::Rgid => "rgid",
            Self::Group => "group",
            Self::Egroup => "egroup",
            Self::Rgroup => "rgroup",
            Self::Tty => "tty",
            Self::Stat => "stat",
            Self::State => "s",
            Self::Time => "time",
            Self::Etime => "etime",
            Self::Stime => "stime",
            Self::Comm => "comm",
            Self::Args => "args",
            Self::Cmd => "cmd",
            Self::CmdFull => "cmdfull",
            Self::Pcpu => "%cpu",
            Self::Pmem => "%mem",
            Self::Vsz => "vsz",
            Self::Rss => "rss",
            Self::Sz => "sz",
            Self::Nice => "ni",
            Self::Pri => "pri",
            Self::Nlwp => "nlwp",
            Self::Lwp => "lwp",
            Self::Wchan => "wchan",
            Self::Flags => "f",
            Self::Cls => "cls",
            Self::Psr => "psr",
            Self::C => "c",
            Self::Addr => "addr",
        }
    }
}

impl FromStr for FormatSpecifier {
    type Err = PsError;

    fn from_str(s: &str) -> Result<Self> {
        let s_lower = s.to_lowercase();
        match s_lower.as_str() {
            "pid" => Ok(Self::Pid),
            "ppid" => Ok(Self::Ppid),
            "pgid" | "pgrp" => Ok(Self::Pgid),
            "sid" | "sess" | "session" => Ok(Self::Sid),
            "uid" => Ok(Self::Uid),
            "euid" => Ok(Self::Euid),
            "ruid" => Ok(Self::Ruid),
            "user" | "uname" => Ok(Self::User),
            "euser" => Ok(Self::Euser),
            "ruser" => Ok(Self::Ruser),
            "gid" => Ok(Self::Gid),
            "egid" => Ok(Self::Egid),
            "rgid" => Ok(Self::Rgid),
            "group" => Ok(Self::Group),
            "egroup" => Ok(Self::Egroup),
            "rgroup" => Ok(Self::Rgroup),
            "tty" | "tt" | "tname" => Ok(Self::Tty),
            "stat" | "state" | "s" => Ok(Self::Stat),
            "time" | "cputime" => Ok(Self::Time),
            "etime" | "etimes" => Ok(Self::Etime),
            "stime" | "start_time" | "start" | "lstart" => Ok(Self::Stime),
            "comm" | "ucmd" | "ucomm" => Ok(Self::Comm),
            "args" | "command" => Ok(Self::Args),
            "cmd" => Ok(Self::Cmd),
            "%cpu" | "pcpu" | "cpu" => Ok(Self::Pcpu),
            "%mem" | "pmem" => Ok(Self::Pmem),
            "vsz" | "vsize" => Ok(Self::Vsz),
            "rss" | "rssize" | "rsz" => Ok(Self::Rss),
            "sz" | "size" => Ok(Self::Sz),
            "nice" | "ni" => Ok(Self::Nice),
            "pri" | "priority" => Ok(Self::Pri),
            "nlwp" | "thcount" => Ok(Self::Nlwp),
            "lwp" | "spid" | "tid" => Ok(Self::Lwp),
            "wchan" => Ok(Self::Wchan),
            "f" | "flag" | "flags" => Ok(Self::Flags),
            "cls" | "class" | "policy" => Ok(Self::Cls),
            "psr" => Ok(Self::Psr),
            "c" => Ok(Self::C),
            "addr" => Ok(Self::Addr),
            _ => Err(PsError::InvalidFormat(s.to_string())),
        }
    }
}

/// 排序键
#[derive(Debug, Clone)]
pub struct SortKey {
    /// 排序字段
    pub field: FormatSpecifier,
    /// 是否降序
    pub descending: bool,
}

impl SortKey {
    /// 创建新的排序键
    pub fn new(field: FormatSpecifier, descending: bool) -> Self {
        Self { field, descending }
    }

    /// 创建升序排序键
    pub fn ascending(field: FormatSpecifier) -> Self {
        Self::new(field, false)
    }

    /// 创建降序排序键
    pub fn descending(field: FormatSpecifier) -> Self {
        Self::new(field, true)
    }

    /// 解析多个排序键（逗号分隔）
    ///
    /// 例如: "pid,-pcpu,+rss" 解析为三个排序键
    pub fn parse_multiple(s: &str) -> Result<Vec<Self>> {
        s.split(',')
            .map(|part| part.trim())
            .filter(|part| !part.is_empty())
            .map(|part| part.parse())
            .collect()
    }
}

impl FromStr for SortKey {
    type Err = PsError;

    fn from_str(s: &str) -> Result<Self> {
        let s = s.trim();
        let (descending, field_str) = if let Some(rest) = s.strip_prefix('-') {
            (true, rest)
        } else if let Some(rest) = s.strip_prefix('+') {
            (false, rest)
        } else {
            (false, s)
        };

        let field = FormatSpecifier::from_str(field_str)
            .map_err(|_| PsError::InvalidSortKey(s.to_string()))?;

        Ok(Self { field, descending })
    }
}

impl std::fmt::Display for SortKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.descending {
            write!(f, "-{}", self.field.name())
        } else {
            write!(f, "{}", self.field.name())
        }
    }
}

/// 对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alignment {
    /// 左对齐
    #[default]
    Left,
    /// 右对齐
    Right,
}
