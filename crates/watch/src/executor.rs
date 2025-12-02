//! 命令执行器
//!
//! 本模块负责异步执行命令并捕获输出。
//! 支持两种执行模式：
//! - Shell 模式：通过 sh -c 执行命令
//! - Direct 模式：直接执行命令（--exec 选项）

/// 命令执行器
///
/// 负责执行命令并捕获输出。根据配置选择使用 shell 或直接执行。
pub struct CommandExecutor {
    /// 是否使用 exec 模式（直接执行，不通过 shell）
    use_exec: bool,
}

impl CommandExecutor {
    /// 创建一个新的命令执行器
    ///
    /// # 参数
    /// - `use_exec`: 如果为 true，直接执行命令；如果为 false，通过 sh -c 执行
    ///
    /// # 示例
    /// ```
    /// # use watch::executor::CommandExecutor;
    /// let executor = CommandExecutor::new(false); // 使用 shell 模式
    /// let executor_direct = CommandExecutor::new(true); // 使用 direct 模式
    /// ```
    pub fn new(use_exec: bool) -> Self {
        Self { use_exec }
    }
}
