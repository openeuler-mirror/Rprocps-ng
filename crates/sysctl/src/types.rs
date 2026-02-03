//! sysctl 核心类型定义
//!
//! 本模块定义了 sysctl 命令使用的核心类型，包括操作类型、输出模式和配置结构。

use std::path::{Path, PathBuf};

/// 默认的 /proc/sys 路径
pub const DEFAULT_PROC_SYS_PATH: &str = "/proc/sys";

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
    /// 包含要写入的参数名和值的列表（元组格式）
    Write(Vec<(String, String)>),

    /// 从配置文件加载参数
    ///
    /// 包含配置文件路径列表，空列表表示使用默认路径 `/etc/sysctl.conf`
    LoadFile(Vec<String>),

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

/// 内核参数结构
///
/// 表示一个内核参数，包含参数名和值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SysctlParameter {
    /// 参数名（使用点号分隔，如 kernel.hostname）
    pub key: String,
    /// 参数值
    pub value: String,
    /// 是否已弃用
    pub deprecated: bool,
}

/// 配置文件条目
///
/// 表示配置文件中的一行内容。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigEntry {
    /// 参数设置
    ///
    /// 格式为 "parameter = value" 或 "parameter=value"
    Setting { key: String, value: String },

    /// 注释行
    ///
    /// 以 # 或 ; 开头的行
    Comment(String),

    /// 空行
    Empty,
}

/// 内核参数结构（带路径信息）
///
/// 这个版本包含文件系统路径信息，用于内部实现。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SysctlParam {
    /// 参数名（使用点号分隔，如 kernel.hostname）
    pub name: String,
    /// 参数值
    pub value: String,
    /// 对应的 /proc/sys 文件路径
    pub path: PathBuf,
}

impl SysctlParameter {
    /// 创建一个新的 SysctlParameter 实例
    pub fn new(key: impl Into<String>, value: impl Into<String>, deprecated: bool) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
            deprecated,
        }
    }
}

impl SysctlParam {
    /// 创建一个新的 SysctlParam 实例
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
    pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
        Self::from_path_with_root(path, Path::new(DEFAULT_PROC_SYS_PATH))
    }

    /// 从路径创建 SysctlParam，使用自定义的 proc_sys 根路径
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
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// 将参数名转换为 /proc/sys 路径
    pub fn name_to_path(name: &str) -> PathBuf {
        Self::name_to_path_with_root(name, Path::new(DEFAULT_PROC_SYS_PATH))
    }

    /// 将参数名转换为路径，使用自定义的 proc_sys 根路径
    ///
    /// 注意：在转换为路径时，会去除前导斜杠（避免双斜杠），
    /// 但保留尾随斜杠（与原生 sysctl 行为一致）。
    pub fn name_to_path_with_root(name: &str, proc_sys_root: &Path) -> PathBuf {
        // 将点号替换为斜杠
        let relative_path = name.replace('.', "/");
        // 只去除前导斜杠，保留尾随斜杠
        let trimmed_path = relative_path.trim_start_matches('/');
        proc_sys_root.join(trimmed_path)
    }

    /// 将 /proc/sys 相对路径转换为参数名
    pub fn path_to_name(path: &Path) -> String {
        path.to_string_lossy().replace(['/', '\\'], ".")
    }

    /// 规范化参数名
    ///
    /// 将斜杠替换为点号，但保留前导和尾随的点号。
    /// 这与原生 sysctl 的行为一致：参数名在显示时保持原样。
    pub fn normalize_name(name: &str) -> String {
        name.replace('/', ".")
    }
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
