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
}
