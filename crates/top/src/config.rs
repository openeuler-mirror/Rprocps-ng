//! # 运行时配置管理
//!
//! 本模块负责管理 top 命令的运行时配置，包括：
//! - 运行模式（交互/批处理）
//! - 刷新间隔
//! - 进程过滤条件
//! - 显示选项
//! - 排序选项
//! - 内存单位设置
//!
//! ## 示例
//!
//! ```rust
//! use top::config::Config;
//! use top::types::{RunMode, SortKey, MemoryScale};
//!
//! // 使用默认配置
//! let config = Config::default();
//! assert_eq!(config.mode, RunMode::Interactive);
//! assert_eq!(config.delay, 3.0);
//! assert_eq!(config.sort_key, SortKey::Cpu);
//! ```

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
    pub show_container_id: bool,
    pub show_pod_name: bool,
    pub show_namespace: bool,
    pub container_aware_enabled: bool,
    pub container_aware_disabled: bool,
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
            summary_mem_scale: MemoryScale::Mebibytes,
            task_mem_scale: MemoryScale::Kibibytes,
            width: None,
            secure_mode: false,
            show_container_id: false,
            show_pod_name: false,
            show_namespace: false,
            container_aware_enabled: false,
            container_aware_disabled: false,
        }
    }
}

impl Config {
    /// 从 CLI 参数构建配置
    pub fn from_cli(cli: &Cli) -> Result<Self, TopError> {
        let mut config = Self::default();

        // 如果输出不是终端，自动切换到批处理模式
        use std::io::IsTerminal;
        if !std::io::stdout().is_terminal() {
            config.mode = RunMode::Batch;
        }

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

        // 用户过滤 - 验证用户是否存在
        if let Some(ref user) = cli.filter_euser {
            if !user_exists(user) {
                return Err(TopError::InvalidUser(user.clone()));
            }
            config.user_filter = Some(user.clone());
        }
        if let Some(ref user) = cli.filter_any_user {
            if !user_exists(user) {
                return Err(TopError::InvalidUser(user.clone()));
            }
            config.any_user_filter = Some(user.clone());
        }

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
                .ok_or_else(|| TopError::InvalidOption(format!("unrecognized field name '{}'", field)))?;
        }

        // 内存单位
        if let Some(c) = cli.scale_summary_mem {
            config.summary_mem_scale = MemoryScale::from_char(c)
                .ok_or_else(|| TopError::InvalidOption(format!("bad memory scaling arg '{}'", c)))?;
        }
        if let Some(c) = cli.scale_task_mem {
            config.task_mem_scale = MemoryScale::from_char(c)
                .ok_or_else(|| TopError::InvalidOption(format!("bad memory scaling arg '{}'", c)))?;
        }

        // 容器感知选项
        config.show_container_id = cli.show_container_id;
        config.show_pod_name = cli.show_pod_name;
        config.show_namespace = cli.show_namespace;
        config.container_aware_enabled = libproc::is_container_aware_enabled();
        config.container_aware_disabled = cli.no_container;

        Ok(config)
    }
}

/// 验证用户是否存在
///
/// 使用 libc::getpwnam 检查用户名是否存在于系统中
fn user_exists(username: &str) -> bool {
    use std::ffi::CString;

    let c_username = match CString::new(username) {
        Ok(s) => s,
        Err(_) => return false,
    };

    unsafe {
        let pwd = libc::getpwnam(c_username.as_ptr());
        !pwd.is_null()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 辅助函数：从参数列表创建 Cli
    fn cli_from_args(args: &[&str]) -> Cli {
        let mut full_args = vec!["top"];
        full_args.extend(args);
        Cli::try_parse_from(full_args).unwrap()
    }

    // ==================== Default trait 测试 ====================

    #[test]
    fn test_config_default_mode() {
        let config = Config::default();
        assert_eq!(config.mode, RunMode::Interactive);
    }

    #[test]
    fn test_config_default_delay() {
        let config = Config::default();
        assert_eq!(config.delay, 3.0);
    }

    #[test]
    fn test_config_default_iterations() {
        let config = Config::default();
        assert!(config.iterations.is_none());
    }

    #[test]
    fn test_config_default_pids() {
        let config = Config::default();
        assert!(config.pids.is_empty());
    }

    #[test]
    fn test_config_default_user_filter() {
        let config = Config::default();
        assert!(config.user_filter.is_none());
    }

    #[test]
    fn test_config_default_any_user_filter() {
        let config = Config::default();
        assert!(config.any_user_filter.is_none());
    }

    #[test]
    fn test_config_default_show_threads() {
        let config = Config::default();
        assert!(!config.show_threads);
    }

    #[test]
    fn test_config_default_sort_key() {
        let config = Config::default();
        assert_eq!(config.sort_key, SortKey::Cpu);
    }

    #[test]
    fn test_config_default_sort_descending() {
        let config = Config::default();
        assert!(config.sort_descending);
    }

    #[test]
    fn test_config_default_show_idle() {
        let config = Config::default();
        assert!(config.show_idle);
    }

    #[test]
    fn test_config_default_show_cmdline() {
        let config = Config::default();
        assert!(!config.show_cmdline);
    }

    #[test]
    fn test_config_default_cumulative_time() {
        let config = Config::default();
        assert!(!config.cumulative_time);
    }

    #[test]
    fn test_config_default_single_cpu() {
        let config = Config::default();
        assert!(!config.single_cpu);
    }

    #[test]
    fn test_config_default_summary_mem_scale() {
        let config = Config::default();
        assert_eq!(config.summary_mem_scale, MemoryScale::Mebibytes);
    }

    #[test]
    fn test_config_default_task_mem_scale() {
        let config = Config::default();
        assert_eq!(config.task_mem_scale, MemoryScale::Kibibytes);
    }

    #[test]
    fn test_config_default_width() {
        let config = Config::default();
        assert!(config.width.is_none());
    }

    #[test]
    fn test_config_default_secure_mode() {
        let config = Config::default();
        assert!(!config.secure_mode);
    }

    // ==================== from_cli() 基本测试 ====================

    #[test]
    fn test_from_cli_default() {
        let cli = cli_from_args(&[]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Interactive);
        assert_eq!(config.delay, 3.0);
    }

    #[test]
    fn test_from_cli_batch_mode() {
        let cli = cli_from_args(&["-b"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Batch);
    }

    #[test]
    fn test_from_cli_delay() {
        let cli = cli_from_args(&["-d", "1.5"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.delay, 1.5);
    }

    #[test]
    fn test_from_cli_delay_integer() {
        let cli = cli_from_args(&["-d", "5"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.delay, 5.0);
    }

    #[test]
    fn test_from_cli_iterations() {
        let cli = cli_from_args(&["-n", "10"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.iterations, Some(10));
    }

    // ==================== PID 过滤测试 ====================

    #[test]
    fn test_from_cli_single_pid() {
        let cli = cli_from_args(&["-p", "1234"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pids, vec![1234]);
    }

    #[test]
    fn test_from_cli_multiple_pids() {
        let cli = cli_from_args(&["-p", "1,2,3"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pids, vec![1, 2, 3]);
    }

    #[test]
    fn test_from_cli_pids_with_spaces() {
        let cli = cli_from_args(&["-p", "1, 2, 3"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pids, vec![1, 2, 3]);
    }

    #[test]
    fn test_from_cli_invalid_pid() {
        let cli = cli_from_args(&["-p", "abc"]);
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_pid());
    }

    #[test]
    fn test_from_cli_invalid_pid_in_list() {
        let cli = cli_from_args(&["-p", "1,abc,3"]);
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_pid());
    }

    // ==================== 用户过滤测试 ====================

    #[test]
    fn test_from_cli_user_filter() {
        let cli = cli_from_args(&["-u", "root"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.user_filter, Some("root".to_string()));
    }

    #[test]
    fn test_from_cli_any_user_filter() {
        let cli = cli_from_args(&["-U", "nobody"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.any_user_filter, Some("nobody".to_string()));
    }

    // ==================== 显示选项测试 ====================

    #[test]
    fn test_from_cli_show_threads() {
        let cli = cli_from_args(&["-H"]);
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.show_threads);
    }

    #[test]
    fn test_from_cli_idle_toggle() {
        let cli = cli_from_args(&["-i"]);
        let config = Config::from_cli(&cli).unwrap();
        assert!(!config.show_idle);
    }

    #[test]
    fn test_from_cli_cmdline_toggle() {
        let cli = cli_from_args(&["-c"]);
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.show_cmdline);
    }

    #[test]
    fn test_from_cli_accum_time_toggle() {
        let cli = cli_from_args(&["-S"]);
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.cumulative_time);
    }

    #[test]
    fn test_from_cli_single_cpu_toggle() {
        let cli = cli_from_args(&["-1"]);
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.single_cpu);
    }

    #[test]
    fn test_from_cli_secure_mode() {
        let cli = cli_from_args(&["-s"]);
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.secure_mode);
    }

    #[test]
    fn test_from_cli_width() {
        let cli = cli_from_args(&["-w", "120"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.width, Some(120));
    }

    // ==================== 排序选项测试 ====================

    #[test]
    fn test_from_cli_sort_by_mem() {
        let cli = cli_from_args(&["-M"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Mem);
    }

    #[test]
    fn test_from_cli_sort_field_pid() {
        let cli = cli_from_args(&["-o", "PID"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Pid);
    }

    #[test]
    fn test_from_cli_sort_field_cpu() {
        let cli = cli_from_args(&["-o", "%CPU"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Cpu);
    }

    #[test]
    fn test_from_cli_sort_field_mem() {
        let cli = cli_from_args(&["-o", "%MEM"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Mem);
    }

    #[test]
    fn test_from_cli_sort_field_time() {
        let cli = cli_from_args(&["-o", "TIME+"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Time);
    }

    #[test]
    fn test_from_cli_sort_field_case_insensitive() {
        let cli = cli_from_args(&["-o", "pid"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Pid);
    }

    #[test]
    fn test_from_cli_invalid_sort_field() {
        let cli = cli_from_args(&["-o", "INVALID"]);
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_option());
    }

    #[test]
    fn test_from_cli_sort_field_overrides_sort_by_mem() {
        // -o 应该覆盖 -M
        let cli = cli_from_args(&["-M", "-o", "PID"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.sort_key, SortKey::Pid);
    }

    // ==================== 内存单位测试 ====================

    #[test]
    fn test_from_cli_summary_mem_scale_k() {
        let cli = cli_from_args(&["-E", "k"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.summary_mem_scale, MemoryScale::Kibibytes);
    }

    #[test]
    fn test_from_cli_summary_mem_scale_m() {
        let cli = cli_from_args(&["-E", "m"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.summary_mem_scale, MemoryScale::Mebibytes);
    }

    #[test]
    fn test_from_cli_summary_mem_scale_g() {
        let cli = cli_from_args(&["-E", "g"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.summary_mem_scale, MemoryScale::Gibibytes);
    }

    #[test]
    fn test_from_cli_summary_mem_scale_t() {
        let cli = cli_from_args(&["-E", "t"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.summary_mem_scale, MemoryScale::Tebibytes);
    }

    #[test]
    fn test_from_cli_summary_mem_scale_p() {
        let cli = cli_from_args(&["-E", "p"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.summary_mem_scale, MemoryScale::Pebibytes);
    }

    #[test]
    fn test_from_cli_summary_mem_scale_e() {
        let cli = cli_from_args(&["-E", "e"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.summary_mem_scale, MemoryScale::Exbibytes);
    }

    #[test]
    fn test_from_cli_task_mem_scale_k() {
        let cli = cli_from_args(&["-e", "k"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.task_mem_scale, MemoryScale::Kibibytes);
    }

    #[test]
    fn test_from_cli_task_mem_scale_m() {
        let cli = cli_from_args(&["-e", "m"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.task_mem_scale, MemoryScale::Mebibytes);
    }

    #[test]
    fn test_from_cli_task_mem_scale_g() {
        let cli = cli_from_args(&["-e", "g"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.task_mem_scale, MemoryScale::Gibibytes);
    }

    #[test]
    fn test_from_cli_invalid_summary_mem_scale() {
        let cli = cli_from_args(&["-E", "x"]);
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_option());
    }

    #[test]
    fn test_from_cli_invalid_task_mem_scale() {
        let cli = cli_from_args(&["-e", "x"]);
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.is_invalid_option());
    }

    // ==================== 组合选项测试 ====================

    #[test]
    fn test_from_cli_batch_with_iterations() {
        let cli = cli_from_args(&["-b", "-n", "5"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Batch);
        assert_eq!(config.iterations, Some(5));
    }

    #[test]
    fn test_from_cli_batch_with_delay_and_iterations() {
        let cli = cli_from_args(&["-b", "-d", "1.0", "-n", "3"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Batch);
        assert_eq!(config.delay, 1.0);
        assert_eq!(config.iterations, Some(3));
    }

    #[test]
    fn test_from_cli_multiple_toggles() {
        let cli = cli_from_args(&["-c", "-i", "-S", "-1"]);
        let config = Config::from_cli(&cli).unwrap();
        assert!(config.show_cmdline);
        assert!(!config.show_idle);
        assert!(config.cumulative_time);
        assert!(config.single_cpu);
    }

    #[test]
    fn test_from_cli_user_filter_with_batch() {
        let cli = cli_from_args(&["-b", "-u", "root", "-n", "1"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Batch);
        assert_eq!(config.user_filter, Some("root".to_string()));
        assert_eq!(config.iterations, Some(1));
    }

    #[test]
    fn test_from_cli_pid_filter_with_batch() {
        let cli = cli_from_args(&["-b", "-p", "1,2,3", "-n", "1"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Batch);
        assert_eq!(config.pids, vec![1, 2, 3]);
        assert_eq!(config.iterations, Some(1));
    }

    #[test]
    fn test_from_cli_memory_scales() {
        let cli = cli_from_args(&["-E", "g", "-e", "m"]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.summary_mem_scale, MemoryScale::Gibibytes);
        assert_eq!(config.task_mem_scale, MemoryScale::Mebibytes);
    }

    #[test]
    fn test_from_cli_full_options() {
        let cli = cli_from_args(&[
            "-b", "-d", "2.0", "-n", "5", "-p", "1,2", "-u", "root", "-H", "-c", "-S", "-1", "-s",
            "-E", "g", "-e", "m", "-o", "PID", "-w", "100",
        ]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.mode, RunMode::Batch);
        assert_eq!(config.delay, 2.0);
        assert_eq!(config.iterations, Some(5));
        assert_eq!(config.pids, vec![1, 2]);
        assert_eq!(config.user_filter, Some("root".to_string()));
        assert!(config.show_threads);
        assert!(config.show_cmdline);
        assert!(config.cumulative_time);
        assert!(config.single_cpu);
        assert!(config.secure_mode);
        assert_eq!(config.summary_mem_scale, MemoryScale::Gibibytes);
        assert_eq!(config.task_mem_scale, MemoryScale::Mebibytes);
        assert_eq!(config.sort_key, SortKey::Pid);
        assert_eq!(config.width, Some(100));
    }

    // ==================== Clone trait 测试 ====================

    #[test]
    fn test_config_clone() {
        let config = Config::default();
        let cloned = config.clone();
        assert_eq!(config.mode, cloned.mode);
        assert_eq!(config.delay, cloned.delay);
        assert_eq!(config.sort_key, cloned.sort_key);
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_config_debug() {
        let config = Config::default();
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("Config"));
        assert!(debug_str.contains("mode"));
        assert!(debug_str.contains("delay"));
    }
}
