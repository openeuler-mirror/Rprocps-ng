//! 命令执行器
//!
//! 本模块负责异步执行命令并捕获输出。
//! 支持两种执行模式：
//! - Shell 模式：通过 sh -c 执行命令
//! - Direct 模式：直接执行命令（--exec 选项）

use crate::types::{CommandOutput, WatchError};
use std::time::Instant;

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
    /// 使用 `sh -c` 执行命令字符串。这允许使用 shell 特性如管道、重定向等。
    ///
    /// # 参数
    /// - `command`: 要执行的命令及其参数
    ///
    /// # 返回值
    /// - `Ok(CommandOutput)`: 命令执行成功，返回输出结果
    /// - `Err(WatchError)`: 命令执行失败，返回错误信息
    ///
    /// # 实现细节
    /// - 将命令数组连接成单个字符串
    /// - 使用 `sh -c` 执行命令字符串
    /// - 捕获 stdout、stderr 和退出码
    /// - 记录执行完成的时间戳
    async fn execute_with_shell(&self, command: &[String]) -> Result<CommandOutput, WatchError> {
        // 将命令数组连接成单个字符串
        let cmd_str = command.join(" ");

        // 使用 sh -c 执行命令
        let output = tokio::process::Command::new("sh")
            .arg("-c")
            .arg(&cmd_str)
            .output()
            .await
            .map_err(|e| {
                WatchError::ExecuteError(format!("Failed to execute command '{}': {}", cmd_str, e))
            })?;

        // 记录执行完成的时间戳
        let timestamp = Instant::now();

        // 将输出转换为 UTF-8 字符串
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        // 获取退出码
        let exit_code = output.status.code().unwrap_or(-1);

        // 构建 CommandOutput
        Ok(CommandOutput {
            stdout,
            stderr,
            exit_code,
            timestamp,
        })
    }

    /// 直接执行命令
    ///
    /// 不通过 shell，直接执行命令。这种方式不支持 shell 特性（如管道、重定向），
    /// 但更安全，因为不会进行 shell 解释。
    ///
    /// # 参数
    /// - `command`: 要执行的命令及其参数，第一个元素是命令名，其余是参数
    ///
    /// # 返回值
    /// - `Ok(CommandOutput)`: 命令执行成功，返回输出结果
    /// - `Err(WatchError)`: 命令执行失败，返回错误信息
    ///
    /// # 实现细节
    /// - 验证命令不为空
    /// - 使用第一个元素作为命令名
    /// - 其余元素作为参数传递
    /// - 捕获 stdout、stderr 和退出码
    /// - 记录执行完成的时间戳
    async fn execute_direct(&self, command: &[String]) -> Result<CommandOutput, WatchError> {
        // 验证命令不为空
        if command.is_empty() {
            return Err(WatchError::ConfigError("Command cannot be empty".to_string()));
        }

        // 使用第一个元素作为命令名，其余作为参数
        let output = tokio::process::Command::new(&command[0])
            .args(&command[1..])
            .output()
            .await
            .map_err(|e| {
                WatchError::ExecuteError(format!(
                    "Failed to execute command '{}': {}",
                    command[0], e
                ))
            })?;

        // 记录执行完成的时间戳
        let timestamp = Instant::now();

        // 将输出转换为 UTF-8 字符串
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        // 获取退出码
        let exit_code = output.status.code().unwrap_or(-1);

        // 构建 CommandOutput
        Ok(CommandOutput {
            stdout,
            stderr,
            exit_code,
            timestamp,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_execute_with_shell_simple_command() {
        let executor = CommandExecutor::new(false);
        let command = vec!["echo".to_string(), "hello".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout.trim(), "hello");
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_with_shell_with_pipe() {
        let executor = CommandExecutor::new(false);
        let command = vec![
            "echo".to_string(),
            "hello".to_string(),
            "|".to_string(),
            "wc".to_string(),
            "-c".to_string(),
        ];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        // "hello\n" 是 6 个字符
        assert_eq!(output.stdout.trim(), "6");
        assert_eq!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_with_shell_non_zero_exit() {
        let executor = CommandExecutor::new(false);
        let command = vec!["false".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_ne!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_with_shell_stderr() {
        let executor = CommandExecutor::new(false);
        // 直接使用 echo 重定向到 stderr
        let command = vec!["echo".to_string(), "error".to_string(), ">&2".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout, "");
        assert_eq!(output.stderr.trim(), "error");
        assert_eq!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_with_shell_invalid_command() {
        let executor = CommandExecutor::new(false);
        let command = vec!["nonexistent_command_12345".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok()); // 命令执行成功，但退出码非零

        let output = result.unwrap();
        assert_ne!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_with_shell_timestamp() {
        let executor = CommandExecutor::new(false);
        let command = vec!["echo".to_string(), "test".to_string()];

        let before = Instant::now();
        let result = executor.execute(&command).await;
        let after = Instant::now();

        assert!(result.is_ok());
        let output = result.unwrap();

        // 时间戳应该在执行前后之间
        assert!(output.timestamp >= before);
        assert!(output.timestamp <= after);
    }

    #[tokio::test]
    async fn test_execute_with_shell_empty_output() {
        let executor = CommandExecutor::new(false);
        let command = vec!["true".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout, "");
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_with_shell_multiline_output() {
        let executor = CommandExecutor::new(false);
        // 使用 printf 命令，通过 shell 执行时会正确解释转义字符
        let command = vec!["printf".to_string(), "'line1\\nline2\\nline3'".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout, "line1\nline2\nline3");
        assert_eq!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_direct_simple_command() {
        let executor = CommandExecutor::new(true);
        let command = vec!["echo".to_string(), "hello".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout.trim(), "hello");
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_direct_with_args() {
        let executor = CommandExecutor::new(true);
        let command = vec!["printf".to_string(), "test%s".to_string(), "123".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout, "test123");
        assert_eq!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_direct_empty_command() {
        let executor = CommandExecutor::new(true);
        let command: Vec<String> = vec![];

        let result = executor.execute(&command).await;
        assert!(result.is_err());

        match result.unwrap_err() {
            WatchError::ConfigError(msg) => {
                assert!(msg.contains("empty"));
            }
            _ => panic!("Expected ConfigError"),
        }
    }

    #[tokio::test]
    async fn test_execute_direct_non_zero_exit() {
        let executor = CommandExecutor::new(true);
        let command = vec!["false".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_ne!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_direct_invalid_command() {
        let executor = CommandExecutor::new(true);
        let command = vec!["nonexistent_command_xyz_12345".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_err());

        match result.unwrap_err() {
            WatchError::ExecuteError(msg) => {
                assert!(msg.contains("Failed to execute"));
            }
            _ => panic!("Expected ExecuteError"),
        }
    }

    #[tokio::test]
    async fn test_execute_direct_no_shell_features() {
        let executor = CommandExecutor::new(true);
        // 管道在 direct 模式下不会被解释，会被当作参数
        let command = vec!["echo".to_string(), "hello".to_string(), "|".to_string(), "wc".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        // 在 direct 模式下，| 和 wc 会被当作 echo 的参数
        assert!(output.stdout.contains("hello"));
        assert!(output.stdout.contains("|"));
        assert!(output.stdout.contains("wc"));
        assert_eq!(output.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_direct_timestamp() {
        let executor = CommandExecutor::new(true);
        let command = vec!["echo".to_string(), "test".to_string()];

        let before = Instant::now();
        let result = executor.execute(&command).await;
        let after = Instant::now();

        assert!(result.is_ok());
        let output = result.unwrap();

        // 时间戳应该在执行前后之间
        assert!(output.timestamp >= before);
        assert!(output.timestamp <= after);
    }

    #[tokio::test]
    async fn test_execute_direct_stderr() {
        let executor = CommandExecutor::new(true);
        // 使用 sh -c 来输出到 stderr（因为 direct 模式下需要一个能输出到 stderr 的命令）
        let command = vec!["sh".to_string(), "-c".to_string(), "echo error >&2".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout, "");
        assert_eq!(output.stderr.trim(), "error");
        assert_eq!(output.exit_code, 0);
    }
}
