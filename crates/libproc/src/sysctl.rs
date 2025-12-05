//! 系统内核参数访问
//!
//! 提供对 `/proc/sys/` 目录下内核参数的读写访问接口。
//!
//! # 示例
//!
//! ```rust
//! use libproc::sysctl::{read_sysctl, write_sysctl, list_all_sysctls};
//!
//! // 读取单个参数
//! let entry = read_sysctl("kernel.hostname")?;
//! println!("{} = {}", entry.name, entry.value);
//!
//! // 写入参数（需要 root 权限）
//! write_sysctl("kernel.hostname", "myhost")?;
//!
//! // 列出所有参数
//! let all_entries = list_all_sysctls()?;
//! for entry in all_entries {
//!     println!("{} = {}", entry.name, entry.value);
//! }
//! # Ok::<(), libproc::Error>(())
//! ```

use crate::{Error, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// 内核参数条目
///
/// 表示一个内核参数及其相关信息。
#[derive(Debug, Clone)]
pub struct SysctlEntry {
    /// 参数名（点分格式，如 `kernel.hostname`）
    pub name: String,
    
    /// 参数值
    pub value: String,
    
    /// 是否已弃用
    pub deprecated: bool,
    
    /// 是否可写
    pub writable: bool,
    
    /// 文件路径（如 `/proc/sys/kernel/hostname`）
    pub path: String,
}

impl SysctlEntry {
    /// 创建新的内核参数条目
    pub fn new(name: String, value: String, writable: bool, path: String) -> Self {
        Self {
            name,
            value,
            deprecated: false,
            writable,
            path,
        }
    }
}

/// 读取单个内核参数
///
/// # 参数
///
/// * `name` - 参数名（点分格式，如 `kernel.hostname`）
///
/// # 返回
///
/// 返回包含参数信息的 `SysctlEntry`。
///
/// # 错误
///
/// 如果参数不存在或无法读取，返回错误。
///
/// # 示例
///
/// ```rust
/// use libproc::sysctl::read_sysctl;
///
/// let entry = read_sysctl("kernel.hostname")?;
/// println!("Hostname: {}", entry.value);
/// # Ok::<(), libproc::Error>(())
/// ```
pub fn read_sysctl(name: &str) -> Result<SysctlEntry> {
    // 转换参数名为文件路径
    let path = name_to_path(name);
    
    // 读取文件内容
    let value = fs::read_to_string(&path)
        .map_err(|e| Error::Io(e))?
        .trim()
        .to_string();
    
    // 检查文件是否可写
    let writable = is_writable(&path);
    
    // 检查是否已弃用
    let deprecated = is_deprecated(name);
    
    // 构建 SysctlEntry 对象
    Ok(SysctlEntry {
        name: name.to_string(),
        value,
        deprecated,
        writable,
        path: path.to_string_lossy().to_string(),
    })
}

/// 写入内核参数
///
/// # 参数
///
/// * `name` - 参数名（点分格式，如 `kernel.hostname`）
/// * `value` - 要写入的值
///
/// # 返回
///
/// 成功返回 `Ok(())`。
///
/// # 错误
///
/// 如果参数不存在、只读或权限不足，返回错误。
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::sysctl::write_sysctl;
///
/// // 需要 root 权限
/// write_sysctl("kernel.hostname", "myhost")?;
/// # Ok::<(), libproc::Error>(())
/// ```
pub fn write_sysctl(name: &str, value: &str) -> Result<()> {
    // 转换参数名为文件路径
    let path = name_to_path(name);
    
    // 检查文件是否可写
    if !is_writable(&path) {
        return Err(Error::Other(format!(
            "Parameter '{}' is read-only",
            name
        )));
    }
    
    // 写入值到文件
    fs::write(&path, value)
        .map_err(|e| Error::Io(e))?;
    
    Ok(())
}

/// 列出所有内核参数
///
/// 递归遍历 `/proc/sys/` 目录，返回所有可读的内核参数。
///
/// # 返回
///
/// 返回包含所有参数的向量。
///
/// # 错误
///
/// 如果无法访问 `/proc/sys/` 目录，返回错误。
///
/// # 示例
///
/// ```rust
/// use libproc::sysctl::list_all_sysctls;
///
/// let entries = list_all_sysctls()?;
/// println!("Found {} kernel parameters", entries.len());
/// # Ok::<(), libproc::Error>(())
/// ```
pub fn list_all_sysctls() -> Result<Vec<SysctlEntry>> {
    let mut entries = Vec::new();
    let proc_sys_path = Path::new("/proc/sys");
    
    // 递归遍历 /proc/sys 目录
    walk_sysctl_dir(proc_sys_path, &mut entries)?;
    
    Ok(entries)
}

/// 递归遍历 sysctl 目录
///
/// # 参数
///
/// * `dir` - 要遍历的目录
/// * `entries` - 用于存储找到的参数条目的向量
///
/// # 返回
///
/// 成功返回 `Ok(())`，失败返回错误。
fn walk_sysctl_dir(dir: &Path, entries: &mut Vec<SysctlEntry>) -> Result<()> {
    // 检查目录是否存在且可读
    if !dir.is_dir() {
        return Ok(());
    }
    
    // 读取目录内容
    let read_dir = fs::read_dir(dir).map_err(|e| Error::Io(e))?;
    
    for entry in read_dir {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue, // 跳过无法读取的条目
        };
        
        let path = entry.path();
        
        // 递归处理子目录
        if path.is_dir() {
            // 忽略递归遍历中的错误，继续处理其他目录
            let _ = walk_sysctl_dir(&path, entries);
        } else if path.is_file() {
            // 尝试读取文件作为 sysctl 参数
            let name = path_to_name(&path);
            
            // 尝试读取参数，忽略无法读取的参数
            if let Ok(entry) = read_sysctl(&name) {
                entries.push(entry);
            }
        }
        // 跳过符号链接和其他特殊文件
    }
    
    Ok(())
}

/// 将参数名转换为文件路径
///
/// 将点分格式的参数名（如 `kernel.hostname`）转换为文件系统路径
/// （如 `/proc/sys/kernel/hostname`）。
///
/// # 参数
///
/// * `name` - 参数名（点分格式）
///
/// # 返回
///
/// 返回对应的文件系统路径。
///
/// # 示例
///
/// ```rust
/// use libproc::sysctl::name_to_path;
///
/// let path = name_to_path("kernel.hostname");
/// assert_eq!(path.to_str().unwrap(), "/proc/sys/kernel/hostname");
/// ```
pub fn name_to_path(name: &str) -> PathBuf {
    // 将点分格式的参数名转换为文件路径
    // 例如: kernel.hostname -> /proc/sys/kernel/hostname
    let path_str = name.replace('.', "/");
    PathBuf::from(format!("/proc/sys/{}", path_str))
}

/// 将文件路径转换为参数名
///
/// 将文件系统路径（如 `/proc/sys/kernel/hostname`）转换为点分格式的
/// 参数名（如 `kernel.hostname`）。
///
/// # 参数
///
/// * `path` - 文件系统路径
///
/// # 返回
///
/// 返回对应的参数名。
///
/// # 示例
///
/// ```rust
/// use std::path::Path;
/// use libproc::sysctl::path_to_name;
///
/// let path = Path::new("/proc/sys/kernel/hostname");
/// let name = path_to_name(path);
/// assert_eq!(name, "kernel.hostname");
/// ```
pub fn path_to_name(path: &Path) -> String {
    // 将文件路径转换为点分格式的参数名
    // 例如: /proc/sys/kernel/hostname -> kernel.hostname
    path.strip_prefix("/proc/sys")
        .unwrap_or(path)
        .to_string_lossy()
        .replace('/', ".")
}

/// 检查文件是否可写
///
/// 使用 Unix 权限检查来判断文件是否可写。检查逻辑：
/// 1. 如果当前用户是 root (uid=0)，检查文件是否有任何写权限
/// 2. 如果当前用户是文件所有者，检查所有者写权限
/// 3. 如果当前用户属于文件所属组，检查组写权限
/// 4. 否则检查其他用户写权限
///
/// # 参数
///
/// * `path` - 文件路径
///
/// # 返回
///
/// 如果文件可写返回 `true`，否则返回 `false`。
///
/// # 示例
///
/// ```rust,no_run
/// use std::path::Path;
/// use libproc::sysctl::is_writable;
///
/// let path = Path::new("/proc/sys/kernel/hostname");
/// if is_writable(path) {
///     println!("File is writable");
/// }
/// ```
pub fn is_writable(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    use std::os::unix::fs::PermissionsExt;
    
    let metadata = match fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return false,
    };
    
    let mode = metadata.permissions().mode();
    let file_uid = metadata.uid();
    let file_gid = metadata.gid();
    
    // 获取当前用户的 uid 和 gid
    let current_uid = unsafe { libc::getuid() };
    let current_gid = unsafe { libc::getgid() };
    
    // root 用户可以写入任何有写权限的文件
    if current_uid == 0 {
        // 检查是否有任何写权限（所有者、组或其他）
        return mode & 0o222 != 0;
    }
    
    // 检查所有者写权限
    if current_uid == file_uid {
        return mode & 0o200 != 0;
    }
    
    // 检查组写权限
    if current_gid == file_gid || is_user_in_group(current_uid, file_gid) {
        return mode & 0o020 != 0;
    }
    
    // 检查其他用户写权限
    mode & 0o002 != 0
}

/// 检查用户是否属于指定组
///
/// # 参数
///
/// * `uid` - 用户 ID
/// * `gid` - 组 ID
///
/// # 返回
///
/// 如果用户属于该组返回 `true`，否则返回 `false`。
fn is_user_in_group(_uid: u32, target_gid: u32) -> bool {
    // 获取当前进程的所有附加组
    let mut groups: Vec<libc::gid_t> = vec![0; 64];
    let ngroups = unsafe {
        libc::getgroups(groups.len() as i32, groups.as_mut_ptr())
    };
    
    if ngroups < 0 {
        return false;
    }
    
    groups.truncate(ngroups as usize);
    groups.contains(&target_gid)
}

/// 已弃用的内核参数列表
///
/// 这些参数在较新的内核版本中已被弃用或移除。
const DEPRECATED_PARAMS: &[&str] = &[
    // 网络相关已弃用参数
    "net.ipv4.tcp_tw_recycle",
    "net.ipv4.ip_conntrack_max",
    "net.ipv4.netfilter.ip_conntrack_max",
    "net.ipv4.netfilter.ip_conntrack_tcp_timeout_established",
    "net.ipv4.netfilter.ip_conntrack_tcp_timeout_time_wait",
    
    // 内核相关已弃用参数
    "kernel.sched_compat_yield",
    "kernel.sched_child_runs_first",
    
    // 虚拟内存相关已弃用参数
    "vm.nr_pdflush_threads",
    "vm.legacy_va_layout",
    
    // 文件系统相关已弃用参数
    "fs.dir-notify-enable",
    
    // 安全相关已弃用参数
    "kernel.exec-shield",
    "kernel.exec-shield-randomize",
];

/// 检查参数是否已弃用
///
/// 检查给定的内核参数名是否在已弃用参数列表中。
///
/// # 参数
///
/// * `name` - 参数名（点分格式，如 `kernel.hostname`）
///
/// # 返回
///
/// 如果参数已弃用返回 `true`，否则返回 `false`。
///
/// # 示例
///
/// ```rust
/// use libproc::sysctl::is_deprecated;
///
/// assert!(is_deprecated("net.ipv4.tcp_tw_recycle"));
/// assert!(!is_deprecated("kernel.hostname"));
/// ```
pub fn is_deprecated(name: &str) -> bool {
    DEPRECATED_PARAMS.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 测试将在 Task 0.7 中添加
}