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
    // 将在 Task 0.5 中实现
    unimplemented!("list_all_sysctls will be implemented in Task 0.5")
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
/// # 参数
///
/// * `path` - 文件路径
///
/// # 返回
///
/// 如果文件可写返回 `true`，否则返回 `false`。
fn is_writable(path: &Path) -> bool {
    // 临时实现：检查文件是否可写
    // 完整实现将在 Task 0.6 中完成
    use std::os::unix::fs::PermissionsExt;
    
    if let Ok(metadata) = fs::metadata(path) {
        let mode = metadata.permissions().mode();
        // 检查所有者写权限（bit 7）
        mode & 0o200 != 0
    } else {
        false
    }
}

/// 检查参数是否已弃用
///
/// # 参数
///
/// * `name` - 参数名
///
/// # 返回
///
/// 如果参数已弃用返回 `true`，否则返回 `false`。
fn is_deprecated(name: &str) -> bool {
    // 将在 Task 0.6 中实现
    // 目前返回 false，后续可以添加已弃用参数列表
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    // 测试将在 Task 0.7 中添加
}