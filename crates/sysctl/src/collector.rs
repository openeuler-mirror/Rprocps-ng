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
use std::io::{BufRead, BufReader, ErrorKind};
use std::path::{Path, PathBuf};

use crate::error::{Result, SysctlError};
use crate::types::{SysctlParam, DEFAULT_PROC_SYS_PATH};

/// 系统配置加载结果类型
///
/// 包含已加载的配置文件路径列表和解析出的参数列表
type SystemLoadResult = (Vec<PathBuf>, Vec<(String, String)>);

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

    /// 是否包含废弃的参数
    ///
    /// 当为 true 时，list_all_params 会包含废弃的参数（如 base_reachable_time）。
    /// 对应 sysctl 的 --deprecated 选项。
    include_deprecated: bool,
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
            include_deprecated: false,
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
            include_deprecated: false,
        }
    }

    /// 使用自定义路径和 deprecated 标志创建 SysctlCollector 实例
    ///
    /// # 参数
    ///
    /// * `path` - 自定义的 proc_sys 根路径
    /// * `include_deprecated` - 是否包含废弃的参数
    pub fn with_path_and_deprecated(path: PathBuf, include_deprecated: bool) -> Self {
        Self {
            proc_sys_path: path,
            include_deprecated,
        }
    }

    /// 设置是否包含废弃的参数
    pub fn set_include_deprecated(&mut self, include_deprecated: bool) {
        self.include_deprecated = include_deprecated;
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
        // 检查参数名是否为空 - 与上游 procps-ng 行为一致
        // 空参数名应该返回 UnknownKey 错误（退出码 255）
        if name.is_empty() {
            return Err(SysctlError::UnknownKey {
                key: name.to_string(),
            });
        }

        // 检查是否有重复的分隔符 - 与上游 procps-ng 行为一致
        // 只显示从第一个重复分隔符开始的部分
        if let Some(pos) = name.find("..") {
            eprintln!(
                "sysctl: separators should not be repeated: {}",
                &name[pos..]
            );
        } else if let Some(pos) = name.find("//") {
            eprintln!(
                "sysctl: separators should not be repeated: {}",
                &name[pos..]
            );
        }

        // 创建 SysctlParam，自动处理参数名规范化和路径转换
        let param = SysctlParam::from_name_with_root(name, &self.proc_sys_path);

        // 读取文件内容
        // 使用 BufReader 逐行读取，因为 /proc 文件系统的某些文件
        // 使用 fs::read_to_string 无法正确读取全部内容
        let value = match self.read_file_content(&param.path) {
            Ok(content) => content,
            Err(e) => {
                return Err(self.map_io_error(e, &param.name));
            }
        };

        Ok(param.with_value(value))
    }

    /// 读取文件内容
    ///
    /// 使用 BufReader 逐行读取文件内容，以正确处理 /proc 文件系统的特殊文件。
    fn read_file_content(&self, path: &Path) -> std::io::Result<String> {
        use std::fs::File;

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut lines = Vec::new();

        for line in reader.lines() {
            lines.push(line?);
        }

        // 将所有行连接起来，保留换行符
        // 注意：不移除尾部空行，以与原生 sysctl 行为一致
        if lines.is_empty() {
            Ok(String::new())
        } else {
            Ok(lines.join("\n"))
        }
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
        // 检查参数名是否为空
        // 与原生 sysctl 行为一致：空参数名会导致路径为 /proc/sys/
        if name.is_empty() {
            return Err(SysctlError::Parse {
                message: format!(
                    "Path is not under /proc/sys/: {}/",
                    self.proc_sys_path.display()
                ),
            });
        }

        // 检查是否包含通配符（* 字符）
        // 注意：不要将 'all' 或 'default' 当作通配符，它们是特殊的接口名
        if name.contains('*') {
            // 展开通配符并写入所有匹配的参数
            return self.write_param_wildcard(name, value);
        }

        // 创建 SysctlParam，自动处理参数名规范化和路径转换
        let param = SysctlParam::from_name_with_root(name, &self.proc_sys_path);

        // 写入文件内容
        match fs::write(&param.path, value) {
            Ok(()) => Ok(()),
            Err(e) => Err(self.map_write_error(e, &param.name)),
        }
    }

    /// 写入通配符参数
    ///
    /// 展开通配符并写入所有匹配的参数。
    /// 与原生 sysctl 行为一致：如果没有匹配的参数，返回错误。
    ///
    /// 注意：虽然会写入所有匹配的参数，但只返回成功状态，不返回具体写入的参数列表。
    /// 这是因为在 dry-run 模式下，runner 会负责输出参数。
    fn write_param_wildcard(&self, pattern: &str, value: &str) -> Result<()> {
        // 展开通配符
        let matches = self.expand_wildcard(pattern)?;

        if matches.is_empty() {
            // 没有匹配的参数，返回 NotFound 错误
            return Err(SysctlError::NotFound {
                key: pattern.to_string(),
            });
        }

        // 写入所有匹配的参数
        // 注意：即使某些参数写入失败，也继续写入其他参数
        // 这与原生 sysctl 的行为一致
        let mut has_error = false;
        let mut first_error: Option<SysctlError> = None;

        for param_name in matches {
            // 递归调用 write_param（不会再次匹配通配符）
            if let Err(e) = self.write_param(&param_name, value) {
                has_error = true;
                if first_error.is_none() {
                    first_error = Some(e);
                }
            }
        }

        if has_error {
            // 返回第一个错误
            if let Some(err) = first_error {
                return Err(err);
            }
        }

        Ok(())
    }

    /// 展开通配符参数名
    ///
    /// 将包含通配符的参数名展开为所有匹配的实际参数名。
    /// 例如：net.ipv4.conf.*.rp_filter -> [net.ipv4.conf.all.rp_filter, net.ipv4.conf.default.rp_filter, ...]
    pub fn expand_wildcard(&self, pattern: &str) -> Result<Vec<String>> {
        // 将参数名转换为路径模式
        // 例如：net.ipv4.conf.*.rp_filter -> /proc/sys/net/ipv4/conf/*/rp_filter
        let path_pattern = pattern.replace('.', "/");

        // 分割路径为各个部分
        let parts: Vec<&str> = path_pattern.split('/').collect();

        // 从根路径开始递归匹配
        let mut matches = Vec::new();
        self.match_wildcard_recursive(&self.proc_sys_path, &parts, 0, &mut matches);

        Ok(matches)
    }

    /// 递归匹配通配符路径
    ///
    /// # 参数
    ///
    /// * `current_dir` - 当前目录路径
    /// * `parts` - 路径各部分（已分割）
    /// * `part_index` - 当前处理的部分索引
    /// * `matches` - 用于存储匹配结果的向量
    fn match_wildcard_recursive(
        &self,
        current_dir: &Path,
        parts: &[&str],
        part_index: usize,
        matches: &mut Vec<String>,
    ) {
        // 如果已经处理完所有部分，检查当前路径是否是文件
        if part_index >= parts.len() {
            if current_dir.is_file() {
                // 将路径转换回参数名
                if let Some(param) =
                    SysctlParam::from_path_with_root(current_dir, &self.proc_sys_path)
                {
                    matches.push(param.name);
                }
            }
            return;
        }

        let current_part = parts[part_index];

        if current_part == "*" {
            // 通配符：遍历当前目录下的所有条目
            if let Ok(entries) = fs::read_dir(current_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    // 递归处理下一部分
                    self.match_wildcard_recursive(&path, parts, part_index + 1, matches);
                }
            }
        } else {
            // 普通路径部分：直接拼接
            let next_path = current_dir.join(current_part);
            if next_path.exists() {
                self.match_wildcard_recursive(&next_path, parts, part_index + 1, matches);
            }
        }
    }

    /// 检查参数是否存在
    ///
    /// 检查指定的内核参数是否存在于 /proc/sys 文件系统中。
    /// 这用于 --dry-run 模式下验证参数是否有效。
    ///
    /// # 参数
    ///
    /// * `name` - 参数名（支持点号分隔如 kernel.hostname 或斜杠分隔如 kernel/hostname）
    ///
    /// # 返回
    ///
    /// - `Ok(SysctlParam)` - 参数存在，返回参数信息
    /// - `Err(SysctlError::NotFound)` - 参数不存在
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    ///
    /// let collector = SysctlCollector::new();
    /// match collector.check_param_exists("kernel.hostname") {
    ///     Ok(param) => println!("Parameter {} exists", param.name),
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn check_param_exists(&self, name: &str) -> Result<SysctlParam> {
        // 创建 SysctlParam，自动处理参数名规范化和路径转换
        let param = SysctlParam::from_name_with_root(name, &self.proc_sys_path);

        // 使用 stat 检查文件是否存在（与上游 sysctl --dry-run 行为一致）
        match fs::metadata(&param.path) {
            Ok(_) => Ok(param),
            Err(e) => Err(self.map_io_error(e, &param.name)),
        }
    }

    /// 检查参数是否可写
    ///
    /// 检查指定的内核参数是否可写。这用于 --dry-run 模式下验证参数是否可以被写入。
    /// 与上游 sysctl --dry-run 行为一致，会尝试打开文件进行写入以检查权限。
    ///
    /// # 参数
    ///
    /// * `name` - 参数名（支持点号分隔如 kernel.hostname 或斜杠分隔如 kernel/hostname）
    ///
    /// # 返回
    ///
    /// - `Ok(SysctlParam)` - 参数存在且可写，返回参数信息
    /// - `Err(SysctlError::NotFound)` - 参数不存在
    /// - `Err(SysctlError::OperationNotPermitted)` - 参数只读
    /// - `Err(SysctlError::PermissionDenied)` - 权限不足
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    ///
    /// let collector = SysctlCollector::new();
    /// match collector.check_param_writable("kernel.hostname") {
    ///     Ok(param) => println!("Parameter {} is writable", param.name),
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn check_param_writable(&self, name: &str) -> Result<SysctlParam> {
        use std::fs::OpenOptions;

        // 检查参数名是否为空
        // 与原生 sysctl 行为一致：空参数名会导致路径为 /proc/sys/
        if name.is_empty() {
            return Err(SysctlError::Parse {
                message: format!(
                    "Path is not under /proc/sys/: {}/",
                    self.proc_sys_path.display()
                ),
            });
        }

        // 检查是否包含通配符
        if name.contains('*') {
            // 通配符参数：展开并检查第一个匹配的参数
            let matches = self.expand_wildcard(name)?;
            if matches.is_empty() {
                return Err(SysctlError::NotFound {
                    key: name.to_string(),
                });
            }
            // 只检查第一个匹配的参数（与原生 sysctl 行为一致）
            return self.check_param_writable(&matches[0]);
        }

        // 创建 SysctlParam，自动处理参数名规范化和路径转换
        let param = SysctlParam::from_name_with_root(name, &self.proc_sys_path);

        // 尝试以写入模式打开文件来检查是否可写
        // 这与上游 sysctl --dry-run 的行为一致
        match OpenOptions::new().write(true).open(&param.path) {
            Ok(_) => Ok(param),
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
            ErrorKind::NotADirectory => {
                // 对于 NotADirectory 错误，使用 CannotStat 错误类型
                // 这与原生 sysctl 的行为一致
                let param = SysctlParam::from_name_with_root(key, &self.proc_sys_path);
                SysctlError::CannotStat(param.path, error)
            }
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
    /// 成功时返回包含所有可读参数的 `Vec<SysctlParam>`。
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

    /// 列出所有内核参数名（不读取值）
    ///
    /// 递归遍历 /proc/sys 目录，列出所有参数名。
    /// 与 `list_all_params` 不同，此方法不读取文件内容，
    /// 因此即使某些文件无法读取也会列出其参数名。
    /// 这与 procps-ng sysctl -a -N 的行为一致。
    ///
    /// # 返回
    ///
    /// 成功时返回包含所有参数的 `Vec<SysctlParam>`（值为空字符串）。
    /// 参数按名称排序。
    ///
    /// # 错误
    ///
    /// - `SysctlError::Io` - 无法读取 /proc/sys 目录
    pub fn list_all_param_names(&self) -> Result<Vec<SysctlParam>> {
        let mut params = Vec::new();
        self.collect_param_names_recursive(&self.proc_sys_path, &mut params);

        // 按参数名排序
        params.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(params)
    }

    /// 递归收集参数名（不读取值）
    ///
    /// 遍历目录，对于文件只记录其参数名，对于子目录递归处理。
    fn collect_param_names_recursive(&self, dir: &Path, params: &mut Vec<SysctlParam>) {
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
                self.collect_param_names_recursive(&path, params);
            } else if file_type.is_file() {
                // 只记录参数名，不读取值
                if let Some(param) = self.try_get_param_name_from_path(&path) {
                    params.push(param);
                }
            }
            // 跳过符号链接和其他类型
        }
    }

    /// 尝试从路径获取参数名（不读取值）
    ///
    /// 如果路径有效，返回 Some(SysctlParam)（值为空字符串）；否则返回 None。
    /// 会跳过废弃的参数和只写参数（与 procps-ng sysctl 行为一致）。
    fn try_get_param_name_from_path(&self, path: &Path) -> Option<SysctlParam> {
        // 检查文件是否可读（跳过只写文件）
        // 与 procps-ng sysctl -a -N 行为一致
        if let Ok(metadata) = fs::metadata(path) {
            use std::os::unix::fs::PermissionsExt;
            let mode = metadata.permissions().mode();
            // 检查是否有任何读权限（owner, group, or other）
            if mode & 0o444 == 0 {
                return None;
            }
        }

        // 从路径创建 SysctlParam
        let param = SysctlParam::from_path_with_root(path, &self.proc_sys_path)?;

        // 跳过废弃的参数（除非设置了 include_deprecated）
        if !self.include_deprecated && self.is_deprecated_param(&param.name) {
            return None;
        }

        // 返回参数（值为空字符串）
        Some(param)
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
    /// 会跳过废弃的参数和触发器参数（与 procps-ng sysctl 行为一致）。
    fn try_read_param_from_path(&self, path: &Path) -> Option<SysctlParam> {
        // 从路径创建 SysctlParam
        let param = SysctlParam::from_path_with_root(path, &self.proc_sys_path)?;

        // 跳过废弃的参数（除非设置了 include_deprecated）
        if !self.include_deprecated && self.is_deprecated_param(&param.name) {
            return None;
        }

        // 跳过触发器参数（与 procps-ng sysctl -a 行为一致）
        if self.is_trigger_param(&param.name) {
            return None;
        }

        // 尝试读取文件内容
        // 使用 read_file_content 以正确处理 /proc 文件系统的特殊文件
        let value = match self.read_file_content(path) {
            Ok(content) => content,
            Err(_) => return None,
        };

        Some(param.with_value(value))
    }

    /// 检查参数是否为废弃参数
    ///
    /// procps-ng sysctl 在 -a 模式下会跳过某些废弃的参数。
    /// 这些参数通常有对应的 _ms 版本（毫秒单位）。
    fn is_deprecated_param(&self, name: &str) -> bool {
        // 废弃的参数列表（与 procps-ng sysctl 行为一致）
        // 这些参数通常有对应的 _ms 版本
        const DEPRECATED_SUFFIXES: &[&str] = &[".base_reachable_time", ".retrans_time"];

        // 检查是否匹配废弃后缀
        for suffix in DEPRECATED_SUFFIXES {
            if name.ends_with(suffix) {
                // 确保不是 _ms 版本
                if !name.ends_with("_ms") {
                    return true;
                }
            }
        }

        false
    }

    /// 检查参数是否为触发器参数（只在 -a 模式下跳过，-a -N 模式下不跳过）
    ///
    /// 触发器参数是一些特殊的内核参数，读取它们会触发某些操作，
    /// 但不返回有意义的值。procps-ng sysctl 在 -a 模式下跳过这些参数。
    fn is_trigger_param(&self, name: &str) -> bool {
        // 触发器参数列表
        const TRIGGER_PARAMS: &[&str] = &["vm.stat_refresh"];

        TRIGGER_PARAMS.contains(&name)
    }

    /// 将写入时的 I/O 错误映射为 SysctlError
    ///
    /// 根据 I/O 错误类型返回相应的 SysctlError 变体。
    /// 写入错误需要特殊处理只读文件系统和无效参数的情况。
    fn map_write_error(&self, error: std::io::Error, key: &str) -> SysctlError {
        // 检查原始 OS 错误码
        // EROFS (30) - Read-only file system
        // EINVAL (22) - Invalid argument
        // EACCES (13) - Permission denied (用于只读参数)
        // EPERM (1) - Operation not permitted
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
                libc::EPERM => {
                    return SysctlError::OperationNotPermitted {
                        key: key.to_string(),
                    };
                }
                libc::EACCES => {
                    // EACCES 用于只读参数（如 kernel.ostype）
                    // 与上游 sysctl 一致，返回 "Operation not permitted" 并退出码 0
                    return SysctlError::OperationNotPermitted {
                        key: key.to_string(),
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
            ErrorKind::PermissionDenied => SysctlError::OperationNotPermitted {
                key: key.to_string(),
            },
            _ => SysctlError::Io(error),
        }
    }

    /// 从配置文件加载参数
    ///
    /// 解析 sysctl 配置文件，返回参数名和值的列表。
    /// 配置文件格式与 procps-ng sysctl 兼容：
    /// - 以 `#` 或 `;` 开头的行为注释
    /// - 空行被忽略
    /// - 参数格式为 `name = value` 或 `name=value`
    /// - 参数名前的 `-` 前缀表示忽略该参数的错误（返回时保留）
    /// - 参数名和值两端的空白会被去除
    ///
    /// # 参数
    ///
    /// * `path` - 配置文件路径
    ///
    /// # 返回
    ///
    /// 成功时返回 `Vec<(String, String)>`，每个元素为 (参数名, 参数值)。
    /// 参数名可能以 `-` 开头，表示忽略该参数的错误。
    ///
    /// # 错误
    ///
    /// - `SysctlError::Io` - 无法读取文件
    /// - `SysctlError::Parse` - 配置文件格式错误
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    /// use std::path::Path;
    ///
    /// let collector = SysctlCollector::new();
    /// match collector.load_file(Path::new("/etc/sysctl.conf")) {
    ///     Ok(params) => {
    ///         for (name, value) in params {
    ///             println!("{} = {}", name, value);
    ///         }
    ///     }
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn load_file(&self, path: &Path) -> Result<Vec<(String, String)>> {
        // 检查路径是否是目录 - 与上游 procps-ng 一致，目录静默返回空列表
        if path.is_dir() {
            return Ok(Vec::new());
        }

        let file = fs::File::open(path).map_err(|e| {
            // 格式与上游 procps-ng 一致: cannot open "path": error message
            // 使用 kind() 的描述而不是完整的 Display，避免包含 "(os error N)"
            let error_desc = match e.kind() {
                ErrorKind::NotFound => "No such file or directory",
                ErrorKind::PermissionDenied => "Permission denied",
                ErrorKind::AlreadyExists => "File exists",
                ErrorKind::InvalidInput => "Invalid argument",
                ErrorKind::InvalidData => "Invalid data",
                _ => "I/O error",
            };
            // 文件打开错误使用 CannotOpenFile，它返回退出码 1（与原生 sysctl 一致）
            SysctlError::CannotOpenFile(
                path.to_path_buf(),
                std::io::Error::new(e.kind(), error_desc),
            )
        })?;

        let reader = BufReader::new(file);
        let mut params = Vec::new();

        for (line_num, line_result) in reader.lines().enumerate() {
            let line = line_result?;

            // 解析行，如果返回 Some 则添加到结果
            if let Some((name, value)) = self.parse_config_line(&line, line_num + 1, path)? {
                params.push((name, value));
            }
        }

        Ok(params)
    }

    /// 解析配置文件的一行
    ///
    /// # 参数
    ///
    /// * `line` - 要解析的行
    /// * `line_num` - 行号（用于错误消息）
    /// * `path` - 文件路径（用于错误消息）
    ///
    /// # 返回
    ///
    /// - `Ok(Some((name, value)))` - 成功解析出参数
    /// - `Ok(None)` - 该行是注释或空行，或者是无效语法（已输出错误）
    /// - `Err(...)` - 解析错误
    fn parse_config_line(
        &self,
        line: &str,
        line_num: usize,
        path: &Path,
    ) -> Result<Option<(String, String)>> {
        // 去除行首空白
        let trimmed = line.trim_start();

        // 空行或注释行
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            return Ok(None);
        }

        // 检查是否以 - 开头（表示忽略错误）
        // 与原生 sysctl 行为一致：先去掉 - 前缀，然后再检查语法
        // 如果去掉 - 后的内容无效，不报告错误（因为 - 表示忽略错误）
        let (content, has_dash_prefix) = if let Some(stripped) = trimmed.strip_prefix('-') {
            (stripped, true)
        } else {
            (trimmed, false)
        };

        // 查找等号位置
        let eq_pos = match content.find('=') {
            Some(pos) => pos,
            None => {
                // 没有等号，这是无效语法
                // 如果有 - 前缀，静默跳过（不报告错误）
                // 否则输出错误消息
                if !has_dash_prefix {
                    eprintln!(
                        "sysctl: {}({}): invalid syntax, continuing...",
                        path.display(),
                        line_num
                    );
                }
                return Ok(None);
            }
        };

        // 分割参数名和值
        let name = content[..eq_pos].trim();
        let value = content[eq_pos + 1..].trim();

        if name.is_empty() {
            // 参数名为空，忽略该行
            return Ok(None);
        }

        // 如果有 - 前缀，需要保留它
        let final_name = if has_dash_prefix {
            format!("-{}", name)
        } else {
            name.to_string()
        };

        Ok(Some((final_name, value.to_string())))
    }

    /// 从系统目录加载配置
    ///
    /// 按照 procps-ng sysctl 的顺序从多个系统目录加载配置文件。
    /// 目录按以下优先级顺序处理（后加载的文件覆盖先前的值）：
    ///
    /// 1. /usr/lib/sysctl.d/*.conf
    /// 2. /lib/sysctl.d/*.conf
    /// 3. /usr/local/lib/sysctl.d/*.conf
    /// 4. /etc/sysctl.d/*.conf
    /// 5. /run/sysctl.d/*.conf
    /// 6. /etc/sysctl.conf
    ///
    /// 每个目录中的文件按文件名字母顺序排序后加载。
    /// 不存在的目录会被静默跳过。
    ///
    /// 注意：这个顺序与 procps-ng 的实际行为一致。虽然文档中说的顺序不同，
    /// 但实际代码中是先加载 /usr/lib 和 /lib，然后是 /usr/local/lib，
    /// 接着是 /etc，最后是 /run。
    ///
    /// # 返回
    ///
    /// 返回一个元组 `(files, params)`：
    /// - `files`: 成功加载的配置文件路径列表
    /// - `params`: 所有参数名和值的列表
    ///
    /// # 错误
    ///
    /// - `SysctlError::Io` - 读取文件时发生 I/O 错误
    /// - `SysctlError::Parse` - 配置文件格式错误
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use sysctl::collector::SysctlCollector;
    ///
    /// let collector = SysctlCollector::new();
    /// match collector.load_system() {
    ///     Ok((files, params)) => {
    ///         for file in &files {
    ///             println!("* Applying {} ...", file.display());
    ///         }
    ///         for (name, value) in &params {
    ///             println!("{} = {}", name, value);
    ///         }
    ///     }
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn load_system(&self) -> Result<SystemLoadResult> {
        /// 系统配置目录列表（按优先级顺序）
        /// 注意：这个顺序与 procps-ng 的实际行为一致
        const SYSTEM_CONF_DIRS: &[&str] = &[
            "/usr/lib/sysctl.d",
            "/lib/sysctl.d",
            "/usr/local/lib/sysctl.d",
            "/etc/sysctl.d",
            "/run/sysctl.d",
        ];

        /// 默认配置文件
        const DEFAULT_CONF_FILE: &str = "/etc/sysctl.conf";

        let mut loaded_files = Vec::new();
        let mut all_params = Vec::new();
        let mut seen_files = std::collections::HashSet::new();

        // 从各个目录加载 *.conf 文件
        for dir in SYSTEM_CONF_DIRS {
            let dir_path = Path::new(dir);

            // 跳过符号链接目录以避免重复加载
            // 例如 /lib/sysctl.d 可能是指向 /usr/lib/sysctl.d 的符号链接
            if dir_path.is_symlink() {
                continue;
            }

            if let Some(conf_files) = self.list_conf_files(dir_path) {
                for conf_file in conf_files {
                    // 使用规范化路径来检测重复文件
                    let canonical_path = match conf_file.canonicalize() {
                        Ok(p) => p,
                        Err(_) => conf_file.clone(),
                    };

                    // 跳过已经加载过的文件（通过符号链接）
                    if !seen_files.insert(canonical_path) {
                        continue;
                    }

                    if let Ok(params) = self.load_file(&conf_file) {
                        loaded_files.push(conf_file);
                        all_params.extend(params);
                    }
                    // 加载失败的文件静默跳过
                }
            }
        }

        // 最后加载 /etc/sysctl.conf
        let default_conf = Path::new(DEFAULT_CONF_FILE);
        if default_conf.exists() {
            if let Ok(params) = self.load_file(default_conf) {
                loaded_files.push(default_conf.to_path_buf());
                all_params.extend(params);
            }
        }

        Ok((loaded_files, all_params))
    }

    /// 列出目录中的 *.conf 文件
    ///
    /// 返回目录中所有以 .conf 结尾的文件，按文件名字母顺序排序。
    /// 如果目录不存在或无法读取，返回 None。
    ///
    /// # 参数
    ///
    /// * `dir` - 要扫描的目录路径
    ///
    /// # 返回
    ///
    /// 如果目录存在且可读，返回 Some(Vec<PathBuf>)；否则返回 None。
    fn list_conf_files(&self, dir: &Path) -> Option<Vec<PathBuf>> {
        let entries = fs::read_dir(dir).ok()?;

        let mut conf_files: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_file() && path.extension().map(|ext| ext == "conf").unwrap_or(false)
            })
            .collect();

        // 按文件名排序
        conf_files.sort_by(|a, b| {
            a.file_name()
                .unwrap_or_default()
                .cmp(b.file_name().unwrap_or_default())
        });

        Some(conf_files)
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
        // 保留尾部空行（与原生 sysctl 行为一致）
        assert_eq!(param.value, "5.15.0\n");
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

        let multiline = params
            .iter()
            .find(|p| p.name == "kernel.multiline")
            .unwrap();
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

    // ==================== load_file() 测试 ====================

    /// 创建临时配置文件
    fn create_config_file(temp_dir: &TempDir, filename: &str, content: &str) -> PathBuf {
        let file_path = temp_dir.path().join(filename);
        let mut file = File::create(&file_path).expect("Failed to create config file");
        write!(file, "{}", content).expect("Failed to write config content");
        file_path
    }

    #[test]
    fn test_load_file_simple() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let config_path =
            create_config_file(&temp_dir, "sysctl.conf", "kernel.hostname = myhost\n");

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].0, "kernel.hostname");
        assert_eq!(params[0].1, "myhost");
    }

    #[test]
    fn test_load_file_multiple_params() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "kernel.hostname = host1\nnet.ipv4.ip_forward = 1\nkernel.ostype = Linux\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 3);
        assert_eq!(
            params[0],
            ("kernel.hostname".to_string(), "host1".to_string())
        );
        assert_eq!(
            params[1],
            ("net.ipv4.ip_forward".to_string(), "1".to_string())
        );
        assert_eq!(
            params[2],
            ("kernel.ostype".to_string(), "Linux".to_string())
        );
    }

    #[test]
    fn test_load_file_hash_comments() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "# This is a comment\nkernel.hostname = myhost\n# Another comment\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].0, "kernel.hostname");
    }

    #[test]
    fn test_load_file_semicolon_comments() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "; This is a semicolon comment\nkernel.hostname = myhost\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].0, "kernel.hostname");
    }

    #[test]
    fn test_load_file_empty_lines() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "\n\nkernel.hostname = myhost\n\n\nnet.ipv4.ip_forward = 1\n\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 2);
    }

    #[test]
    fn test_load_file_no_spaces_around_equals() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "kernel.hostname=myhost\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].0, "kernel.hostname");
        assert_eq!(params[0].1, "myhost");
    }

    #[test]
    fn test_load_file_extra_spaces() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "  kernel.hostname  =  myhost  \n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].0, "kernel.hostname");
        assert_eq!(params[0].1, "myhost");
    }

    #[test]
    fn test_load_file_indented_comment() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "  # Indented comment\nkernel.hostname = myhost\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
    }

    #[test]
    fn test_load_file_dash_prefix() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        // 参数名前的 - 前缀表示忽略该参数的错误
        let content = "-kernel.nonexistent = value\nkernel.hostname = myhost\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 2);
        // - 前缀应该被保留
        assert_eq!(params[0].0, "-kernel.nonexistent");
        assert_eq!(params[0].1, "value");
    }

    #[test]
    fn test_load_file_empty_value() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "kernel.hostname = \n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].0, "kernel.hostname");
        assert_eq!(params[0].1, "");
    }

    #[test]
    fn test_load_file_not_found() {
        let collector = SysctlCollector::new();

        let result = collector.load_file(Path::new("/nonexistent/path/sysctl.conf"));
        assert!(result.is_err());

        let err = result.unwrap_err();
        // CannotOpenFile 错误不是 Parse 错误，它有自己的错误类型
        assert!(err.to_string().contains("cannot open"));
        assert!(err.to_string().contains("No such file or directory"));
    }

    #[test]
    fn test_load_file_empty_file() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let config_path = create_config_file(&temp_dir, "sysctl.conf", "");

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert!(params.is_empty());
    }

    #[test]
    fn test_load_file_only_comments() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = "# Comment 1\n; Comment 2\n# Comment 3\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert!(params.is_empty());
    }

    #[test]
    fn test_load_file_mixed_content() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let content = r#"# sysctl settings
; Another comment style

kernel.hostname = myhost
net.ipv4.ip_forward=1
  # Indented comment
  
-kernel.optional = value
kernel.ostype = Linux
"#;
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 4);
        assert_eq!(
            params[0],
            ("kernel.hostname".to_string(), "myhost".to_string())
        );
        assert_eq!(
            params[1],
            ("net.ipv4.ip_forward".to_string(), "1".to_string())
        );
        assert_eq!(
            params[2],
            ("-kernel.optional".to_string(), "value".to_string())
        );
        assert_eq!(
            params[3],
            ("kernel.ostype".to_string(), "Linux".to_string())
        );
    }

    #[test]
    fn test_load_file_value_with_equals() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        // 值中包含等号
        let content = "kernel.test = value=with=equals\n";
        let config_path = create_config_file(&temp_dir, "sysctl.conf", content);

        let result = collector.load_file(&config_path);
        assert!(result.is_ok());

        let params = result.unwrap();
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].0, "kernel.test");
        assert_eq!(params[0].1, "value=with=equals");
    }

    #[test]
    fn test_load_file_real_sysctl_conf() {
        let collector = SysctlCollector::new();

        // 尝试加载真实的 /etc/sysctl.conf（如果存在）
        let result = collector.load_file(Path::new("/etc/sysctl.conf"));

        // 文件可能存在也可能不存在，但如果存在应该能成功解析
        if let Ok(params) = result {
            // 验证解析结果是有效的
            for (name, _value) in &params {
                // 参数名不应该为空（除非有 - 前缀）
                let check_name = name.strip_prefix('-').unwrap_or(name);
                assert!(!check_name.is_empty());
            }
        }
    }

    // ==================== load_system() 测试 ====================

    #[test]
    fn test_load_system_empty_dirs() {
        // 使用临时目录模拟空的系统目录
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::with_path(temp_dir.path().to_path_buf());

        // load_system 使用硬编码的系统路径，所以这个测试主要验证函数不会崩溃
        let result = collector.load_system();
        assert!(result.is_ok());
    }

    #[test]
    fn test_load_system_real() {
        // 测试真实的系统目录加载
        let collector = SysctlCollector::new();
        let result = collector.load_system();

        // 应该能成功执行
        assert!(result.is_ok());

        let (files, params) = result.unwrap();

        // 在大多数 Linux 系统上，应该至少有一些配置文件
        // 但我们不能假设具体有哪些文件

        // 验证返回的文件路径都是有效的
        for file in &files {
            assert!(file.exists(), "File should exist: {:?}", file);
            assert!(
                file.extension().map(|e| e == "conf").unwrap_or(false)
                    || file.ends_with("sysctl.conf"),
                "File should be a .conf file: {:?}",
                file
            );
        }

        // 验证参数格式正确
        for (name, _value) in &params {
            let check_name = name.strip_prefix('-').unwrap_or(name);
            assert!(!check_name.is_empty(), "Parameter name should not be empty");
        }
    }

    #[test]
    fn test_load_system_files_sorted() {
        // 测试文件是否按正确顺序加载
        let collector = SysctlCollector::new();
        let result = collector.load_system();
        assert!(result.is_ok());

        let (files, _) = result.unwrap();

        // 验证同一目录内的文件按文件名排序
        let mut prev_dir: Option<&Path> = None;
        let mut prev_filename: Option<&std::ffi::OsStr> = None;

        for file in &files {
            let dir = file.parent();
            let filename = file.file_name();

            if prev_dir == dir {
                // 同一目录内，文件名应该按字母顺序
                if let (Some(prev), Some(curr)) = (prev_filename, filename) {
                    assert!(
                        prev <= curr,
                        "Files in same directory should be sorted: {:?} > {:?}",
                        prev,
                        curr
                    );
                }
            }

            prev_dir = dir;
            prev_filename = filename;
        }
    }

    #[test]
    fn test_list_conf_files_empty_dir() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        let result = collector.list_conf_files(temp_dir.path());
        assert!(result.is_some());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_list_conf_files_nonexistent_dir() {
        let collector = SysctlCollector::new();

        let result = collector.list_conf_files(Path::new("/nonexistent/directory"));
        assert!(result.is_none());
    }

    #[test]
    fn test_list_conf_files_with_conf_files() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        // 创建一些 .conf 文件
        create_config_file(&temp_dir, "10-first.conf", "kernel.test = 1\n");
        create_config_file(&temp_dir, "50-second.conf", "kernel.test = 2\n");
        create_config_file(&temp_dir, "99-third.conf", "kernel.test = 3\n");

        let result = collector.list_conf_files(temp_dir.path());
        assert!(result.is_some());

        let files = result.unwrap();
        assert_eq!(files.len(), 3);

        // 验证按文件名排序
        assert!(files[0].ends_with("10-first.conf"));
        assert!(files[1].ends_with("50-second.conf"));
        assert!(files[2].ends_with("99-third.conf"));
    }

    #[test]
    fn test_list_conf_files_filters_non_conf() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        // 创建混合文件
        create_config_file(&temp_dir, "10-valid.conf", "kernel.test = 1\n");
        create_config_file(&temp_dir, "README", "This is a readme\n");
        create_config_file(&temp_dir, "backup.conf.bak", "kernel.test = 2\n");
        create_config_file(&temp_dir, "20-also-valid.conf", "kernel.test = 3\n");

        let result = collector.list_conf_files(temp_dir.path());
        assert!(result.is_some());

        let files = result.unwrap();
        assert_eq!(files.len(), 2);

        // 只有 .conf 文件
        assert!(files[0].ends_with("10-valid.conf"));
        assert!(files[1].ends_with("20-also-valid.conf"));
    }

    #[test]
    fn test_list_conf_files_ignores_directories() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let collector = SysctlCollector::new();

        // 创建文件和子目录
        create_config_file(&temp_dir, "10-valid.conf", "kernel.test = 1\n");
        fs::create_dir_all(temp_dir.path().join("subdir.conf")).expect("Failed to create subdir");

        let result = collector.list_conf_files(temp_dir.path());
        assert!(result.is_some());

        let files = result.unwrap();
        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("10-valid.conf"));
    }
}
