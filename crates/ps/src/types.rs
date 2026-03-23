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
    /// 子进程用户态 CPU 时间（时钟滴答）
    pub cutime: u64,
    /// 子进程内核态 CPU 时间（时钟滴答）
    pub cstime: u64,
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
    /// 文本驻留集大小（页）
    pub trs: u64,
    /// 数据驻留集大小（页）
    pub drs: u64,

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

    // 显示控制
    /// 是否隐藏 PID（显示为 -）
    pub hide_pid: bool,
    /// 是否隐藏 TTY（显示为 -）
    pub hide_tty: bool,
    /// 是否隐藏 STAT（显示为 -）
    pub hide_stat: bool,
    /// 是否隐藏命令（显示为 -）
    pub hide_command: bool,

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

    // 信号掩码
    /// 待处理信号掩码
    pub sig_pending: u64,
    /// 阻塞信号掩码
    pub sig_blocked: u64,
    /// 忽略信号掩码
    pub sig_ignored: u64,
    /// 捕获信号掩码
    pub sig_caught: u64,

    // 容器元数据
    /// 容器 ID (短格式,前 12 字符)
    pub container_id: Option<String>,
    /// Pod 名称
    pub pod_name: Option<String>,
    /// Kubernetes Namespace
    pub namespace: Option<String>,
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

        // 添加附加状态标志
        // 顺序调整为：< N L s l + (与原生 ps S<sl 保持一致)

        if self.nice < 0 {
            stat.push('<');
        } else if self.nice > 0 {
            stat.push('N');
        }

        // 'L' 表示进程有页面被锁定在内存中
        if self.vm_lck > 0 {
            stat.push('L');
        }

        if self.is_session_leader() {
            stat.push('s');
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
    /// 终端前台进程组 ID
    Tpgid,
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
    /// 启动时间（表头 STIME）
    Stime,
    /// 启动时间（表头 START，用于 BSD u 格式）
    Start,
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
    /// 待处理信号掩码 (PENDING)
    Pending,
    /// 阻塞信号掩码 (BLOCKED)
    Blocked,
    /// 忽略信号掩码 (IGNORED)
    Ignored,
    /// 捕获信号掩码 (CAUGHT)
    Caught,
    /// 主要页面错误数 (MAJFL)
    Majflt,
    /// 文本驻留集大小 (TRS)
    Trs,
    /// 数据驻留集大小 (DRS)
    Drs,
    /// 容器 ID (CTID)
    Ctid,
    /// Pod 名称 (POD)
    Pod,
    /// Kubernetes Namespace (NS)
    Ns,
}

impl FormatSpecifier {
    /// 获取表头名称
    pub fn header(&self) -> &'static str {
        match self {
            Self::Pid => "PID",
            Self::Ppid => "PPID",
            Self::Pgid => "PGID",
            Self::Sid => "SID",
            Self::Tpgid => "TPGID",
            Self::Uid | Self::Euid | Self::Ruid => "UID",
            Self::User | Self::Euser | Self::Ruser => "USER",
            Self::Fuser => "UID",
            Self::Gid | Self::Egid | Self::Rgid => "GID",
            Self::Group | Self::Egroup | Self::Rgroup => "GROUP",
            Self::Tty => "TT",
            Self::Stat => "STAT",
            Self::State => "S",
            Self::Time => "TIME",
            Self::Etime => "ELAPSED",
            Self::Stime => "STIME",
            Self::Start => "STARTED",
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
            Self::Pending => "PENDING",
            Self::Blocked => "BLOCKED",
            Self::Ignored => "IGNORED",
            Self::Caught => "CAUGHT",
            Self::Majflt => "MAJFL",
            Self::Trs => "TRS",
            Self::Drs => "DRS",
            Self::Ctid => "CTID",
            Self::Pod => "POD",
            Self::Ns => "NS",
        }
    }

    /// 获取默认宽度
    ///
    /// 列宽与原生 procps-ng ps 保持一致
    pub fn default_width(&self) -> usize {
        match self {
            // PID 相关列：原生 ps 默认宽度为 5
            Self::Pid => 5,
            Self::Ppid => 5,
            Self::Pgid => 5,
            Self::Sid => 5,
            Self::Tpgid => 5,
            Self::Lwp => 5,
            // UID/GID 列：原生 ps 默认宽度为 5
            Self::Uid | Self::Euid | Self::Ruid | Self::Gid | Self::Egid | Self::Rgid => 5,
            // USER 列：原生 ps 默认宽度为 8（超过时截断加+）
            Self::User | Self::Euser | Self::Ruser => 8,
            // FUSER 列（-f 格式的 UID 列）：原生 ps 默认宽度为 8
            Self::Fuser => 8,
            // GROUP 列：原生 ps 默认宽度为 8
            Self::Group | Self::Egroup | Self::Rgroup => 8,
            // TTY 列：原生 ps 默认宽度为 8
            Self::Tty => 8,
            // STAT 列：原生 ps 默认宽度为 4
            Self::Stat => 4,
            // S 列（单字符状态）：原生 ps 默认宽度为 1
            Self::State => 1,
            // TIME 列：原生 ps 默认宽度为 8（HH:MM:SS 格式）
            Self::Time => 8,
            // ELAPSED 列：原生 ps 默认宽度为 11
            Self::Etime => 11,
            // STIME 列：原生 ps 默认宽度为 5
            Self::Stime => 5,
            // START 列：原生 ps 默认宽度为 5
            Self::Start => 5,
            // COMM 列：原生 ps 默认宽度为 15
            Self::Comm => 15,
            // 命令列：无限宽度（最后一列）
            Self::Args | Self::Cmd | Self::CmdFull => 0,
            // %CPU/%MEM 列：原生 ps 默认宽度为 4
            Self::Pcpu | Self::Pmem => 4,
            // VSZ 列：原生 ps 默认宽度为 6
            Self::Vsz => 6,
            // RSS 列：原生 ps 默认宽度为 5
            Self::Rss => 5,
            // SZ 列：原生 ps 默认宽度为 5（固定宽度，可向左扩展）
            Self::Sz => 5,
            // NI 列：原生 ps 默认宽度为 3
            Self::Nice => 3,
            // PRI 列：原生 ps 默认宽度为 3
            Self::Pri => 3,
            // NLWP 列：原生 ps 默认宽度为 4
            Self::Nlwp => 4,
            // WCHAN 列：原生 ps 默认宽度为 6（固定宽度，超过截断）
            Self::Wchan => 6,
            // F 列：原生 ps 默认宽度为 1
            Self::Flags => 1,
            // C 列：原生 ps 默认宽度为 2
            Self::C => 2,
            // CLS 列：原生 ps 默认宽度为 3
            Self::Cls => 3,
            // PSR 列：原生 ps 默认宽度为 3
            Self::Psr => 3,
            // ADDR 列：原生 ps 默认宽度为 4（固定宽度，显示 -）
            Self::Addr => 4,
            // 信号掩码列：原生 ps 默认宽度为 16（十六进制格式）
            Self::Pending | Self::Blocked | Self::Ignored | Self::Caught => 16,
            // MAJFL 列：原生 ps 默认宽度为 6
            Self::Majflt => 6,
            // TRS 列：原生 ps 默认宽度为 5
            Self::Trs => 5,
            // DRS 列：原生 ps 默认宽度为 5
            Self::Drs => 5,
            // 容器 ID 列：默认宽度为 12（短格式容器 ID）
            Self::Ctid => 12,
            // Pod 名称列：默认宽度为 20
            Self::Pod => 20,
            // Namespace 列：默认宽度为 15
            Self::Ns => 15,
        }
    }

    /// 获取对齐方式（true 为右对齐，false 为左对齐）
    ///
    /// 注意：这是默认对齐方式。某些格式（如 UserOriented）可能会覆盖此设置。
    /// Stime、Start 列在 ps 格式中是左对齐的，不在此列表中。
    /// Time 列默认右对齐，但在 UserOriented 格式中通过硬编码表头处理。
    pub fn is_right_aligned(&self) -> bool {
        matches!(
            self,
            Self::Pid
                | Self::Ppid
                | Self::Pgid
                | Self::Sid
                | Self::Tpgid
                | Self::Uid
                | Self::Euid
                | Self::Ruid
                | Self::Gid
                | Self::Egid
                | Self::Rgid
                | Self::Time
                | Self::Etime
                | Self::Start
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
                | Self::Pending
                | Self::Blocked
                | Self::Ignored
                | Self::Caught
                | Self::Majflt
                | Self::Trs
                | Self::Drs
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
            Self::Wchan
                | Self::Addr
                | Self::Flags
                | Self::State
                | Self::C
                | Self::Sz
                | Self::Time
                | Self::Stat
        )
    }

    /// 检查是否允许数据向左扩展（不填充空格）
    ///
    /// 某些列（如 ADDR）在原生 ps 中不会填充空格到固定宽度，
    /// 而是让后续列的数据向左扩展。
    pub fn allows_left_expansion(&self) -> bool {
        matches!(
            self,
            Self::Addr | Self::Uid | Self::Fuser | Self::User | Self::Euser | Self::Ruser
        )
    }

    /// 获取最小宽度
    ///
    /// 某些列有最小宽度要求，即使数据较短也不会缩小到最小宽度以下。
    /// 这确保了输出格式的一致性。
    pub fn min_width(&self) -> usize {
        match self {
            // PID 相关列最小宽度为 5
            Self::Pid | Self::Ppid | Self::Pgid | Self::Sid | Self::Tpgid | Self::Lwp => 5,
            // UID/GID 列最小宽度为 5
            Self::Uid | Self::Euid | Self::Ruid | Self::Gid | Self::Egid | Self::Rgid => 5,
            // USER 列最小宽度为 8
            Self::User | Self::Euser | Self::Ruser | Self::Fuser => 8,
            // GROUP 列最小宽度为 8
            Self::Group | Self::Egroup | Self::Rgroup => 8,
            // TTY 列最小宽度为 8
            Self::Tty => 8,
            // STAT 列最小宽度为 4
            Self::Stat => 4,
            // S 列最小宽度为 1
            Self::State => 1,
            // TIME 列最小宽度为 8
            Self::Time => 8,
            // STIME/START 列最小宽度为 5
            Self::Stime | Self::Start => 5,
            // %CPU/%MEM 列最小宽度为 4
            Self::Pcpu | Self::Pmem => 4,
            // VSZ 列最小宽度为 6
            Self::Vsz => 6,
            // RSS 列最小宽度为 5
            Self::Rss => 5,
            // SZ 列最小宽度为 5
            Self::Sz => 5,
            // NI/PRI 列最小宽度为 3
            Self::Nice | Self::Pri => 3,
            // WCHAN 列最小宽度为 6
            Self::Wchan => 6,
            // F 列最小宽度为 1
            Self::Flags => 1,
            // C 列最小宽度为 2
            Self::C => 2,
            // CLS/PSR 列最小宽度为 3
            Self::Cls | Self::Psr => 3,
            // ADDR 列最小宽度为 4
            Self::Addr => 4,
            // 信号掩码列最小宽度为 16
            Self::Pending | Self::Blocked | Self::Ignored | Self::Caught => 16,
            // MAJFL 列最小宽度为 6
            Self::Majflt => 6,
            // TRS/DRS 列最小宽度为 5
            Self::Trs | Self::Drs => 5,
            // 容器列最小宽度
            Self::Ctid => 12, // 容器 ID 短格式为 12 字符
            Self::Pod => 10,  // Pod 名称最小宽度
            Self::Ns => 10,   // Namespace 最小宽度
            // 其他列使用表头长度作为最小宽度
            _ => self.header().len(),
        }
    }

    /// 获取所有格式说明符
    pub fn all() -> &'static [FormatSpecifier] {
        &[
            Self::Pid,
            Self::Ppid,
            Self::Pgid,
            Self::Sid,
            Self::Tpgid,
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
            Self::Start,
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
            Self::Pending,
            Self::Blocked,
            Self::Ignored,
            Self::Caught,
            Self::Majflt,
            Self::Trs,
            Self::Drs,
            Self::Ctid,
            Self::Pod,
            Self::Ns,
        ]
    }

    /// 获取格式说明符的名称（用于 -o 选项）
    pub fn name(&self) -> &'static str {
        match self {
            Self::Pid => "pid",
            Self::Ppid => "ppid",
            Self::Pgid => "pgid",
            Self::Sid => "sid",
            Self::Tpgid => "tpgid",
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
            Self::Start => "start",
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
            Self::Pending => "pending",
            Self::Blocked => "blocked",
            Self::Ignored => "ignored",
            Self::Caught => "caught",
            Self::Majflt => "maj_flt",
            Self::Trs => "trs",
            Self::Drs => "drs",
            Self::Ctid => "ctid",
            Self::Pod => "pod",
            Self::Ns => "ns",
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
            "tpgid" => Ok(Self::Tpgid),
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
            "stime" | "start_time" => Ok(Self::Stime),
            "start" | "lstart" => Ok(Self::Start),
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
            "pending" | "sig" => Ok(Self::Pending),
            "blocked" | "sigmask" => Ok(Self::Blocked),
            "ignored" | "sigignore" => Ok(Self::Ignored),
            "caught" | "sigcatch" => Ok(Self::Caught),
            "maj_flt" | "majflt" => Ok(Self::Majflt),
            "trs" => Ok(Self::Trs),
            "drs" => Ok(Self::Drs),
            "ctid" | "containerid" | "container_id" => Ok(Self::Ctid),
            "pod" | "podname" | "pod_name" => Ok(Self::Pod),
            "ns" | "namespace" => Ok(Self::Ns),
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

/// 格式 Personality
///
/// 区分 BSD 和 UNIX 风格的格式行为。
/// 不同的 personality 会影响默认列配置、表头格式等。
///
/// # 示例
///
/// ```rust
/// use ps::types::{FormatPersonality, FormatSpecifier};
///
/// // 默认为 UNIX personality
/// let personality = FormatPersonality::default();
/// assert_eq!(personality, FormatPersonality::Unix);
///
/// // BSD personality 会在默认格式中添加 STAT 列
/// let bsd = FormatPersonality::Bsd;
/// let columns = bsd.default_columns();
/// assert!(columns.iter().any(|c| *c == FormatSpecifier::Stat));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FormatPersonality {
    /// UNIX/POSIX 风格
    ///
    /// 使用带连字符的参数（如 `-e`、`-f`、`-l`）时启用。
    /// 默认格式：PID TTY TIME CMD
    #[default]
    Unix,
    /// BSD 风格
    ///
    /// 使用不带连字符的参数（如 `a`、`x`、`r`）时启用。
    /// 默认格式：PID TTY STAT TIME COMMAND
    Bsd,
}

impl FormatPersonality {
    /// 从 CLI 参数推断 personality
    ///
    /// 当使用 BSD 风格参数（不带连字符的参数，如 `a`、`x`、`r`、`w`、`T`、`k`）时，
    /// 返回 BSD personality；否则返回 UNIX personality。
    ///
    /// # 参数
    ///
    /// - `cli`: 命令行参数
    ///
    /// # 返回值
    ///
    /// 推断出的 personality
    pub fn from_cli(cli: &crate::cli::Cli) -> Self {
        // 检查是否使用了 BSD 风格的选择选项
        // T 选项（bsd_current_terminal）是 BSD 风格选项
        // -T 选项（current_terminal 但不是 bsd_current_terminal）是 UNIX 风格选项
        let has_bsd_selection = cli.bsd_all_with_tty
            || cli.bsd_no_tty
            || cli.bsd_running_only
            || cli.bsd_current_terminal;

        // 检查是否使用了 BSD 风格的格式选项
        let has_bsd_format = cli.bsd_user_format
            || cli.bsd_jobs
            || cli.bsd_long
            || cli.bsd_signal
            || cli.bsd_vm
            || cli.bsd_forest;

        // 检查是否使用了其他 BSD 风格选项（包括 w/ww 宽输出选项和 k 排序选项）
        let has_bsd_other = cli.bsd_threads_as_processes
            || cli.bsd_true_command
            || cli.bsd_show_env
            || cli.bsd_numeric
            || cli.bsd_show_threads
            || cli.bsd_sort.is_some()
            || !cli.bsd_pid.is_empty()
            || !cli.bsd_tty.is_empty()
            || !cli.bsd_user.is_empty()
            || cli.bsd_format.is_some()
            || cli.bsd_wide;

        if has_bsd_selection || has_bsd_format || has_bsd_other {
            Self::Bsd
        } else {
            Self::Unix
        }
    }

    /// 获取默认格式的列
    ///
    /// BSD personality 的默认格式包含 STAT 列，并使用 COMMAND（完整命令行）。
    /// UNIX personality 的默认格式使用 CMD（命令名）。
    ///
    /// # 返回值
    ///
    /// 默认格式的列列表
    pub fn default_columns(&self) -> Vec<FormatSpecifier> {
        match self {
            Self::Unix => vec![
                FormatSpecifier::Pid,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Cmd,
            ],
            Self::Bsd => vec![
                FormatSpecifier::Pid,
                FormatSpecifier::Tty,
                FormatSpecifier::Stat,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
            ],
        }
    }

    /// 获取 TTY 列的默认宽度
    ///
    /// BSD 和 UNIX personality 使用相同的 TTY 列宽度（8 字符）。
    ///
    /// # 返回值
    ///
    /// TTY 列的默认宽度
    pub fn tty_width(&self) -> usize {
        8
    }

    /// 检查是否是 BSD personality
    pub fn is_bsd(&self) -> bool {
        matches!(self, Self::Bsd)
    }

    /// 检查是否是 UNIX personality
    pub fn is_unix(&self) -> bool {
        matches!(self, Self::Unix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stat_string_order() {
        let mut info = ProcessInfo::default();
        info.state = ProcessState::Sleeping;
        info.nice = -1; // <
        info.sid = 1;
        info.pid = 1; // session leader: s
        info.num_threads = 2; // l

        // 期望: S<sl (State, Nice, Session, Threads)
        assert_eq!(info.stat_string(), "S<sl");

        // 测试更多组合
        let mut info2 = ProcessInfo::default();
        info2.state = ProcessState::Running; // R
        info2.nice = 1; // N
        info2.vm_lck = 1; // L
        info2.sid = 1;
        info2.pid = 1; // s
        info2.num_threads = 2; // l
        info2.tty_nr = 1;
        info2.tpgid = 1;
        info2.pgid = 1; // +

        // 期望: RNLsl+ (State, Nice, Lock, Session, Threads, Foreground)
        assert_eq!(info2.stat_string(), "RNLsl+");
    }
}
