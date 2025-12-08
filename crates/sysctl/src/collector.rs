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

    /// 写入单个内核参数
    ///
    /// 将参数名转换为对应的 /proc/sys 文件路径，写入指定的值。
    ///
    /// # 参数
    ///
    /// * `name` - 参数名（支持点号分隔如 kernel.hostname 或斜杠分隔如 kernel/hostname）
    /// * `value` - 要写入的值
    ///
    /// # 返回
    ///
    /// 成功时返回 Ok(())。
    ///
    /// # 错误
    ///
    /// - `SysctlError::NotFound` - 参数不存在
    /// - `SysctlError::PermissionDenied` - 权限不足
    /// - `SysctlError::ReadOnly` - 参数只读
    /// - `SysctlError::InvalidValue` - 值无效
    /// - `SysctlError::Io` - 其他 I/O 错误
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    ///
    /// let collector = SysctlCollector::new();
    /// match collector.write_param("kernel.hostname", "newhost") {
    ///     Ok(()) => println!("Parameter set successfully"),
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn write_param(&self, name: &str, value: &str) -> Result<()> {
        // 创建 SysctlParam，自动处理参数名规范化和路径转换
        let param = SysctlParam::from_name_with_root(name, &self.proc_sys_path);

        // 写入文件内容
        match fs::write(&param.path, value) {
            Ok(()) => Ok(()),
            Err(e) => Err(self.map_write_error(e, &param.name)),
        }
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

    /// 列出所有内核参数
    ///
    /// 递归遍历 /proc/sys 目录，读取所有可读的内核参数。
    /// 不可读的文件（如权限不足或目录）会被跳过。
    ///
    /// # 返回
    ///
    /// 成功时返回包含所有可读参数的 Vec<SysctlParam>。
    /// 参数按名称排序。
    ///
    /// # 错误
    ///
    /// - `SysctlError::Io` - 无法读取 /proc/sys 目录
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    ///
    /// let collector = SysctlCollector::new();
    /// match collector.list_all_params() {
    ///     Ok(params) => {
    ///         for param in params {
    ///             println!("{} = {}", param.name, param.value);
    ///         }
    ///     }
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn list_all_params(&self) -> Result<Vec<SysctlParam>> {
        let mut params = Vec::new();
        self.collect_params_recursive(&self.proc_sys_path, &mut params);
        
        // 按参数名排序
        params.sort_by(|a, b| a.name.cmp(&b.name));
        
        Ok(params)
    }

    /// 递归收集参数
    ///
    /// 遍历目录，对于文件尝试读取其内容，对于子目录递归处理。
    /// 不可读的文件会被静默跳过。
    fn collect_params_recursive(&self, dir: &Path, params: &mut Vec<SysctlParam>) {
        // 尝试读取目录内容，失败则跳过
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(_) => return,
        };

        for entry in entries.flatten() {
            let path = entry.path();
            
            // 获取文件类型
            let file_type = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };

            if file_type.is_dir() {
                // 递归处理子目录
                self.collect_params_recursive(&path, params);
            } else if file_type.is_file() {
                // 尝试读取文件内容
                if let Some(param) = self.try_read_param_from_path(&path) {
                    params.push(param);
                }
            }
            // 跳过符号链接和其他类型
        }
    }

    /// 尝试从路径读取参数
    ///
    /// 如果文件可读，返回 Some(SysctlParam)；否则返回 None。
    fn try_read_param_from_path(&self, path: &Path) -> Option<SysctlParam> {
        // 从路径创建 SysctlParam
        let param = SysctlParam::from_path_with_root(path, &self.proc_sys_path)?;
        
        // 尝试读取文件内容
        let value = match fs::read_to_string(path) {
            Ok(content) => content.trim_end_matches('\n').to_string(),
            Err(_) => return None,
        };

        Some(param.with_value(value))
    }

    /// 将写入时的 I/O 错误映射为 SysctlError
    ///
    /// 根据 I/O 错误类型返回相应的 SysctlError 变体。
    /// 写入错误需要特殊处理只读文件系统和无效参数的情况。
    fn map_write_error(&self, error: std::io::Error, key: &str) -> SysctlError {
        // 检查原始 OS 错误码
        // EROFS (30) - Read-only file system
        // EINVAL (22) - Invalid argument
        if let Some(os_error) = error.raw_os_error() {
            match os_error {
                libc::EROFS => {
                    return SysctlError::ReadOnly {
                        key: key.to_string(),
                    };
                }
                libc::EINVAL => {
                    return SysctlError::InvalidValue {
                        key: key.to_string(),
                        message: "Invalid argument".to_string(),
                    };
                }
                _ => {}
            }
        }

        // 回退到标准错误类型处理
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

    // ==================== write_param() 测试 ====================

    #[test]
    fn test_write_param_simple() {
        let (temp_dir, collector) = setup_test_collector();
        // 先创建文件
        create_param_file(&temp_dir, "kernel/hostname", "oldhost\n");

        // 写入新值
        let result = collector.write_param("kernel.hostname", "newhost");
        assert!(result.is_ok());

        // 验证写入成功
        let read_result = collector.read_param("kernel.hostname");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "newhost");
    }

    #[test]
    fn test_write_param_slash_separated_name() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "oldhost\n");

        // 使用斜杠分隔的参数名写入
        let result = collector.write_param("kernel/hostname", "newhost");
        assert!(result.is_ok());

        // 验证写入成功
        let read_result = collector.read_param("kernel.hostname");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "newhost");
    }

    #[test]
    fn test_write_param_nested() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "net/ipv4/ip_forward", "0\n");

        let result = collector.write_param("net.ipv4.ip_forward", "1");
        assert!(result.is_ok());

        let read_result = collector.read_param("net.ipv4.ip_forward");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "1");
    }

    #[test]
    fn test_write_param_empty_value() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/test", "oldvalue\n");

        let result = collector.write_param("kernel.test", "");
        assert!(result.is_ok());

        let read_result = collector.read_param("kernel.test");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "");
    }

    #[test]
    fn test_write_param_with_newline() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/test", "oldvalue\n");

        // 写入带换行符的值
        let result = collector.write_param("kernel.test", "newvalue\n");
        assert!(result.is_ok());

        // read_param 会去掉尾部换行符
        let read_result = collector.read_param("kernel.test");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "newvalue");
    }

    #[test]
    fn test_write_param_not_found() {
        let (_temp_dir, collector) = setup_test_collector();

        // 尝试写入不存在的参数
        let result = collector.write_param("kernel.nonexistent", "value");
        assert!(result.is_err());

        let err = result.unwrap_err();
        assert!(err.is_not_found());
    }

    #[test]
    fn test_write_param_multiline_value() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/test", "old\n");

        // 写入多行值
        let result = collector.write_param("kernel.test", "line1\nline2\nline3");
        assert!(result.is_ok());

        let read_result = collector.read_param("kernel.test");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "line1\nline2\nline3");
    }

    #[test]
    fn test_write_param_whitespace_value() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/test", "old\n");

        let result = collector.write_param("kernel.test", "  value with spaces  ");
        assert!(result.is_ok());

        let read_result = collector.read_param("kernel.test");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "  value with spaces  ");
    }

    #[test]
    fn test_write_param_tab_separated_values() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/test", "old\n");

        let result = collector.write_param("kernel.test", "val1\tval2\tval3");
        assert!(result.is_ok());

        let read_result = collector.read_param("kernel.test");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "val1\tval2\tval3");
    }

    #[test]
    fn test_write_param_creates_file_in_existing_dir() {
        let (temp_dir, collector) = setup_test_collector();
        // 创建目录但不创建文件
        fs::create_dir_all(temp_dir.path().join("kernel")).expect("Failed to create dir");

        // 写入会创建新文件
        let result = collector.write_param("kernel.newparam", "value");
        assert!(result.is_ok());

        let read_result = collector.read_param("kernel.newparam");
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().value, "value");
    }

    // ==================== write_param() 真实 /proc/sys 测试 ====================
    // 注意：这些测试需要 root 权限才能成功写入

    #[test]
    fn test_write_param_real_permission_denied() {
        // 非 root 用户尝试写入应该返回权限错误
        let collector = SysctlCollector::new();
        
        // 尝试写入一个通常需要 root 权限的参数
        let result = collector.write_param("kernel.hostname", "testhost");
        
        // 如果不是 root，应该返回权限错误
        if !nix_is_root() {
            assert!(result.is_err());
            let err = result.unwrap_err();
            assert!(err.is_permission_denied());
        }
    }

    /// 检查当前用户是否为 root
    fn nix_is_root() -> bool {
        unsafe { libc::geteuid() == 0 }
    }

    // ==================== list_all_params() 测试 ====================

    #[test]
    fn test_list_all_params_empty_dir() {
        let (_, collector) = setup_test_collector();

        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        assert!(params.is_empty());
    }

    #[test]
    fn test_list_all_params_single_file() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "myhost\n");

        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].name, "kernel.hostname");
        assert_eq!(params[0].value, "myhost");
    }

    #[test]
    fn test_list_all_params_multiple_files() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "myhost\n");
        create_param_file(&temp_dir, "kernel/ostype", "Linux\n");
        create_param_file(&temp_dir, "kernel/version", "5.15.0\n");

        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 3);
    }

    #[test]
    fn test_list_all_params_nested_dirs() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "myhost\n");
        create_param_file(&temp_dir, "net/ipv4/ip_forward", "1\n");
        create_param_file(&temp_dir, "net/ipv4/conf/all/forwarding", "0\n");

        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 3);

        // 验证嵌套参数名正确
        let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
        assert!(names.contains(&"kernel.hostname"));
        assert!(names.contains(&"net.ipv4.ip_forward"));
        assert!(names.contains(&"net.ipv4.conf.all.forwarding"));
    }

    #[test]
    fn test_list_all_params_sorted() {
        let (temp_dir, collector) = setup_test_collector();
        // 创建文件时故意不按顺序
        create_param_file(&temp_dir, "z/param", "z\n");
        create_param_file(&temp_dir, "a/param", "a\n");
        create_param_file(&temp_dir, "m/param", "m\n");

        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 3);

        // 验证按名称排序
        assert_eq!(params[0].name, "a.param");
        assert_eq!(params[1].name, "m.param");
        assert_eq!(params[2].name, "z.param");
    }

    #[test]
    fn test_list_all_params_skips_empty_dirs() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "myhost\n");
        // 创建空目录
        fs::create_dir_all(temp_dir.path().join("empty_dir")).expect("Failed to create dir");

        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].name, "kernel.hostname");
    }

    #[test]
    fn test_list_all_params_values_correct() {
        let (temp_dir, collector) = setup_test_collector();
        create_param_file(&temp_dir, "kernel/hostname", "host1\n");
        create_param_file(&temp_dir, "kernel/ostype", "Linux\n");

        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        
        // 找到对应的参数并验证值
        let hostname = params.iter().find(|p| p.name == "kernel.hostname").unwrap();
        assert_eq!(hostname.value, "host1");

        let ostype = params.iter().find(|p| p.name == "kernel.ostype").unwrap();
        assert_eq!(ostype.value, "Linux");
    }

    #[test]
    fn test_list_all_params_with_special_values() {
        let (temp_dir, collector) = setup_test_collector();
        // 测试各种特殊值
        create_param_file(&temp_dir, "kernel/empty", "");
        create_param_file(&temp_dir, "kernel/spaces", "  value  \n");
        create_param_file(&temp_dir, "kernel/tabs", "val1\tval2\n");
        create_param_file(&temp_dir, "kernel/multiline", "line1\nline2\n");

        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 4);

        let empty = params.iter().find(|p| p.name == "kernel.empty").unwrap();
        assert_eq!(empty.value, "");

        let spaces = params.iter().find(|p| p.name == "kernel.spaces").unwrap();
        assert_eq!(spaces.value, "  value  ");

        let tabs = params.iter().find(|p| p.name == "kernel.tabs").unwrap();
        assert_eq!(tabs.value, "val1\tval2");

        let multiline = params.iter().find(|p| p.name == "kernel.multiline").unwrap();
        assert_eq!(multiline.value, "line1\nline2");
    }

    // ==================== list_all_params() 真实 /proc/sys 测试 ====================

    #[test]
    #[ignore = "遍历真实 /proc/sys 可能会阻塞在某些特殊文件上"]
    fn test_list_all_params_real() {
        let collector = SysctlCollector::new();
        let result = collector.list_all_params();

        // 应该能成功读取
        assert!(result.is_ok());

        let params = result.unwrap();
        
        // 应该有很多参数
        assert!(!params.is_empty());
        
        // 应该包含一些常见的参数
        let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
        assert!(names.contains(&"kernel.hostname") || names.contains(&"kernel.ostype"));
    }

    #[test]
    #[ignore = "遍历真实 /proc/sys 可能会阻塞在某些特殊文件上"]
    fn test_list_all_params_real_sorted() {
        let collector = SysctlCollector::new();
        let result = collector.list_all_params();
        assert!(result.is_ok());

        let params = result.unwrap();
        
        // 验证排序
        for i in 1..params.len() {
            assert!(
                params[i - 1].name <= params[i].name,
                "Parameters not sorted: {} > {}",
                params[i - 1].name,
                params[i].name
            );
        }
    }
}
