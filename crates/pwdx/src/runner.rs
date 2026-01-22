//! 主运行逻辑模块
//!
//! 负责协调进程工作目录查询的主要逻辑，包括：
//! - 使用 libproc 查询进程工作目录
//! - 处理各种错误情况
//! - 决定程序退出码

use crate::config::Config;
use crate::types::CwdResult;
use libproc::{items::Cwd, ProcInfo};

/// 运行 pwdx
///
/// 查询配置中指定的所有进程的工作目录，格式化输出，并返回退出码。
///
/// # 参数
///
/// * `info` - libproc 的 ProcInfo 实例，用于访问进程信息
/// * `config` - 运行时配置，包含要查询的 PID 列表
///
/// # 返回值
///
/// 返回程序退出码：
/// - 0: 所有查询都成功
/// - 1: 至少有一个查询失败
///
/// # 示例
///
/// ```rust,no_run
/// use pwdx::config::Config;
/// use pwdx::runner;
/// use libproc::ProcInfo;
///
/// let info = ProcInfo::new();
/// let config = Config { pids: vec![1, 1234] };
/// let exit_code = runner::run(&info, &config);
/// std::process::exit(exit_code);
/// ```
pub fn run(info: &ProcInfo, config: &Config) -> i32 {
    let results = query_all_pids(info, &config.pids);

    // 分别输出成功和错误结果
    for result in &results {
        match result {
            CwdResult::Success { pid, cwd } => {
                println!("{}: {}", pid, cwd);
            }
            CwdResult::NotFound { pid } => {
                eprintln!("{}: No such process", pid);
            }
            CwdResult::PermissionDenied { pid } => {
                eprintln!("{}: Permission denied", pid);
            }
            CwdResult::Error { pid, message } => {
                eprintln!("{}: {}", pid, message);
            }
        }
    }

    // 决定退出码
    if results.iter().all(|r| r.is_success()) {
        0
    } else {
        1
    }
}

/// 查询所有 PID 的工作目录
///
/// 对每个 PID 调用 query_single_pid，收集所有结果。
///
/// # 参数
///
/// * `info` - libproc 的 ProcInfo 实例
/// * `pids` - 要查询的 PID 列表
///
/// # 返回值
///
/// 返回 CwdResult 列表，顺序与输入 PID 列表一致
fn query_all_pids(info: &ProcInfo, pids: &[i32]) -> Vec<CwdResult> {
    pids.iter()
        .map(|&pid| query_single_pid(info, pid))
        .collect()
}

/// 查询单个 PID 的工作目录
///
/// 使用 libproc 的 ProcInfo 和 Cwd item 查询进程的当前工作目录。
///
/// # 参数
///
/// * `info` - libproc 的 ProcInfo 实例
/// * `pid` - 要查询的进程 ID
///
/// # 返回值
///
/// 返回 CwdResult，表示查询结果：
/// - Success: 成功获取工作目录
/// - NotFound: 进程不存在
/// - PermissionDenied: 权限不足
/// - Error: 其他错误
fn query_single_pid(info: &ProcInfo, pid: i32) -> CwdResult {
    match info.process(pid) {
        Ok(process) => match process.get::<Cwd>() {
            Ok(cwd) => CwdResult::Success { pid, cwd },
            Err(e) => map_libproc_error(pid, e),
        },
        Err(e) => map_libproc_error(pid, e),
    }
}

/// 将 libproc 错误映射到 CwdResult
///
/// 根据 libproc::Error 的类型，返回相应的 CwdResult 错误变体。
///
/// # 参数
///
/// * `pid` - 进程 ID
/// * `error` - libproc 错误
///
/// # 返回值
///
/// 返回对应的 CwdResult 错误变体
fn map_libproc_error(pid: i32, error: libproc::Error) -> CwdResult {
    match error {
        libproc::Error::ProcessNotFound(_) => CwdResult::NotFound { pid },
        libproc::Error::Io(io_err) => match io_err.kind() {
            std::io::ErrorKind::NotFound => CwdResult::NotFound { pid },
            std::io::ErrorKind::PermissionDenied => CwdResult::PermissionDenied { pid },
            _ => CwdResult::Error {
                pid,
                message: io_err.to_string(),
            },
        },
        libproc::Error::PermissionDenied { .. } => CwdResult::PermissionDenied { pid },
        _ => CwdResult::Error {
            pid,
            message: error.to_string(),
        },
    }
}
