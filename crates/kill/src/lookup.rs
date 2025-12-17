//! 进程名称查找模块
//!
//! 本模块提供通过进程名称查找对应 PID 的功能，使用 libproc 库
//! 访问 /proc 文件系统。
//!
//! # 功能
//!
//! - 按进程名称（comm）查找匹配的 PID
//! - 支持 `-a/--all` 选项不限制 UID 查找
//! - 返回所有匹配的进程 PID
//!
//! # 示例
//!
//! ```rust,no_run
//! use kill::lookup::ProcessLookup;
//!
//! let lookup = ProcessLookup::new();
//!
//! // 查找名为 "nginx" 的进程（限制当前用户）
//! let pids = lookup.find_by_name("nginx", false).unwrap();
//!
//! // 查找名为 "nginx" 的所有进程（不限制 UID）
//! let pids = lookup.find_by_name("nginx", true).unwrap();
//! ```

use crate::error::{KillError, Result};
use libproc::{Comm, ProcInfo, Ruid};

/// 进程名称查找器
///
/// 使用 libproc 库查找进程名称对应的 PID。
///
/// # 示例
///
/// ```rust,no_run
/// use kill::lookup::ProcessLookup;
///
/// let lookup = ProcessLookup::new();
/// let pids = lookup.find_by_name("bash", false).unwrap();
/// println!("Found {} processes", pids.len());
/// ```
pub struct ProcessLookup {
    /// libproc 进程信息源
    proc_info: ProcInfo,
}

impl ProcessLookup {
    /// 创建新的进程查找器
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use kill::lookup::ProcessLookup;
    ///
    /// let lookup = ProcessLookup::new();
    /// ```
    pub fn new() -> Self {
        Self {
            proc_info: ProcInfo::new(),
        }
    }

    /// 按进程名称查找 PID
    ///
    /// 遍历系统中的所有进程，查找名称（comm）匹配的进程。
    ///
    /// # 参数
    ///
    /// * `name` - 要查找的进程名称
    /// * `all` - 是否不限制 UID（true 表示查找所有用户的进程）
    ///
    /// # 返回值
    ///
    /// * `Ok(Vec<i32>)` - 匹配的 PID 列表
    /// * `Err(KillError)` - 查找失败或找不到进程
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use kill::lookup::ProcessLookup;
    ///
    /// let lookup = ProcessLookup::new();
    ///
    /// // 查找当前用户的 bash 进程
    /// let pids = lookup.find_by_name("bash", false).unwrap();
    ///
    /// // 查找所有用户的 bash 进程
    /// let pids = lookup.find_by_name("bash", true).unwrap();
    /// ```
    pub fn find_by_name(&self, name: &str, all: bool) -> Result<Vec<i32>> {
        let current_uid = if all {
            None
        } else {
            Some(unsafe { libc::getuid() })
        };

        let mut pids = Vec::new();

        // 遍历所有进程
        let processes = self
            .proc_info
            .processes()
            .map_err(|e| KillError::Io(std::io::Error::other(e.to_string())))?;

        for process in processes {
            // 获取进程名称
            let comm = match process.get::<Comm>() {
                Ok(c) => c,
                Err(_) => continue, // 无法读取进程名称，跳过
            };

            // 检查名称是否匹配
            if comm != name {
                continue;
            }

            // 如果需要限制 UID，检查进程的 UID
            if let Some(uid) = current_uid {
                let process_uid = match process.get::<Ruid>() {
                    Ok(u) => u,
                    Err(_) => continue, // 无法读取 UID，跳过
                };

                if process_uid != uid {
                    continue;
                }
            }

            pids.push(process.pid());
        }

        if pids.is_empty() {
            return Err(KillError::invalid_pid(name));
        }

        // 按 PID 排序，保证输出顺序一致
        pids.sort_unstable();

        Ok(pids)
    }

    /// 检查字符串是否可能是进程名称（而非 PID）
    ///
    /// 如果字符串不能解析为整数，则认为是进程名称。
    ///
    /// # 参数
    ///
    /// * `s` - 要检查的字符串
    ///
    /// # 返回值
    ///
    /// * `true` - 是进程名称
    /// * `false` - 是 PID（可以解析为整数）
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::lookup::ProcessLookup;
    ///
    /// assert!(ProcessLookup::is_process_name("nginx"));
    /// assert!(ProcessLookup::is_process_name("bash"));
    /// assert!(!ProcessLookup::is_process_name("1234"));
    /// assert!(!ProcessLookup::is_process_name("-5678"));
    /// ```
    #[inline]
    pub fn is_process_name(s: &str) -> bool {
        s.parse::<i32>().is_err()
    }
}

impl Default for ProcessLookup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_lookup_new() {
        let lookup = ProcessLookup::new();
        // 确保创建成功
        assert!(lookup.proc_info.cached_count() == 0);
    }

    #[test]
    fn test_process_lookup_default() {
        let lookup = ProcessLookup::default();
        assert!(lookup.proc_info.cached_count() == 0);
    }

    #[test]
    fn test_is_process_name() {
        // 进程名称
        assert!(ProcessLookup::is_process_name("nginx"));
        assert!(ProcessLookup::is_process_name("bash"));
        assert!(ProcessLookup::is_process_name("systemd"));
        assert!(ProcessLookup::is_process_name("init"));
        assert!(ProcessLookup::is_process_name("my-process"));
        assert!(ProcessLookup::is_process_name("process_name"));

        // PID（数字）
        assert!(!ProcessLookup::is_process_name("1234"));
        assert!(!ProcessLookup::is_process_name("1"));
        assert!(!ProcessLookup::is_process_name("-5678"));
        assert!(!ProcessLookup::is_process_name("-1"));
        assert!(!ProcessLookup::is_process_name("0"));
    }

    #[test]
    fn test_find_nonexistent_process() {
        let lookup = ProcessLookup::new();

        // 查找一个不太可能存在的进程名称
        let result = lookup.find_by_name("nonexistent_process_name_12345", false);
        assert!(result.is_err());

        if let Err(KillError::InvalidPid { name }) = result {
            assert_eq!(name, "nonexistent_process_name_12345");
        } else {
            panic!("Expected InvalidPid error");
        }
    }

    #[test]
    fn test_find_init_process() {
        let lookup = ProcessLookup::new();

        // 尝试查找 init 或 systemd（PID 1 的进程名称）
        // 注意：这个测试可能因系统不同而有不同的进程名称
        let init_result = lookup.find_by_name("init", true);
        let systemd_result = lookup.find_by_name("systemd", true);

        // 至少有一个应该存在
        let found = init_result.is_ok() || systemd_result.is_ok();

        // 如果都找不到，可能是其他 init 系统，跳过测试
        if !found {
            // 尝试获取 PID 1 的进程名称
            let proc_info = ProcInfo::new();
            if let Ok(process) = proc_info.process(1) {
                if let Ok(comm) = process.get::<Comm>() {
                    let result = lookup.find_by_name(&comm, true);
                    assert!(result.is_ok());
                    assert!(result.unwrap().contains(&1));
                }
            }
        }
    }

    #[test]
    fn test_find_with_uid_restriction() {
        let lookup = ProcessLookup::new();

        // 获取当前进程的名称
        let current_pid = std::process::id() as i32;
        let proc_info = ProcInfo::new();

        if let Ok(process) = proc_info.process(current_pid) {
            if let Ok(comm) = process.get::<Comm>() {
                // 使用 UID 限制查找当前进程
                let result = lookup.find_by_name(&comm, false);

                // 应该能找到当前进程
                if result.is_ok() {
                    let pids = result.unwrap();
                    assert!(pids.contains(&current_pid));
                }
            }
        }
    }

    #[test]
    fn test_find_without_uid_restriction() {
        let lookup = ProcessLookup::new();

        // 获取当前进程的名称
        let current_pid = std::process::id() as i32;
        let proc_info = ProcInfo::new();

        if let Ok(process) = proc_info.process(current_pid) {
            if let Ok(comm) = process.get::<Comm>() {
                // 不使用 UID 限制查找
                let result = lookup.find_by_name(&comm, true);

                // 应该能找到当前进程
                if result.is_ok() {
                    let pids = result.unwrap();
                    assert!(pids.contains(&current_pid));
                }
            }
        }
    }

    #[test]
    fn test_find_returns_sorted_pids() {
        let lookup = ProcessLookup::new();

        // 获取当前进程的名称
        let current_pid = std::process::id() as i32;
        let proc_info = ProcInfo::new();

        if let Ok(process) = proc_info.process(current_pid) {
            if let Ok(comm) = process.get::<Comm>() {
                let result = lookup.find_by_name(&comm, true);

                if let Ok(pids) = result {
                    // 检查 PID 列表是否已排序
                    let mut sorted_pids = pids.clone();
                    sorted_pids.sort_unstable();
                    assert_eq!(pids, sorted_pids);
                }
            }
        }
    }
}
