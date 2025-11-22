//! 命令行参数定义

/// 原始命令行参数
#[derive(Debug, Clone)]
pub struct RawArgs {
    pub args: Vec<String>,
}

impl RawArgs {
    /// 从环境变量获取命令行参数
    pub fn from_env() -> Self {
        Self {
            args: std::env::args().collect(),
        }
    }

    /// 从字符串数组创建
    pub fn from_vec(args: Vec<String>) -> Self {
        Self { args }
    }
}

/// 解析后的参数
#[derive(Debug, Clone)]
pub struct ParsedArgs {
    /// 选择相关参数
    pub selection: SelectionArgs,
    /// 格式相关参数
    pub format: FormatArgs,
    /// 排序相关参数
    pub sort: SortArgs,
    /// 输出相关参数
    pub output: OutputArgs,
    /// 特殊命令
    pub special: Option<SpecialCommand>,
}

impl Default for ParsedArgs {
    fn default() -> Self {
        Self {
            selection: SelectionArgs::default(),
            format: FormatArgs::default(),
            sort: SortArgs::default(),
            output: OutputArgs::default(),
            special: None,
        }
    }
}

/// 选择参数
#[derive(Debug, Clone, Default)]
pub struct SelectionArgs {
    pub all: bool,              // -A, -e
    pub all_with_tty: bool,     // -a
    pub all_no_leaders: bool,   // -d
    pub deselect: bool,         // -N, --deselect
    pub pids: Vec<i32>,         // -p, --pid
    pub ppids: Vec<i32>,        // --ppid
    pub quick_pids: Vec<i32>,   // -q, --quick-pid
    pub sids: Vec<i32>,         // -s, --sid
    pub ttys: Vec<String>,      // -t, --tty
    pub users: Vec<String>,     // -u, --user
    pub real_users: Vec<String>,// -U, --User
    pub groups: Vec<String>,    // -g, --group
    pub real_groups: Vec<String>,// -G, --Group
    pub commands: Vec<String>,  // -C
    pub bsd_flags: BsdFlags,    // a, x, r, t 等
}

/// BSD 风格标志
#[derive(Debug, Clone, Default)]
pub struct BsdFlags {
    pub a: bool,  // 所有有 TTY 的进程
    pub x: bool,  // 所有进程
    pub r: bool,  // 只显示运行中的进程
    pub t: bool,  // 当前 TTY 的进程
}

/// 格式参数
#[derive(Debug, Clone, Default)]
pub struct FormatArgs {
    pub long: bool,             // -l
    pub full: bool,             // -f
    pub extra_full: bool,       // -F
    pub user_oriented: bool,    // -u
    pub jobs: bool,             // -j
    pub signal: bool,           // -s
    pub vm: bool,               // -v
    pub threads: ThreadsFormat, // -L, -m, -T
    pub custom_format: Option<String>, // -o, --format
    pub bsd_personality: bool,  // BSD 风格格式
    pub show_command_name: bool,// -c
    pub show_environment: bool, // -e (在命令后显示环境变量)
}

/// 线程格式
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ThreadsFormat {
    #[default]
    None,
    ShowLwp,      // -L
    ShowThreads,  // -m
    ShowSpid,     // -T
}

/// 排序参数
#[derive(Debug, Clone, Default)]
pub struct SortArgs {
    pub keys: Vec<SortKey>,
}

#[derive(Debug, Clone)]
pub struct SortKey {
    pub field: String,
    pub descending: bool,
}

impl SortKey {
    pub fn new(field: String, descending: bool) -> Self {
        Self { field, descending }
    }
}

/// 输出参数
#[derive(Debug, Clone, Default)]
pub struct OutputArgs {
    pub no_header: bool,        // --no-headers
    pub width: Option<usize>,   // --width
    pub columns: Option<usize>, // --cols
    pub cumulative: bool,       // -S, --cumulative
}

/// 特殊命令
#[derive(Debug, Clone)]
pub enum SpecialCommand {
    Help(Option<String>),       // --help [section]
    Version,                    // --version, -V
    ShowFormatSpecifiers,       // L (BSD 风格)
}