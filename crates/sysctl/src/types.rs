//! sysctl 核心类型定义
//!
//! 本模块定义了 sysctl 命令使用的核心类型，包括操作类型、输出模式和配置结构。

use std::path::{Path, PathBuf};

/// 默认的 /proc/sys 路径
pub const DEFAULT_PROC_SYS_PATH: &str = "/proc/sys";

/// 内核参数结构
///
/// 表示一个内核参数，包含参数名、值和对应的文件系统路径。
///
/// # 示例
///
/// ```rust
/// use sysctl::types::SysctlParam;
/// use std::path::PathBuf;
///
/// // 从参数名创建
/// let param = SysctlParam::from_name("kernel.hostname");
/// assert_eq!(param.name, "kernel.hostname");
/// assert_eq!(param.path, PathBuf::from("/proc/sys/kernel/hostname"));
///
/// // 从路径创建
/// let param = SysctlParam::from_path("/proc/sys/kernel/hostname").unwrap();
/// assert_eq!(param.name, "kernel.hostname");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SysctlParam {
    /// 参数名（使用点号分隔，如 kernel.hostname）
    pub name: String,
    /// 参数值
    pub value: String,
    /// 对应的 /proc/sys 文件路径
    pub path: PathBuf,
}

impl SysctlParam {
    /// 创建一个新的 SysctlParam 实例
    ///
    /// # 参数
    ///
    /// * `name` - 参数名（点号分隔格式）
    /// * `value` - 参数值
    /// * `path` - 对应的文件路径
    pub fn new(
        name: impl Into<String>,
        value: impl Into<String>,
        path: impl Into<PathBuf>,
    ) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            path: path.into(),
        }
    }

    /// 从参数名创建 SysctlParam（值为空）
    ///
    /// 自动将参数名转换为对应的 /proc/sys 路径。
    /// 支持点号分隔（kernel.hostname）和斜杠分隔（kernel/hostname）两种格式。
    ///
    /// # 参数
    ///
    /// * `name` - 参数名
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::types::SysctlParam;
    ///
    /// let param = SysctlParam::from_name("kernel.hostname");
    /// assert_eq!(param.name, "kernel.hostname");
    /// ```
    pub fn from_name(name: &str) -> Self {
        let normalized_name = Self::normalize_name(name);
        let path = Self::name_to_path(&normalized_name);
        Self {
            name: normalized_name,
            value: String::new(),
            path,
        }
    }

    /// 从参数名创建 SysctlParam，使用自定义的 proc_sys 根路径
    ///
    /// # 参数
    ///
    /// * `name` - 参数名
    /// * `proc_sys_root` - /proc/sys 根路径
    pub fn from_name_with_root(name: &str, proc_sys_root: &Path) -> Self {
        let normalized_name = Self::normalize_name(name);
        let path = Self::name_to_path_with_root(&normalized_name, proc_sys_root);
        Self {
            name: normalized_name,
            value: String::new(),
            path,
        }
    }

    /// 从 /proc/sys 路径创建 SysctlParam
    ///
    /// 从文件路径解析出参数名。路径必须以 /proc/sys 开头。
    ///
    /// # 参数
    ///
    /// * `path` - /proc/sys 下的文件路径
    ///
    /// # 返回
    ///
    /// 如果路径有效，返回 Some(SysctlParam)；否则返回 None。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::types::SysctlParam;
    ///
    /// let param = SysctlParam::from_path("/proc/sys/kernel/hostname").unwrap();
    /// assert_eq!(param.name, "kernel.hostname");
    /// ```
    pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
        Self::from_path_with_root(path, Path::new(DEFAULT_PROC_SYS_PATH))
    }

    /// 从路径创建 SysctlParam，使用自定义的 proc_sys 根路径
    ///
    /// # 参数
    ///
    /// * `path` - 文件路径
    /// * `proc_sys_root` - /proc/sys 根路径
    ///
    /// # 返回
    ///
    /// 如果路径有效且在 proc_sys_root 下，返回 Some(SysctlParam)；否则返回 None。
    pub fn from_path_with_root(path: impl AsRef<Path>, proc_sys_root: &Path) -> Option<Self> {
        let path = path.as_ref();
        let relative = path.strip_prefix(proc_sys_root).ok()?;
        let name = Self::path_to_name(relative);

        if name.is_empty() {
            return None;
        }

        Some(Self {
            name,
            value: String::new(),
            path: path.to_path_buf(),
        })
    }

    /// 设置参数值
    ///
    /// # 参数
    ///
    /// * `value` - 新的参数值
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// 将参数名转换为 /proc/sys 路径
    ///
    /// 将点号分隔的参数名转换为对应的文件系统路径。
    ///
    /// # 参数
    ///
    /// * `name` - 参数名（点号分隔格式）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::types::SysctlParam;
    /// use std::path::PathBuf;
    ///
    /// let path = SysctlParam::name_to_path("kernel.hostname");
    /// assert_eq!(path, PathBuf::from("/proc/sys/kernel/hostname"));
    /// ```
    pub fn name_to_path(name: &str) -> PathBuf {
        Self::name_to_path_with_root(name, Path::new(DEFAULT_PROC_SYS_PATH))
    }

    /// 将参数名转换为路径，使用自定义的 proc_sys 根路径
    pub fn name_to_path_with_root(name: &str, proc_sys_root: &Path) -> PathBuf {
        let relative_path = name.replace('.', "/");
        proc_sys_root.join(relative_path)
    }

    /// 将 /proc/sys 相对路径转换为参数名
    ///
    /// 将文件系统路径转换为点号分隔的参数名。
    ///
    /// # 参数
    ///
    /// * `path` - 相对于 /proc/sys 的路径
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::types::SysctlParam;
    /// use std::path::Path;
    ///
    /// let name = SysctlParam::path_to_name(Path::new("kernel/hostname"));
    /// assert_eq!(name, "kernel.hostname");
    /// ```
    pub fn path_to_name(path: &Path) -> String {
        path.to_string_lossy().replace(['/', '\\'], ".") // 兼容 Windows 路径分隔符（虽然不太可能用到）
    }

    /// 规范化参数名
    ///
    /// 将斜杠分隔的参数名转换为点号分隔格式。
    ///
    /// # 参数
    ///
    /// * `name` - 参数名（可能是点号或斜杠分隔）
    ///
    /// # 示例
    ///
    /// ```rust
    /// use sysctl::types::SysctlParam;
    ///
    /// assert_eq!(SysctlParam::normalize_name("kernel/hostname"), "kernel.hostname");
    /// assert_eq!(SysctlParam::normalize_name("kernel.hostname"), "kernel.hostname");
    /// ```
    pub fn normalize_name(name: &str) -> String {
        name.replace('/', ".")
    }
}

/// sysctl 操作类型
///
/// 定义了 sysctl 命令支持的所有操作类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    /// 显示所有内核参数
    ///
    /// 对应 `-a`, `-A`, `-X` 选项
    DisplayAll,

    /// 读取指定的内核参数
    ///
    /// 包含要读取的参数名列表
    Read(Vec<String>),

    /// 写入内核参数
    ///
    /// 包含要写入的参数名和值的列表
    Write(Vec<(String, String)>),

    /// 从配置文件加载参数
    ///
    /// 包含配置文件路径，None 表示使用默认路径 `/etc/sysctl.conf`
    LoadFile(Option<String>),

    /// 从系统目录加载所有配置
    ///
    /// 对应 `--system` 选项，从多个系统目录加载配置
    LoadSystem,
}

/// 输出模式
///
/// 定义了 sysctl 命令的输出格式选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputMode {
    /// 标准输出模式
    ///
    /// 输出格式为 `name = value`
    #[default]
    Standard,

    /// 仅输出参数名
    ///
    /// 对应 `-N`, `--names` 选项
    NamesOnly,

    /// 仅输出参数值
    ///
    /// 对应 `-n`, `--values` 选项
    ValuesOnly,

    /// 二进制输出模式
    ///
    /// 输出值时不添加换行符，对应 `-b`, `--binary` 选项
    Binary,
}

impl OutputMode {
    /// 检查是否为标准输出模式
    pub fn is_standard(&self) -> bool {
        matches!(self, OutputMode::Standard)
    }

    /// 检查是否为仅名称模式
    pub fn is_names_only(&self) -> bool {
        matches!(self, OutputMode::NamesOnly)
    }

    /// 检查是否为仅值模式
    pub fn is_values_only(&self) -> bool {
        matches!(self, OutputMode::ValuesOnly)
    }

    /// 检查是否为二进制模式
    pub fn is_binary(&self) -> bool {
        matches!(self, OutputMode::Binary)
    }
}

impl Operation {
    /// 检查是否为显示所有参数操作
    pub fn is_display_all(&self) -> bool {
        matches!(self, Operation::DisplayAll)
    }

    /// 检查是否为读取操作
    pub fn is_read(&self) -> bool {
        matches!(self, Operation::Read(_))
    }

    /// 检查是否为写入操作
    pub fn is_write(&self) -> bool {
        matches!(self, Operation::Write(_))
    }

    /// 检查是否为加载文件操作
    pub fn is_load_file(&self) -> bool {
        matches!(self, Operation::LoadFile(_))
    }

    /// 检查是否为加载系统配置操作
    pub fn is_load_system(&self) -> bool {
        matches!(self, Operation::LoadSystem)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operation_display_all() {
        let op = Operation::DisplayAll;
        assert!(op.is_display_all());
        assert!(!op.is_read());
        assert!(!op.is_write());
        assert!(!op.is_load_file());
        assert!(!op.is_load_system());
    }

    #[test]
    fn test_operation_read() {
        let op = Operation::Read(vec!["kernel.hostname".to_string()]);
        assert!(!op.is_display_all());
        assert!(op.is_read());
        assert!(!op.is_write());
    }

    #[test]
    fn test_operation_write() {
        let op = Operation::Write(vec![("kernel.hostname".to_string(), "myhost".to_string())]);
        assert!(!op.is_display_all());
        assert!(!op.is_read());
        assert!(op.is_write());
    }

    #[test]
    fn test_operation_load_file() {
        let op = Operation::LoadFile(Some("/etc/sysctl.conf".to_string()));
        assert!(op.is_load_file());

        let op_default = Operation::LoadFile(None);
        assert!(op_default.is_load_file());
    }

    #[test]
    fn test_operation_load_system() {
        let op = Operation::LoadSystem;
        assert!(op.is_load_system());
    }

    #[test]
    fn test_operation_clone() {
        let op = Operation::Read(vec!["test".to_string()]);
        let cloned = op.clone();
        assert_eq!(op, cloned);
    }

    #[test]
    fn test_operation_equality() {
        let op1 = Operation::DisplayAll;
        let op2 = Operation::DisplayAll;
        assert_eq!(op1, op2);

        let op3 = Operation::Read(vec!["a".to_string()]);
        let op4 = Operation::Read(vec!["a".to_string()]);
        assert_eq!(op3, op4);

        let op5 = Operation::Read(vec!["a".to_string()]);
        let op6 = Operation::Read(vec!["b".to_string()]);
        assert_ne!(op5, op6);
    }

    #[test]
    fn test_operation_debug() {
        let op = Operation::DisplayAll;
        let debug_str = format!("{:?}", op);
        assert!(debug_str.contains("DisplayAll"));
    }

    // ==================== OutputMode 测试 ====================

    #[test]
    fn test_output_mode_default() {
        let mode = OutputMode::default();
        assert_eq!(mode, OutputMode::Standard);
        assert!(mode.is_standard());
    }

    #[test]
    fn test_output_mode_standard() {
        let mode = OutputMode::Standard;
        assert!(mode.is_standard());
        assert!(!mode.is_names_only());
        assert!(!mode.is_values_only());
        assert!(!mode.is_binary());
    }

    #[test]
    fn test_output_mode_names_only() {
        let mode = OutputMode::NamesOnly;
        assert!(!mode.is_standard());
        assert!(mode.is_names_only());
        assert!(!mode.is_values_only());
        assert!(!mode.is_binary());
    }

    #[test]
    fn test_output_mode_values_only() {
        let mode = OutputMode::ValuesOnly;
        assert!(!mode.is_standard());
        assert!(!mode.is_names_only());
        assert!(mode.is_values_only());
        assert!(!mode.is_binary());
    }

    #[test]
    fn test_output_mode_binary() {
        let mode = OutputMode::Binary;
        assert!(!mode.is_standard());
        assert!(!mode.is_names_only());
        assert!(!mode.is_values_only());
        assert!(mode.is_binary());
    }

    #[test]
    fn test_output_mode_clone() {
        let mode = OutputMode::NamesOnly;
        let cloned = mode; // Copy trait
        assert_eq!(mode, cloned);
    }

    #[test]
    fn test_output_mode_copy() {
        let mode = OutputMode::Standard;
        let copied = mode;
        assert_eq!(mode, copied);
        // 验证 Copy trait - 原值仍然可用
        assert!(mode.is_standard());
        assert!(copied.is_standard());
    }

    #[test]
    fn test_output_mode_equality() {
        assert_eq!(OutputMode::Standard, OutputMode::Standard);
        assert_eq!(OutputMode::NamesOnly, OutputMode::NamesOnly);
        assert_ne!(OutputMode::Standard, OutputMode::NamesOnly);
        assert_ne!(OutputMode::ValuesOnly, OutputMode::Binary);
    }

    #[test]
    fn test_output_mode_debug() {
        let mode = OutputMode::Binary;
        let debug_str = format!("{:?}", mode);
        assert!(debug_str.contains("Binary"));
    }

    // ==================== SysctlParam 测试 ====================

    #[test]
    fn test_sysctl_param_new() {
        let param = SysctlParam::new(
            "kernel.hostname",
            "myhost",
            PathBuf::from("/proc/sys/kernel/hostname"),
        );
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(param.value, "myhost");
        assert_eq!(param.path, PathBuf::from("/proc/sys/kernel/hostname"));
    }

    #[test]
    fn test_sysctl_param_from_name_dot_separated() {
        let param = SysctlParam::from_name("kernel.hostname");
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(param.value, "");
        assert_eq!(param.path, PathBuf::from("/proc/sys/kernel/hostname"));
    }

    #[test]
    fn test_sysctl_param_from_name_slash_separated() {
        let param = SysctlParam::from_name("kernel/hostname");
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(param.value, "");
        assert_eq!(param.path, PathBuf::from("/proc/sys/kernel/hostname"));
    }

    #[test]
    fn test_sysctl_param_from_name_nested() {
        let param = SysctlParam::from_name("net.ipv4.ip_forward");
        assert_eq!(param.name, "net.ipv4.ip_forward");
        assert_eq!(param.path, PathBuf::from("/proc/sys/net/ipv4/ip_forward"));
    }

    #[test]
    fn test_sysctl_param_from_name_with_root() {
        let root = PathBuf::from("/tmp/test_proc_sys");
        let param = SysctlParam::from_name_with_root("kernel.hostname", &root);
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(
            param.path,
            PathBuf::from("/tmp/test_proc_sys/kernel/hostname")
        );
    }

    #[test]
    fn test_sysctl_param_from_path() {
        let param = SysctlParam::from_path("/proc/sys/kernel/hostname").unwrap();
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(param.value, "");
        assert_eq!(param.path, PathBuf::from("/proc/sys/kernel/hostname"));
    }

    #[test]
    fn test_sysctl_param_from_path_nested() {
        let param = SysctlParam::from_path("/proc/sys/net/ipv4/ip_forward").unwrap();
        assert_eq!(param.name, "net.ipv4.ip_forward");
        assert_eq!(param.path, PathBuf::from("/proc/sys/net/ipv4/ip_forward"));
    }

    #[test]
    fn test_sysctl_param_from_path_invalid() {
        // 路径不以 /proc/sys 开头
        let result = SysctlParam::from_path("/etc/sysctl.conf");
        assert!(result.is_none());
    }

    #[test]
    fn test_sysctl_param_from_path_root_only() {
        // 只有根路径，没有参数名
        let result = SysctlParam::from_path("/proc/sys");
        assert!(result.is_none());
    }

    #[test]
    fn test_sysctl_param_from_path_with_root() {
        let root = Path::new("/tmp/test_proc_sys");
        let param =
            SysctlParam::from_path_with_root("/tmp/test_proc_sys/kernel/hostname", root).unwrap();
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(
            param.path,
            PathBuf::from("/tmp/test_proc_sys/kernel/hostname")
        );
    }

    #[test]
    fn test_sysctl_param_with_value() {
        let param = SysctlParam::from_name("kernel.hostname").with_value("myhost");
        assert_eq!(param.name, "kernel.hostname");
        assert_eq!(param.value, "myhost");
    }

    #[test]
    fn test_sysctl_param_name_to_path() {
        assert_eq!(
            SysctlParam::name_to_path("kernel.hostname"),
            PathBuf::from("/proc/sys/kernel/hostname")
        );
        assert_eq!(
            SysctlParam::name_to_path("net.ipv4.ip_forward"),
            PathBuf::from("/proc/sys/net/ipv4/ip_forward")
        );
    }

    #[test]
    fn test_sysctl_param_name_to_path_with_root() {
        let root = Path::new("/custom/proc/sys");
        assert_eq!(
            SysctlParam::name_to_path_with_root("kernel.hostname", root),
            PathBuf::from("/custom/proc/sys/kernel/hostname")
        );
    }

    #[test]
    fn test_sysctl_param_path_to_name() {
        assert_eq!(
            SysctlParam::path_to_name(Path::new("kernel/hostname")),
            "kernel.hostname"
        );
        assert_eq!(
            SysctlParam::path_to_name(Path::new("net/ipv4/ip_forward")),
            "net.ipv4.ip_forward"
        );
    }

    #[test]
    fn test_sysctl_param_normalize_name() {
        assert_eq!(
            SysctlParam::normalize_name("kernel/hostname"),
            "kernel.hostname"
        );
        assert_eq!(
            SysctlParam::normalize_name("kernel.hostname"),
            "kernel.hostname"
        );
        assert_eq!(
            SysctlParam::normalize_name("net/ipv4/ip_forward"),
            "net.ipv4.ip_forward"
        );
    }

    #[test]
    fn test_sysctl_param_clone() {
        let param = SysctlParam::new("kernel.hostname", "myhost", "/proc/sys/kernel/hostname");
        let cloned = param.clone();
        assert_eq!(param, cloned);
    }

    #[test]
    fn test_sysctl_param_equality() {
        let param1 = SysctlParam::new("kernel.hostname", "host1", "/proc/sys/kernel/hostname");
        let param2 = SysctlParam::new("kernel.hostname", "host1", "/proc/sys/kernel/hostname");
        let param3 = SysctlParam::new("kernel.hostname", "host2", "/proc/sys/kernel/hostname");

        assert_eq!(param1, param2);
        assert_ne!(param1, param3);
    }

    #[test]
    fn test_sysctl_param_debug() {
        let param = SysctlParam::from_name("kernel.hostname");
        let debug_str = format!("{:?}", param);
        assert!(debug_str.contains("SysctlParam"));
        assert!(debug_str.contains("kernel.hostname"));
    }

    #[test]
    fn test_sysctl_param_roundtrip_name_to_path_to_name() {
        // 测试参数名 -> 路径 -> 参数名的往返一致性
        let original_name = "kernel.hostname";
        let path = SysctlParam::name_to_path(original_name);
        let param = SysctlParam::from_path(&path).unwrap();
        assert_eq!(param.name, original_name);
    }

    #[test]
    fn test_sysctl_param_roundtrip_nested() {
        // 测试嵌套参数的往返一致性
        let original_name = "net.ipv4.conf.all.forwarding";
        let path = SysctlParam::name_to_path(original_name);
        let param = SysctlParam::from_path(&path).unwrap();
        assert_eq!(param.name, original_name);
    }
}
