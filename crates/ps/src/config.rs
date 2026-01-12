//! 运行时配置模块
//!
//! 本模块负责从命令行参数构建运行时配置。

use crate::cli::Cli;
use crate::error::{PsError, Result};
use crate::types::{FormatSpecifier, SortKey};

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
}

/// 选择配置
#[derive(Debug, Clone, Default)]
pub struct SelectionConfig {
    /// 显示所有进程
    pub all: bool,
    /// 显示所有有 TTY 的进程
    pub all_with_tty: bool,
    /// 显示所有进程（除会话领导者）
    pub all_no_leaders: bool,
    /// 反向选择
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
    /// 只显示运行中的进程
    pub running_only: bool,
    /// 显示没有控制终端的进程
    pub no_tty: bool,
    /// 显示当前终端的进程
    pub current_terminal: bool,
    /// 快速模式
    pub quick_mode: bool,
}

/// 格式配置
#[derive(Debug, Clone, Default)]
pub struct FormatConfig {
    /// 格式风格
    pub style: FormatStyle,
    /// 自定义格式字符串
    pub custom_format: Option<String>,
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
                FormatSpecifier::Comm,
            ],
            Self::Full => vec![
                FormatSpecifier::User,
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::C,
                FormatSpecifier::Stime,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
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
                FormatSpecifier::Comm,
            ],
            Self::ExtraFull => vec![
                FormatSpecifier::User,
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::C,
                FormatSpecifier::Sz,
                FormatSpecifier::Rss,
                FormatSpecifier::Psr,
                FormatSpecifier::Stime,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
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
                FormatSpecifier::Stime,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
            ],
            Self::Jobs => vec![
                FormatSpecifier::Pid,
                FormatSpecifier::Pgid,
                FormatSpecifier::Sid,
                FormatSpecifier::Tty,
                FormatSpecifier::Time,
                FormatSpecifier::Comm,
            ],
            Self::BsdJobs => vec![
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::Pgid,
                FormatSpecifier::Sid,
                FormatSpecifier::Tty,
                FormatSpecifier::State,
                FormatSpecifier::User,
                FormatSpecifier::Time,
                FormatSpecifier::Args,
            ],
            Self::BsdLong => vec![
                FormatSpecifier::Flags,
                FormatSpecifier::Uid,
                FormatSpecifier::Pid,
                FormatSpecifier::Ppid,
                FormatSpecifier::C,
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
                FormatSpecifier::Vsz,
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
#[derive(Debug, Clone)]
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

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            no_headers: false,
            repeat_headers: false,
            width: None,
            unlimited_width: false,
            cumulative: false,
        }
    }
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
        let mut config = Config::default();

        // 构建选择配置
        config.selection = build_selection_config(cli)?;

        // 构建格式配置
        config.format = build_format_config(cli)?;

        // 构建排序配置
        config.sort = build_sort_config(cli)?;

        // 构建输出配置
        config.output = build_output_config(cli);

        // 构建线程配置
        config.threads = build_threads_config(cli);

        Ok(config)
    }
}

fn build_selection_config(cli: &Cli) -> Result<SelectionConfig> {
    let mut config = SelectionConfig::default();

    // 基本选择选项
    config.all = cli.all_a || cli.all_e;
    config.all_with_tty = cli.all_with_tty || cli.bsd_all_with_tty;
    config.all_no_leaders = cli.all_no_leaders;
    config.deselect = cli.deselect;
    config.running_only = cli.bsd_running_only;
    config.no_tty = cli.bsd_no_tty;
    config.current_terminal = cli.current_terminal;

    // 列表选择选项
    config.pids = cli.pid.clone();
    config.pids.extend(cli.bsd_pid.clone());
    if !cli.quick_pid.is_empty() {
        config.pids.extend(cli.quick_pid.clone());
        config.quick_mode = true;
    }

    config.ppids = cli.ppid.clone();
    config.effective_users = cli.effective_user.clone();
    config.effective_users.extend(cli.bsd_user.clone());
    config.real_users = cli.real_user.clone();
    config.effective_groups = cli.effective_group.clone();
    config.real_groups = cli.real_group.clone();
    config.ttys = cli.tty.clone();
    config.ttys.extend(cli.bsd_tty.clone());
    config.commands = cli.command.clone();
    config.sids = cli.sid.clone();

    Ok(config)
}

fn build_format_config(cli: &Cli) -> Result<FormatConfig> {
    let mut config = FormatConfig::default();

    // 确定格式风格
    config.style = if cli.format.is_some() || cli.bsd_format.is_some() {
        config.custom_format = cli.format.clone().or_else(|| cli.bsd_format.clone());
        FormatStyle::Custom
    } else if cli.extra_full {
        FormatStyle::ExtraFull
    } else if cli.full {
        FormatStyle::Full
    } else if cli.long {
        FormatStyle::Long
    } else if cli.bsd_long {
        FormatStyle::BsdLong
    } else if cli.bsd_user_format {
        FormatStyle::UserOriented
    } else if cli.jobs {
        FormatStyle::Jobs
    } else if cli.bsd_jobs {
        FormatStyle::BsdJobs
    } else if cli.bsd_signal {
        FormatStyle::Signal
    } else if cli.bsd_vm {
        FormatStyle::VirtualMemory
    } else {
        FormatStyle::Default
    };

    // 其他格式选项
    config.show_forest = cli.bsd_forest;
    config.show_hierarchy = cli.hierarchy;
    config.true_command = cli.bsd_true_command;
    config.show_env = cli.bsd_show_env;
    config.numeric = cli.bsd_numeric;
    config.show_class = cli.show_class;

    Ok(config)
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
        cumulative: cli.cumulative,
    }
}

fn build_threads_config(cli: &Cli) -> ThreadsConfig {
    ThreadsConfig {
        show_lwp: cli.show_lwp,
        show_threads: cli.show_threads || cli.bsd_show_threads,
        threads_as_processes: cli.bsd_threads_as_processes,
        show_spid: cli.current_terminal,
    }
}
