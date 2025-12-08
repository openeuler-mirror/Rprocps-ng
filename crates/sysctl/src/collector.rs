//! sysctl 数据采集模块
//!
//! 本模块提供 sysctl 参数的读取、写入和列举功能。
//!
//! # 示例
//!
//! ```rust,no_run
//! use sysctl::collector::SysctlCollector;
//!
//! // 使用默认路径创建采集器
//! let collector = SysctlCollector::new();
//!
//! // 使用自定义路径创建采集器（用于测试）
//! use std::path::PathBuf;
//! let collector = SysctlCollector::with_path(PathBuf::from("/tmp/test_proc_sys"));
//! ```

use std::path::{Path, PathBuf};

use crate::types::DEFAULT_PROC_SYS_PATH;

/// Sysctl 数据采集器
///
/// 负责从 /proc/sys 文件系统读取和写入内核参数。
///
/// # 示例
///
/// ```rust,no_run
/// use sysctl::collector::SysctlCollector;
///
/// let collector = SysctlCollector::new();
/// // 后续可以使用 collector 读取或写入参数
/// ```
#[derive(Debug, Clone)]
pub struct SysctlCollector {
    /// /proc/sys 根路径
    ///
    /// 默认为 `/proc/sys`，可以通过 `with_path()` 自定义（主要用于测试）。
    proc_sys_path: PathBuf,
}

impl Default for SysctlCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl SysctlCollector {
    /// 创建一个新的 SysctlCollector 实例
    ///
    /// 使用默认的 `/proc/sys` 路径。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    ///
    /// let collector = SysctlCollector::new();
    /// ```
    pub fn new() -> Self {
        Self {
            proc_sys_path: PathBuf::from(DEFAULT_PROC_SYS_PATH),
        }
    }

    /// 使用自定义路径创建 SysctlCollector 实例
    ///
    /// 主要用于测试，允许指定一个临时目录作为 /proc/sys 的替代。
    ///
    /// # 参数
    ///
    /// * `path` - 自定义的 proc_sys 根路径
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::collector::SysctlCollector;
    /// use std::path::PathBuf;
    ///
    /// let collector = SysctlCollector::with_path(PathBuf::from("/tmp/test_proc_sys"));
    /// assert_eq!(collector.proc_sys_path(), std::path::Path::new("/tmp/test_proc_sys"));
    /// ```
    pub fn with_path(path: PathBuf) -> Self {
        Self {
            proc_sys_path: path,
        }
    }

    /// 获取 proc_sys 根路径的引用
    ///
    /// # 返回
    ///
    /// 返回当前配置的 /proc/sys 根路径。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    /// use std::path::Path;
    ///
    /// let collector = SysctlCollector::new();
    /// assert_eq!(collector.proc_sys_path(), Path::new("/proc/sys"));
    /// ```
    pub fn proc_sys_path(&self) -> &Path {
        &self.proc_sys_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collector_new() {
        let collector = SysctlCollector::new();
        assert_eq!(collector.proc_sys_path(), Path::new("/proc/sys"));
    }

    #[test]
    fn test_collector_with_path() {
        let custom_path = PathBuf::from("/tmp/test_proc_sys");
        let collector = SysctlCollector::with_path(custom_path.clone());
        assert_eq!(collector.proc_sys_path(), custom_path.as_path());
    }

    #[test]
    fn test_collector_default() {
        let collector = SysctlCollector::default();
        assert_eq!(collector.proc_sys_path(), Path::new("/proc/sys"));
    }

    #[test]
    fn test_collector_clone() {
        let collector = SysctlCollector::with_path(PathBuf::from("/custom/path"));
        let cloned = collector.clone();
        assert_eq!(collector.proc_sys_path(), cloned.proc_sys_path());
    }

    #[test]
    fn test_collector_debug() {
        let collector = SysctlCollector::new();
        let debug_str = format!("{:?}", collector);
        assert!(debug_str.contains("SysctlCollector"));
        assert!(debug_str.contains("proc_sys_path"));
    }
}
