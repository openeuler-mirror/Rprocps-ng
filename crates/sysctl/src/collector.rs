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

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::{Result, SysctlError};
use crate::types::{SysctlParam, DEFAULT_PROC_SYS_PATH};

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

    /// 读取单个内核参数
    ///
    /// 将参数名转换为对应的 /proc/sys 文件路径，读取文件内容并返回 SysctlParam。
    ///
    /// # 参数
    ///
    /// * `name` - 参数名（支持点号分隔如 kernel.hostname 或斜杠分隔如 kernel/hostname）
    ///
    /// # 返回
    ///
    /// 成功时返回包含参数名、值和路径的 SysctlParam。
    ///
    /// # 错误
    ///
    /// - `SysctlError::NotFound` - 参数不存在
    /// - `SysctlError::PermissionDenied` - 权限不足
    /// - `SysctlError::Io` - 其他 I/O 错误
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    ///
    /// let collector = SysctlCollector::new();
    /// match collector.read_param("kernel.hostname") {
    ///     Ok(param) => println!("{} = {}", param.name, param.value),
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn read_param(&self, name: &str) -> Result<SysctlParam> {
        // 创建 SysctlParam，自动处理参数名规范化和路径转换
        let param = SysctlParam::from_name_with_root(name, &self.proc_sys_path);

        // 读取文件内容
        let value = match fs::read_to_string(&param.path) {
            Ok(content) => content.trim_end_matches('\n').to_string(),
            Err(e) => {
                return Err(self.map_io_error(e, &param.name));
            }
        };

        Ok(param.with_value(value))
    }

    /// 将 I/O 错误映射为 SysctlError
    ///
    /// 根据 I/O 错误类型返回相应的 SysctlError 变体。
    fn map_io_error(&self, error: std::io::Error, key: &str) -> SysctlError {
        match error.kind() {
            ErrorKind::NotFound => SysctlError::NotFound {
                key: key.to_string(),
            },
            ErrorKind::PermissionDenied => SysctlError::PermissionDenied {
                key: key.to_string(),
            },
            _ => SysctlError::Io(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::TempDir;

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

    // ==================== read_param() 测试 ====================

    /// 创建临时测试目录和采集器
    fn setup_test_collector() -> (TempDir, SysctlCollector) {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::with_path(temp_dir.path().to_path_buf());
        (temp_dir, collector)
    }

    /// 在临时目录中创建参数文件
    fn create_param_file(temp_dir: &TempDir, relative_path: &str, content: &str) {
        let file_path = temp_dir.path().join(relative_path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).expect("Failed to create parent dirs");
        }
        let mut file = File::create(&file_path).expect("Failed to create file");
        write!(file, "{}", content).expect("Failed to write content");
    }

    #[test]
    fn test_read_param_simple() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "myhost\n");

        let result = collector.read_param("kernel.hostname");
        assert!(result.is_ok());

        let param = result.unwrap();
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(param.value, "myhost");
    }

    #[test]
    fn test_read_param_slash_separated_name() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "testhost\n");

        // 使用斜杠分隔的参数名
        let result = collector.read_param("kernel/hostname");
        assert!(result.is_ok());

        let param = result.unwrap();
        // 参数名应该被规范化为点号分隔
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(param.value, "testhost");
    }

    #[test]
    fn test_read_param_nested() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "net/ipv4/ip_forward", "1\n");

        let result = collector.read_param("net.ipv4.ip_forward");
        assert!(result.is_ok());

        let param = result.unwrap();
        assert_eq!(param.name, "net.ipv4.ip_forward");
        assert_eq!(param.value, "1");
    }

    #[test]
    fn test_read_param_no_trailing_newline() {
        let (temp_dir, collector) = setup_test_collector();
        // 文件内容没有尾部换行符
        create_param_file(&temp_dir, "kernel/ostype", "Linux");

        let result = collector.read_param("kernel.ostype");
        assert!(result.is_ok());

        let param = result.unwrap();
        assert_eq!(param.value, "Linux");
    }

    #[test]
    fn test_read_param_multiple_newlines() {
        let (temp_dir, collector) = setup_test_collector();
        // 文件内容有多个尾部换行符
        create_param_file(&temp_dir, "kernel/version", "5.15.0\n\n");

        let result = collector.read_param("kernel.version");
        assert!(result.is_ok());

        let param = result.unwrap();
        // 移除所有尾部换行符
        assert_eq!(param.value, "5.15.0");
    }

    #[test]
    fn test_read_param_multiline_value() {
        let (temp_dir, collector) = setup_test_collector();
        // 某些参数可能有多行值（如表格数据）
        create_param_file(&temp_dir, "kernel/test", "line1\nline2\nline3\n");

        let result = collector.read_param("kernel.test");
        assert!(result.is_ok());

        let param = result.unwrap();
        assert_eq!(param.value, "line1\nline2\nline3");
    }

    #[test]
    fn test_read_param_not_found() {
        let (_temp_dir, collector) = setup_test_collector();

        let result = collector.read_param("kernel.nonexistent");
        assert!(result.is_err());

        let err = result.unwrap_err();
        assert!(err.is_not_found());
        assert!(err.to_string().contains("kernel/nonexistent"));
    }

    #[test]
    fn test_read_param_path_correct() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "host\n");

        let result = collector.read_param("kernel.hostname");
        let param = result.unwrap();

        // 验证路径正确
        let expected_path = temp_dir.path().join("kernel/hostname");
        assert_eq!(param.path, expected_path);
    }

    #[test]
    fn test_read_param_empty_value() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/empty", "");

        let result = collector.read_param("kernel.empty");
        assert!(result.is_ok());

        let param = result.unwrap();
        assert_eq!(param.value, "");
    }

    #[test]
    fn test_read_param_whitespace_value() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/spaces", "  value with spaces  \n");

        let result = collector.read_param("kernel.spaces");
        assert!(result.is_ok());

        let param = result.unwrap();
        // 只移除尾部换行符，保留其他空白
        assert_eq!(param.value, "  value with spaces  ");
    }

    #[test]
    fn test_read_param_tab_separated_values() {
        let (temp_dir, collector) = setup_test_collector();
        // 某些参数使用制表符分隔多个值
        create_param_file(&temp_dir, "kernel/tabs", "val1\tval2\tval3\n");

        let result = collector.read_param("kernel.tabs");
        assert!(result.is_ok());

        let param = result.unwrap();
        assert_eq!(param.value, "val1\tval2\tval3");
    }

    // ==================== 使用真实 /proc/sys 的测试 ====================

    #[test]
    fn test_read_param_real_kernel_hostname() {
        // 使用真实的 /proc/sys 读取 kernel.hostname
        let collector = SysctlCollector::new();
        let result = collector.read_param("kernel.hostname");

        // 这个参数应该总是存在的
        assert!(result.is_ok());

        let param = result.unwrap();
        assert_eq!(param.name, "kernel.hostname");
        assert!(!param.value.is_empty());
    }

    #[test]
    fn test_read_param_real_kernel_ostype() {
        let collector = SysctlCollector::new();
        let result = collector.read_param("kernel.ostype");

        assert!(result.is_ok());

        let param = result.unwrap();
        assert_eq!(param.name, "kernel.ostype");
        assert_eq!(param.value, "Linux");
    }

    #[test]
    fn test_read_param_real_not_found() {
        let collector = SysctlCollector::new();
        let result = collector.read_param("kernel.this_param_does_not_exist_12345");

        assert!(result.is_err());
        assert!(result.unwrap_err().is_not_found());
    }
}
