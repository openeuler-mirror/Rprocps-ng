//! 执行控制模块
//!
//! 控制命令执行流程，包括单次模式和监控模式

use crate::formatter::Formatter;
use crate::query::CwdQuery;
use crate::types::{Config, CwdResult};
use libproc::ProcInfo;

/// 执行 pwdx 命令
///
/// # 参数
///
/// * `info` - ProcInfo 实例
/// * `config` - 配置对象
///
/// # 返回
///
/// 返回退出码：0 表示成功，1 表示失败
pub fn run(info: &ProcInfo, config: &Config) -> i32 {
    // 根据配置选择执行模式
    if let Some(watch_config) = &config.watch_mode {
        run_watch(info, config, watch_config)
    } else {
        run_once(info, config)
    }
}

/// 单次执行模式
fn run_once(info: &ProcInfo, config: &Config) -> i32 {
    // 收集所有结果
    let mut results = Vec::new();
    
    for &pid in &config.pids {
        // 获取进程句柄
        match info.process(pid) {
            Ok(process) => {
                // 查询 CWD
                let result = CwdQuery::query_single(&process);
                results.push(result);
            }
            Err(_) => {
                // 进程不存在
                results.push(CwdResult::NotFound { pid });
            }
        }
    }
    
    // 应用过滤器
    let filtered = apply_filters(results, config);
    
    // 格式化输出
    let formatter = Formatter::new(config.output_format, config.quiet);
    formatter.format_and_print(&filtered);
    
    // 计算退出码
    calculate_exit_code(&filtered)
}

/// 监控模式
fn run_watch(
    info: &ProcInfo,
    config: &Config,
    watch_config: &crate::types::WatchConfig,
) -> i32 {
    let mut iteration = 0;
    
    loop {
        // 清屏（如果需要）
        if watch_config.clear_screen {
            print!("\x1B[2J\x1B[1;1H"); // ANSI 清屏序列
        }
        
        // 执行查询
        let exit_code = run_once(info, config);
        
        iteration += 1;
        
        // 检查是否达到最大次数
        if let Some(max) = watch_config.max_iterations {
            if iteration >= max {
                return exit_code;
            }
        }
        
        // 等待间隔
        std::thread::sleep(std::time::Duration::from_secs(watch_config.interval));
        
        // 清除缓存以获取最新数据
        info.clear_cache();
    }
}

/// 应用过滤器
fn apply_filters(mut results: Vec<CwdResult>, config: &Config) -> Vec<CwdResult> {
    let options = &config.filter_options;
    
    // 过滤不存在的进程
    if options.only_existing {
        results.retain(|r| !matches!(r, CwdResult::NotFound { .. }));
    }
    
    // 过滤无权限的进程
    if options.only_accessible {
        results.retain(|r| !matches!(r, CwdResult::PermissionDenied { .. }));
    }
    
    // 路径前缀过滤
    if let Some(prefix) = &options.path_prefix {
        results.retain(|r| {
            r.cwd()
                .map(|cwd| cwd.starts_with(prefix.as_str()))
                .unwrap_or(false)
        });
    }
    
    // 排序
    match options.sort_by {
        crate::types::SortBy::Pid => {
            results.sort_by_key(|r| r.pid());
        }
        crate::types::SortBy::Path => {
            results.sort_by(|a, b| match (a.cwd(), b.cwd()) {
                (Some(a_cwd), Some(b_cwd)) => a_cwd.cmp(b_cwd),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => a.pid().cmp(&b.pid()),
            });
        }
        crate::types::SortBy::None => {
            // 保持原顺序
        }
    }
    
    results
}

/// 计算退出码
fn calculate_exit_code(results: &[CwdResult]) -> i32 {
    if results.is_empty() {
        return 1;
    }
    
    let has_success = results.iter().any(|r| r.is_success());
    
    if has_success {
        0 // 至少有一个成功
    } else {
        1 // 全部失败
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CwdMetadata, FilterOptions, OutputFormat, SortBy};

    #[test]
    fn test_calculate_exit_code() {
        // 空结果
        assert_eq!(calculate_exit_code(&[]), 1);
        
        // 全部成功
        let results = vec![
            CwdResult::Success {
                pid: 1234,
                cwd: "/home/user".to_string(),
                metadata: CwdMetadata::new(),
            },
        ];
        assert_eq!(calculate_exit_code(&results), 0);
        
        // 全部失败
        let results = vec![
            CwdResult::NotFound { pid: 1234 },
        ];
        assert_eq!(calculate_exit_code(&results), 1);
        
        // 部分成功
        let results = vec![
            CwdResult::Success {
                pid: 1234,
                cwd: "/home/user".to_string(),
                metadata: CwdMetadata::new(),
            },
            CwdResult::NotFound { pid: 5678 },
        ];
        assert_eq!(calculate_exit_code(&results), 0);
    }

    #[test]
    fn test_apply_filters_only_existing() {
        let results = vec![
            CwdResult::Success {
                pid: 1234,
                cwd: "/home/user".to_string(),
                metadata: CwdMetadata::new(),
            },
            CwdResult::NotFound { pid: 5678 },
        ];
        
        let mut config = Config::default();
        config.filter_options.only_existing = true;
        
        let filtered = apply_filters(results, &config);
        assert_eq!(filtered.len(), 1);
        assert!(filtered[0].is_success());
    }

    #[test]
    fn test_apply_filters_path_prefix() {
        let results = vec![
            CwdResult::Success {
                pid: 1234,
                cwd: "/home/user".to_string(),
                metadata: CwdMetadata::new(),
            },
            CwdResult::Success {
                pid: 5678,
                cwd: "/var/log".to_string(),
                metadata: CwdMetadata::new(),
            },
        ];
        
        let mut config = Config::default();
        config.filter_options.path_prefix = Some("/home".to_string());
        
        let filtered = apply_filters(results, &config);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].pid(), 1234);
    }

    #[test]
    fn test_apply_filters_sort_by_pid() {
        let results = vec![
            CwdResult::Success {
                pid: 5678,
                cwd: "/var/log".to_string(),
                metadata: CwdMetadata::new(),
            },
            CwdResult::Success {
                pid: 1234,
                cwd: "/home/user".to_string(),
                metadata: CwdMetadata::new(),
            },
        ];
        
        let mut config = Config::default();
        config.filter_options.sort_by = SortBy::Pid;
        
        let filtered = apply_filters(results, &config);
        assert_eq!(filtered[0].pid(), 1234);
        assert_eq!(filtered[1].pid(), 5678);
    }

    #[test]
    fn test_apply_filters_sort_by_path() {
        let results = vec![
            CwdResult::Success {
                pid: 1234,
                cwd: "/var/log".to_string(),
                metadata: CwdMetadata::new(),
            },
            CwdResult::Success {
                pid: 5678,
                cwd: "/home/user".to_string(),
                metadata: CwdMetadata::new(),
            },
        ];
        
        let mut config = Config::default();
        config.filter_options.sort_by = SortBy::Path;
        
        let filtered = apply_filters(results, &config);
        assert_eq!(filtered[0].cwd(), Some("/home/user"));
        assert_eq!(filtered[1].cwd(), Some("/var/log"));
    }

    #[test]
    fn test_run_once_basic() {
        let info = ProcInfo::new();
        let mut config = Config::default();
        config.pids = vec![std::process::id() as i32];
        config.output_format = OutputFormat::Standard;
        config.quiet = true; // 避免输出干扰测试
        
        let exit_code = run_once(&info, &config);
        assert_eq!(exit_code, 0); // 应该能成功查询自己的进程
    }
}