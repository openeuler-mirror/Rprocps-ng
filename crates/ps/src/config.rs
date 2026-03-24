//! 运行时配置模块
//!
//! 本模块负责从命令行参数构建运行时配置。
//!
//! # 配置结构
//!
//! 配置分为以下几个部分：
//!
//! - `SelectionConfig`: 进程选择配置（按 PID、用户、组等筛选）
//! - `FormatConfig`: 输出格式配置（预定义格式或自定义格式）
//! - `SortConfig`: 排序配置（排序键和方向）
//! - `OutputConfig`: 输出选项配置（表头、宽度等）
//! - `ThreadsConfig`: 线程显示配置
//!
//! # 示例
//!
//! ```rust,no_run
//! use ps::cli;
//! use ps::Config;
//!
//! let cli_args = cli::parse();
//! let config = Config::from_cli(&cli_args).expect("配置解析失败");
//!
//! // 检查是否显示所有进程
//! if config.selection.all {
//!     println!("显示所有进程");
//! }
//! ```

use crate::cli::Cli;
use crate::error::{PsError, Result};
use crate::types::{FormatPersonality, FormatSpecifier, SortKey};
use libc;
use std::ffi::CString;

/// 运行时配置
#[derive(Debug, Clone, Default)]
pub struct Config {
    /// 选择配置
    pub selection: SelectionConfig,
    /// 格式配置
    pub format: FormatConfig,
    /// 排序配置
    pub sort: SortConfig,
    /// 输出配置
    pub output: OutputConfig,
    /// 线程配置
    pub threads: ThreadsConfig,
    /// 容器感知配置
    pub container_aware: ContainerAwareConfig,
}

/// 容器感知配置
#[derive(Debug, Clone, Default)]
pub struct ContainerAwareConfig {
    /// 是否启用容器感知功能
    pub enabled: bool,
    /// 是否显式禁用容器感知功能
    pub disabled: bool,
}

/// 选择配置
#[derive(Debug, Clone, Default)]
pub struct SelectionConfig {
    /// 显示所有进程 (-A, -e)
    pub all: bool,
    /// UNIX 风格 -a: 显示所有有 TTY 的进程（除会话领导者）
    pub unix_all_with_tty: bool,
    /// BSD 风格 a: 显示所有有 TTY 的进程（包括其他用户）
    pub all_with_tty: bool,
    /// 显示所有进程（除会话领导者）(-d)
    pub all_no_leaders: bool,
    /// 反向选择 (-N, --deselect)
    pub deselect: bool,
    /// 按 PID 选择
    pub pids: Vec<i32>,
    /// 按父 PID 选择
    pub ppids: Vec<i32>,
    /// 按有效用户选择
    pub effective_users: Vec<String>,
    /// 按真实用户选择
    pub real_users: Vec<String>,
    /// 按有效组选择
    pub effective_groups: Vec<String>,
    /// 按真实组选择
    pub real_groups: Vec<String>,
    /// 按终端选择
    pub ttys: Vec<String>,
    /// 按命令名选择
    pub commands: Vec<String>,
    /// 按会话 ID 选择
    pub sids: Vec<i32>,
    /// 只显示运行中的进程 (BSD r)
    pub running_only: bool,
    /// 显示没有控制终端的进程 (BSD x)
    pub no_tty: bool,
    /// 显示当前终端的进程 (T)
    pub current_terminal: bool,
    /// 快速模式 (-q, --quick-pid)
    pub quick_mode: bool,
    /// 累积模式 (-S, --cumulative) - 显示当前用户所有有 TTY 的进程
    pub cumulative: bool,
    /// BSD 默认选择：显示当前用户的所有有 TTY 的进程
    pub bsd_default: bool,
    /// 按容器 ID 选择
    pub containers: Vec<String>,
    /// 按 Pod 名称选择
    pub pods: Vec<String>,
    /// 按 Namespace 选择
    pub namespaces: Vec<String>,
    /// 显式禁用容器感知功能
    pub no_container: bool,
}

/// 格式配置
#[derive(Debug, Clone, Default)]
pub struct FormatConfig {
    /// 格式风格
    pub style: FormatStyle,
    /// 格式 Personality（BSD 或 UNIX）
    pub personality: FormatPersonality,
    /// 自定义格式字符串
    pub custom_format: Option<String>,
    /// 预加载格式字符串 (-O 选项)
    pub preload_format: Option<String>,
    /// 显示进程树
    pub show_forest: bool,
    /// 显示进程层级
    pub show_hierarchy: bool,
    /// 显示真实命令名
    pub true_command: bool,
    /// 在命令后显示环境变量
    pub show_env: bool,
    /// 显示数字 UID 和 WCHAN
    pub numeric: bool,
    /// 与 -l 一起使用时显示调度类
    pub show_class: bool,
    /// 显示 SPID 列 (-T 选项)
    pub show_spid: bool,
    /// 显示 LWP/NLWP 列 (-L 选项)
    pub show_lwp: bool,
    /// -S 选项：改变默认格式（添加 STAT 列，显示完整命令）
    pub show_all_tty_format: bool,
    /// 是否在进程树中按 PID 降序排序根进程（用于 BSD 默认模式）
    pub sort_roots_descending: bool,
}

/// 格式风格
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum FormatStyle {
    /// 默认格式：PID, TTY, TIME, CMD
    #[default]
    Default,
    /// 完整格式 (-f): UID, PID, PPID, C, STIME, TTY, TIME, CMD
    Full,
    /// 长格式 (-l): F, S, UID, PID, PPID, C, PRI, NI, ADDR, SZ, WCHAN, TTY, TIME, CMD
    Long,
    /// 长完整格式 (-l -f): F, S, UID, PID, PPID, C, PRI, NI, ADDR, SZ, WCHAN, STIME, TTY, TIME, CMD
    LongFull,
    /// 额外完整格式 (-F): UID, PID, PPID, C, SZ, RSS, PSR, STIME, TTY, TIME, CMD
    ExtraFull,
    /// 用户导向格式 (u): USER, PID, %CPU, %MEM, VSZ, RSS, TTY, STAT, START, TIME, COMMAND
    UserOriented,
    /// 作业格式 (-j): PID, PGID, SID, TTY, TIME, CMD
    Jobs,
    /// BSD 作业控制格式 (j)
    BsdJobs,
    /// BSD 长格式 (l)
    BsdLong,
    /// 信号格式 (s): UID, PID, PENDING, BLOCKED, IGNORED, CAUGHT, STAT, TTY, TIME, COMMAND
    Signal,
    /// 虚拟内存格式 (v): PID, TTY, STAT, TIME, MAJFL, TRS, DRS, RSS, %MEM, COMMAND
    VirtualMemory,
    /// 自定义格式
    Custom,
}

impl FormatStyle {
    /// 获取格式风格对应的列定义
    pub fn columns(&self) -> Vec<FormatSpecifier> {
        match self {
            Self::Default => vec![
                FormatSpecifier::Pid,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Cmd,
            ],
            Self::Full => vec![
                FormatSpecifier::Fuser,
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::C,
                FormatSpecifier::Stime,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::CmdFull,
            ],
            Self::Long => vec![
                FormatSpecifier::Flags,
                FormatSpecifier::State,
                FormatSpecifier::Uid,
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::C,
                FormatSpecifier::Pri,
                FormatSpecifier::Nice,
                FormatSpecifier::Addr,
                FormatSpecifier::Sz,
                FormatSpecifier::Wchan,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Cmd,
            ],
            Self::LongFull => vec![
                FormatSpecifier::Flags,
                FormatSpecifier::State,
                FormatSpecifier::Fuser,
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::C,
                FormatSpecifier::Pri,
                FormatSpecifier::Nice,
                FormatSpecifier::Addr,
                FormatSpecifier::Sz,
                FormatSpecifier::Wchan,
                FormatSpecifier::Stime,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::CmdFull,
            ],
            Self::ExtraFull => vec![
                FormatSpecifier::Fuser,
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::C,
                FormatSpecifier::Sz,
                FormatSpecifier::Rss,
                FormatSpecifier::Psr,
                FormatSpecifier::Stime,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::CmdFull,
            ],
            Self::UserOriented => vec![
                FormatSpecifier::User,
                FormatSpecifier::Pid,
                FormatSpecifier::Pcpu,
                FormatSpecifier::Pmem,
                FormatSpecifier::Vsz,
                FormatSpecifier::Rss,
                FormatSpecifier::Tty,
                FormatSpecifier::Stat,
                FormatSpecifier::Start,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
            ],
            Self::Jobs => vec![
                FormatSpecifier::Pid,
                FormatSpecifier::Pgid,
                FormatSpecifier::Sid,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Cmd,
            ],
            Self::BsdJobs => vec![
                FormatSpecifier::Ppid,
                FormatSpecifier::Pid,
                FormatSpecifier::Pgid,
                FormatSpecifier::Sid,
                FormatSpecifier::Tty,
                FormatSpecifier::Tpgid,
                FormatSpecifier::Stat,
                FormatSpecifier::Uid,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
            ],
            Self::BsdLong => vec![
                FormatSpecifier::Flags,
                FormatSpecifier::Uid,
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::Pri,
                FormatSpecifier::Nice,
                FormatSpecifier::Vsz,
                FormatSpecifier::Rss,
                FormatSpecifier::Wchan,
                FormatSpecifier::Stat,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
            ],
            Self::Signal => vec![
                FormatSpecifier::Uid,
                FormatSpecifier::Pid,
                FormatSpecifier::Pending,
                FormatSpecifier::Blocked,
                FormatSpecifier::Ignored,
                FormatSpecifier::Caught,
                FormatSpecifier::Stat,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
            ],
            Self::VirtualMemory => vec![
                FormatSpecifier::Pid,
                FormatSpecifier::Tty,
                FormatSpecifier::Stat,
                FormatSpecifier::Time,
                FormatSpecifier::Majflt,
                FormatSpecifier::Trs,
                FormatSpecifier::Drs,
                FormatSpecifier::Rss,
                FormatSpecifier::Pmem,
                FormatSpecifier::Args,
            ],
            Self::Custom => vec![],
        }
    }
}

/// 排序配置
#[derive(Debug, Clone, Default)]
pub struct SortConfig {
    /// 排序键列表
    pub keys: Vec<SortKey>,
}

/// 输出配置
#[derive(Debug, Clone, Default)]
pub struct OutputConfig {
    /// 不打印表头
    pub no_headers: bool,
    /// 每页重复表头
    pub repeat_headers: bool,
    /// 输出宽度
    pub width: Option<usize>,
    /// 无限宽度
    pub unlimited_width: bool,
    /// 包含已终止子进程数据
    pub cumulative: bool,
}

/// 线程配置
#[derive(Debug, Clone, Default)]
pub struct ThreadsConfig {
    /// 显示 LWP 和 NLWP 列
    pub show_lwp: bool,
    /// 在进程后显示线程
    pub show_threads: bool,
    /// 将线程显示为进程
    pub threads_as_processes: bool,
    /// 显示 SPID 列
    pub show_spid: bool,
}

impl Config {
    /// 从 CLI 参数构建配置
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        Ok(Config {
            selection: build_selection_config(cli)?,
            format: build_format_config(cli)?,
            sort: build_sort_config(cli)?,
            output: build_output_config(cli),
            threads: build_threads_config(cli),
            container_aware: build_container_aware_config(cli),
        })
    }
}

fn build_selection_config(cli: &Cli) -> Result<SelectionConfig> {
    // 解析并合并 PID 列表
    let mut pids = parse_pids(&cli.pid)?;
    pids.extend(cli.bsd_pid.clone());

    // Quick PID
    let quick_pids = parse_pids(&cli.quick_pid)?;
    let quick_mode = !quick_pids.is_empty();
    if quick_mode {
        pids.extend(quick_pids);
    }

    // PPID
    let ppids = parse_pids(&cli.ppid)?;

    // SID
    let sids = parse_pids(&cli.sid)?;

    // 合并有效用户列表并验证
    let mut effective_users = cli.effective_user.clone();
    effective_users.extend(cli.bsd_user.clone());
    validate_users(&effective_users)?;

    // 验证真实用户列表
    validate_users(&cli.real_user)?;

    // 验证组列表
    let effective_groups = cli.effective_group.clone();
    validate_groups(&effective_groups)?;
    validate_groups(&cli.real_group)?;

    // 合并终端列表
    let mut ttys = cli.tty.clone();
    ttys.extend(cli.bsd_tty.clone());

    // 检查是否有显式的选择条件
    let has_explicit_selection = cli.all_a
        || cli.all_e
        || cli.all_with_tty
        || cli.bsd_all_with_tty
        || cli.all_no_leaders
        || cli.deselect
        || cli.bsd_running_only
        || cli.bsd_no_tty
        || cli.current_terminal
        || !pids.is_empty()
        || !ppids.is_empty()
        || !effective_users.is_empty()
        || !cli.real_user.is_empty()
        || !cli.effective_group.is_empty()
        || !cli.real_group.is_empty()
        || !ttys.is_empty()
        || !cli.command.is_empty()
        || !sids.is_empty()
        || !cli.container.is_empty()
        || !cli.pod.is_empty()
        || !cli.namespace_filter.is_empty()
        || quick_mode;

    let personality = FormatPersonality::from_cli(cli);
    let bsd_default = personality == FormatPersonality::Bsd && !has_explicit_selection;

    Ok(SelectionConfig {
        all: cli.all_a || cli.all_e,
        unix_all_with_tty: cli.all_with_tty,
        all_with_tty: cli.bsd_all_with_tty,
        all_no_leaders: cli.all_no_leaders,
        deselect: cli.deselect,
        running_only: cli.bsd_running_only,
        no_tty: cli.bsd_no_tty,
        current_terminal: cli.current_terminal,
        pids,
        ppids,
        effective_users,
        real_users: cli.real_user.clone(),
        effective_groups: cli.effective_group.clone(),
        real_groups: cli.real_group.clone(),
        ttys,
        commands: cli.command.clone(),
        sids,
        quick_mode,
        cumulative: cli.show_all_tty,
        bsd_default,
        containers: cli.container.clone(),
        pods: cli.pod.clone(),
        namespaces: cli.namespace_filter.clone(),
        no_container: cli.no_container,
    })
}

fn parse_pids(pids_str: &[String]) -> Result<Vec<i32>> {
    let mut pids = Vec::new();
    for pid_str in pids_str {
        pids.push(
            pid_str
                .parse::<i32>()
                .map_err(|_| PsError::InvalidPid(pid_str.clone()))?,
        );
    }
    Ok(pids)
}

fn validate_users(users: &[String]) -> Result<()> {
    for user in users {
        if user.parse::<u32>().is_ok() {
            continue;
        }
        let c_user = CString::new(user.as_str()).map_err(|_| PsError::InvalidUser(user.clone()))?;
        let pwd = unsafe { libc::getpwnam(c_user.as_ptr()) };
        if pwd.is_null() {
            return Err(PsError::InvalidUser(user.clone()));
        }
    }
    Ok(())
}

fn validate_groups(groups: &[String]) -> Result<()> {
    for group in groups {
        if group.parse::<u32>().is_ok() {
            continue;
        }
        let c_group =
            CString::new(group.as_str()).map_err(|_| PsError::InvalidGroup(group.clone()))?;
        let grp = unsafe { libc::getgrnam(c_group.as_ptr()) };
        if grp.is_null() {
            return Err(PsError::InvalidGroup(group.clone()));
        }
    }
    Ok(())
}

fn build_format_config(cli: &Cli) -> Result<FormatConfig> {
    // 推断 personality
    let personality = FormatPersonality::from_cli(cli);

    // 处理 -O 选项（预加载格式）
    let preload_format = cli.format_preload.clone();

    // 确定格式风格和自定义格式
    let (style, custom_format) = if cli.format.is_some() || cli.bsd_format.is_some() {
        (
            FormatStyle::Custom,
            cli.format.clone().or_else(|| cli.bsd_format.clone()),
        )
    } else if cli.extra_full {
        (FormatStyle::ExtraFull, None)
    } else if cli.full && cli.long {
        (FormatStyle::LongFull, None)
    } else if cli.full {
        (FormatStyle::Full, None)
    } else if cli.long {
        (FormatStyle::Long, None)
    } else if cli.bsd_long {
        (FormatStyle::BsdLong, None)
    } else if cli.bsd_user_format {
        (FormatStyle::UserOriented, None)
    } else if cli.jobs {
        (FormatStyle::Jobs, None)
    } else if cli.bsd_jobs {
        (FormatStyle::BsdJobs, None)
    } else if cli.bsd_signal {
        (FormatStyle::Signal, None)
    } else if cli.bsd_vm {
        (FormatStyle::VirtualMemory, None)
    } else {
        (FormatStyle::Default, None)
    };

    // 当使用 BSD personality 时，默认格式应采用 BSD 风格：
    // 在默认格式中加入 STAT 列，并将最后一列改为 COMMAND（Args）
    // 这样与原生 ps 在使用 'a', 'x', 'r' 等 BSD 选项时的表头一致
    // 同时也支持 -S 选项的行为
    let show_all_tty_format = cli.show_all_tty || personality == FormatPersonality::Bsd;

    // -T 选项（UNIX 风格）应显示 SPID 列
    // T 选项（BSD 风格）不显示 SPID 列，使用 BSD 默认格式
    // 检测方式：如果 current_terminal 为 true 且 personality 为 Unix，则是 -T 选项
    let show_spid =
        cli.current_terminal && personality == FormatPersonality::Unix && !cli.bsd_current_terminal;

    // 检查是否有显式的选择条件 (逻辑复制自 build_selection_config)
    let has_explicit_selection = cli.all_a
        || cli.all_e
        || cli.all_with_tty
        || cli.bsd_all_with_tty
        || cli.all_no_leaders
        || cli.deselect
        || cli.bsd_running_only
        || cli.bsd_no_tty
        || cli.current_terminal
        || !cli.pid.is_empty()
        || !cli.bsd_pid.is_empty()
        || !cli.ppid.is_empty()
        || !cli.effective_user.is_empty()
        || !cli.bsd_user.is_empty()
        || !cli.real_user.is_empty()
        || !cli.effective_group.is_empty()
        || !cli.real_group.is_empty()
        || !cli.tty.is_empty()
        || !cli.bsd_tty.is_empty()
        || !cli.command.is_empty()
        || !cli.sid.is_empty()
        || !cli.quick_pid.is_empty();

    // 如果是 BSD 默认模式（即 ps f），原生 ps 会按 PID 倒序排序根进程
    // 这可能是为了把最新的进程显示在最上面？
    // 注意：如果指定了排序选项，此设置可能会被覆盖（但在 formatter 中我们只检查此标志）
    let sort_roots_descending = personality == FormatPersonality::Bsd && !has_explicit_selection;

    Ok(FormatConfig {
        style,
        personality,
        custom_format,
        preload_format,
        show_forest: cli.bsd_forest || cli.forest,
        show_hierarchy: cli.hierarchy,
        true_command: cli.bsd_true_command,
        show_env: cli.bsd_show_env,
        numeric: cli.bsd_numeric,
        show_class: cli.show_class,
        show_spid,
        show_lwp: cli.show_lwp,
        show_all_tty_format,
        sort_roots_descending,
    })
}

fn build_sort_config(cli: &Cli) -> Result<SortConfig> {
    let mut config = SortConfig::default();

    let sort_str = cli.sort.as_ref().or(cli.bsd_sort.as_ref());
    if let Some(sort_spec) = sort_str {
        for key_str in sort_spec.split(',') {
            let key = key_str
                .parse::<SortKey>()
                .map_err(|_| PsError::InvalidSortKey(key_str.to_string()))?;
            config.keys.push(key);
        }
    }

    Ok(config)
}

fn build_output_config(cli: &Cli) -> OutputConfig {
    OutputConfig {
        no_headers: cli.no_headers,
        repeat_headers: cli.repeat_headers,
        width: cli.width,
        unlimited_width: cli.wide > 0,
        cumulative: cli.cumulative || cli.show_all_tty,
    }
}

fn build_threads_config(cli: &Cli) -> ThreadsConfig {
    let is_unix_t = cli.current_terminal && !cli.bsd_current_terminal;
    ThreadsConfig {
        show_lwp: cli.show_lwp,
        show_threads: cli.show_threads || cli.bsd_show_threads,
        threads_as_processes: cli.bsd_threads_as_processes || cli.show_lwp || is_unix_t,
        // T 选项应启用 BSD personality 但不显示 SPID 列
        show_spid: false,
    }
}

fn build_container_aware_config(cli: &Cli) -> ContainerAwareConfig {
    ContainerAwareConfig {
        enabled: libproc::is_container_aware_enabled(),
        disabled: cli.no_container,
    }
}
