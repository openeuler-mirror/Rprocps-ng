//! 进程领域模型

/// 进程领域模型
#[derive(Debug, Clone, Default)]
pub struct Process {
    // 基本信息
    pub pid: i32,
    pub ppid: i32,
    pub pgid: i32,
    pub sid: i32,
    
    // 用户和组
    pub uid: u32,
    pub euid: u32,
    pub gid: u32,
    pub egid: u32,
    pub user: String,
    pub group: String,
    
    // 状态
    pub state: ProcessState,
    pub nice: i32,
    pub priority: i32,
    
    // 时间
    pub start_time: u64,
    pub cpu_time: u64,
    pub cpu_percent: f64,
    
    // 内存
    pub vsize: u64,
    pub rss: u64,
    pub mem_percent: f64,
    
    // TTY
    pub tty_nr: i32,
    pub tty_name: Option<String>,
    
    // 命令
    pub comm: String,
    pub cmdline: Vec<String>,
    pub exe: Option<String>,
    
    // 线程
    pub num_threads: i32,
    pub is_thread: bool,
    pub lwp: Option<i32>,
    
    // 其他
    pub wchan: Option<String>,
    pub flags: u32,
}

/// 进程状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProcessState {
    Running,
    Sleeping,
    DiskSleep,
    Zombie,
    Stopped,
    TracingStop,
    Dead,
    #[default]
    Unknown,
}

impl Process {
    /// 是否有 TTY
    pub fn has_tty(&self) -> bool {
        self.tty_nr != 0 || self.tty_name.is_some()
    }
    
    /// 是否是会话领导者
    pub fn is_session_leader(&self) -> bool {
        self.pid == self.sid
    }
    
    /// 是否正在运行
    pub fn is_running(&self) -> bool {
        self.state == ProcessState::Running
    }
    
    /// 获取显示的命令
    pub fn display_command(&self, full: bool) -> String {
        if full && !self.cmdline.is_empty() {
            self.cmdline.join(" ")
        } else {
            self.comm.clone()
        }
    }
}

impl ProcessState {
    /// 从字符创建状态
    pub fn from_char(c: char) -> Self {
        match c {
            'R' => ProcessState::Running,
            'S' => ProcessState::Sleeping,
            'D' => ProcessState::DiskSleep,
            'Z' => ProcessState::Zombie,
            'T' => ProcessState::Stopped,
            't' => ProcessState::TracingStop,
            'X' | 'x' => ProcessState::Dead,
            _ => ProcessState::Unknown,
        }
    }
    
    /// 转换为字符
    pub fn to_char(&self) -> char {
        match self {
            ProcessState::Running => 'R',
            ProcessState::Sleeping => 'S',
            ProcessState::DiskSleep => 'D',
            ProcessState::Zombie => 'Z',
            ProcessState::Stopped => 'T',
            ProcessState::TracingStop => 't',
            ProcessState::Dead => 'X',
            ProcessState::Unknown => '?',
        }
    }
}