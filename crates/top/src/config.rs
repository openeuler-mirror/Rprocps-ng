//! 运行时配置管理

use crate::cli::Cli;
use crate::error::TopError;
use crate::types::{MemoryScale, RunMode, SortKey};

/// 运行时配置
#[derive(Debug, Clone)]
pub struct Config {
    pub mode: RunMode,
    pub delay: f64,
    pub iterations: Option<u64>,
    pub pids: Vec<i32>,
    pub user_filter: Option<String>,
    pub any_user_filter: Option<String>,
    pub show_threads: bool,
    pub sort_key: SortKey,
    pub sort_descending: bool,
    pub show_idle: bool,
    pub show_cmdline: bool,
    pub cumulative_time: bool,
    pub single_cpu: bool,
    pub summary_mem_scale: MemoryScale,
    pub task_mem_scale: MemoryScale,
    pub width: Option<u16>,
    pub secure_mode: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: RunMode::Interactive,
            delay: 3.0,
            iterations: None,
            pids: Vec::new(),
            user_filter: None,
            any_user_filter: None,
            show_threads: false,
            sort_key: SortKey::Cpu,
            sort_descending: true,
            show_idle: true,
            show_cmdline: false,
            cumulative_time: false,
            single_cpu: false,
            summary_mem_scale: MemoryScale::Kibibytes,
            task_mem_scale: MemoryScale::Kibibytes,
            width: None,
            secure_mode: false,
        }
    }
}

impl Config {
    /// 从 CLI 参数构建配置
    pub fn from_cli(cli: &Cli) -> Result<Self, TopError> {
        let mut config = Self::default();

        // 运行模式
        if cli.batch {
            config.mode = RunMode::Batch;
        }

        // 刷新间隔
        if let Some(delay) = cli.delay {
            config.delay = delay;
        }

        // 迭代次数
        config.iterations = cli.iterations;

        // PID 过滤
        if let Some(ref pid_str) = cli.pid {
            config.pids = pid_str
                .split(',')
                .map(|s| {
                    s.trim()
                        .parse::<i32>()
                        .map_err(|_| TopError::InvalidPid(s.to_string()))
                })
                .collect::<Result<Vec<_>, _>>()?;
        }

        // 用户过滤
        config.user_filter = cli.filter_euser.clone();
        config.any_user_filter = cli.filter_any_user.clone();

        // 显示选项
        config.show_threads = cli.threads;
        config.show_idle = !cli.idle_toggle;
        config.show_cmdline = cli.cmdline_toggle;
        config.cumulative_time = cli.accum_time_toggle;
        config.single_cpu = cli.single_cpu_toggle;
        config.secure_mode = cli.secure_mode;
        config.width = cli.width;

        // 排序选项
        if cli.sort_by_mem {
            config.sort_key = SortKey::Mem;
        }
        if let Some(ref field) = cli.sort_field {
            config.sort_key = SortKey::from_field_name(field)
                .ok_or_else(|| TopError::InvalidOption(format!("无效排序字段: {}", field)))?;
        }

        // 内存单位
        if let Some(c) = cli.scale_summary_mem {
            config.summary_mem_scale = MemoryScale::from_char(c)
                .ok_or_else(|| TopError::InvalidOption(format!("无效内存单位: {}", c)))?;
        }
        if let Some(c) = cli.scale_task_mem {
            config.task_mem_scale = MemoryScale::from_char(c)
                .ok_or_else(|| TopError::InvalidOption(format!("无效内存单位: {}", c)))?;
        }

        Ok(config)
    }
}
