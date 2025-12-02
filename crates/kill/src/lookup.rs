//! 进程查找模块
//!
//! 本模块负责根据进程名称查找进程 PID，支持 UID 过滤。
//! 使用 libproc crate 提供的功能来访问进程信息。

use libproc::{Comm, Euid, ProcInfo};

/// 获取当前用户的 UID
pub fn get_current_uid() -> u32 {
    unsafe { libc::getuid() }
}

/// 根据进程名称查找进程
///
/// # 参数
///
/// - `name`: 进程名称（支持精确匹配）
/// - `all_users`: 是否查找所有用户的进程（true）还是只查找当前用户的进程（false）
///
/// # 返回值
///
/// 返回匹配的进程 PID 列表
pub fn find_processes_by_name(name: &str, all_users: bool) -> std::io::Result<Vec<i32>> {
    let proc_info = ProcInfo::new();
    let current_uid = get_current_uid();
    let mut matching_pids = Vec::new();

    // 获取所有进程
    let processes = proc_info.processes().map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to get processes: {}", e),
        )
    })?;

    // 遍历所有进程
    for process in processes {
        // 获取进程名称
        if let Ok(comm) = process.get::<Comm>() {
            // 检查名称是否匹配（精确匹配或包含）
            if comm == name || comm.contains(name) {
                // 如果不是查找所有用户，检查 UID
                if !all_users {
                    if let Ok(euid) = process.get::<Euid>() {
                        if euid != current_uid {
                            continue; // 跳过其他用户的进程
                        }
                    } else {
                        continue; // 无法获取 UID，跳过
                    }
                }

                matching_pids.push(process.pid());
            }
        }
    }

    Ok(matching_pids)
}

/// 检查字符串是否可能是进程名称（而不是 PID）
pub fn is_process_name(s: &str) -> bool {
    // 如果字符串为空，不是进程名称
    if s.is_empty() {
        return false;
    }

    // 如果字符串以 '-' 开头，可能是负数 PID，不是进程名称
    if s.starts_with('-') {
        return false;
    }

    // 如果字符串包含任何非数字字符，认为是进程名称
    !s.chars().all(|c| c.is_ascii_digit())
}
