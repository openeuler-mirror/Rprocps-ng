//! sysctl 核心类型定义
//!
//! 本模块定义了 sysctl 命令使用的核心类型，包括操作类型、输出模式和配置结构。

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
        let cloned = mode;  // Copy trait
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
}
