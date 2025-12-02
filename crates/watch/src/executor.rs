//! 命令执行器
//!
//! 本模块负责异步执行命令并捕获输出。
//! 支持两种执行模式：
//! - Shell 模式：通过 sh -c 执行命令
//! - Direct 模式：直接执行命令（--exec 选项）

use crate::types::{CommandOutput, WatchError};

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

    /// 执行命令并返回输出
    ///
    /// 根据 `use_exec` 配置选择执行方式：
    /// - 如果 `use_exec` 为 true，直接执行命令
    /// - 如果 `use_exec` 为 false，通过 sh -c 执行命令
    ///
    /// # 参数
    /// - `command`: 要执行的命令及其参数
    ///
    /// # 返回值
    /// - `Ok(CommandOutput)`: 命令执行成功，返回输出结果
    /// - `Err(WatchError)`: 命令执行失败，返回错误信息
    ///
    /// # 示例
    /// ```no_run
    /// # use watch::executor::CommandExecutor;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let executor = CommandExecutor::new(false);
    /// let command = vec!["echo".to_string(), "hello".to_string()];
    /// let output = executor.execute(&command).await?;
    /// println!("Output: {}", output.stdout);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn execute(&self, command: &[String]) -> Result<CommandOutput, WatchError> {
        if self.use_exec {
            self.execute_direct(command).await
        } else {
            self.execute_with_shell(command).await
        }
    }

    /// 通过 shell 执行命令
    ///
    /// 使用 `sh -c` 执行命令字符串。
    async fn execute_with_shell(&self, _command: &[String]) -> Result<CommandOutput, WatchError> {
        // 将在 Task 2.3 中实现
        todo!("execute_with_shell not yet implemented")
    }

    /// 直接执行命令
    ///
    /// 不通过 shell，直接执行命令。
    async fn execute_direct(&self, _command: &[String]) -> Result<CommandOutput, WatchError> {
        // 将在 Task 2.4 中实现
        todo!("execute_direct not yet implemented")
    }
}
