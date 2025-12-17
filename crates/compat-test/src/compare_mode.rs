//! 对比模式定义
//!
//! 定义兼容性测试框架支持的所有对比模式

/// 对比模式枚举
///
/// 定义六种对比模式，用于不同的测试场景
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompareMode {
    /// 标准输出完全对比
    StdoutExact,
    /// 标准输出过滤动态值对比
    StdoutFiltered,
    /// 标准错误完全对比
    StderrExact,
    /// 标准错误过滤动态值对比
    StderrFiltered,
    /// 退出码对比
    ExitCode,
    /// 交互模式对比
    Interactive,
}

impl std::fmt::Display for CompareMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompareMode::StdoutExact => write!(f, "标准输出完全对比"),
            CompareMode::StdoutFiltered => write!(f, "标准输出过滤对比"),
            CompareMode::StderrExact => write!(f, "标准错误完全对比"),
            CompareMode::StderrFiltered => write!(f, "标准错误过滤对比"),
            CompareMode::ExitCode => write!(f, "退出码对比"),
            CompareMode::Interactive => write!(f, "交互模式对比"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compare_mode_display() {
        assert_eq!(format!("{}", CompareMode::StdoutExact), "标准输出完全对比");
        assert_eq!(
            format!("{}", CompareMode::StdoutFiltered),
            "标准输出过滤对比"
        );
        assert_eq!(format!("{}", CompareMode::StderrExact), "标准错误完全对比");
        assert_eq!(
            format!("{}", CompareMode::StderrFiltered),
            "标准错误过滤对比"
        );
        assert_eq!(format!("{}", CompareMode::ExitCode), "退出码对比");
        assert_eq!(format!("{}", CompareMode::Interactive), "交互模式对比");
    }

    #[test]
    fn test_compare_mode_equality() {
        assert_eq!(CompareMode::StdoutExact, CompareMode::StdoutExact);
        assert_ne!(CompareMode::StdoutExact, CompareMode::StdoutFiltered);
    }
}
