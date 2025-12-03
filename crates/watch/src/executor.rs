//! 命令执行器
//!
//! 本模块负责异步执行命令并捕获输出，是 watch 命令的核心组件之一。
//!
//! # 功能特性
//!
//! - **异步执行**：使用 tokio 异步运行时，不阻塞主线程
//! - **双模式支持**：Shell 模式和 Direct 模式
//! - **完整输出捕获**：同时捕获 stdout、stderr 和退出码
//! - **UTF-8 处理**：自动处理无效 UTF-8 字符
//! - **时间戳记录**：记录命令执行完成的时间
//!
//! # 执行模式
//!
//! ## Shell 模式（默认）
//!
//! 通过 `sh -c` 执行命令，支持 shell 特性：
//! - 管道（`|`）
//! - 重定向（`>`, `<`, `>>`）
//! - 通配符（`*`, `?`）
//! - 环境变量展开（`$VAR`）
//! - 命令替换（`$(command)`）
//!
//! ## Direct 模式（--exec）
//!
//! 直接执行命令，不通过 shell：
//! - 更安全（避免 shell 注入）
//! - 不支持 shell 特性
//! - 参数按字面值传递
//!
//! # 使用示例
//!
//! ## 基本用法
//!
//! ```no_run
//! use watch::executor::CommandExecutor;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! // 创建 shell 模式执行器
//! let executor = CommandExecutor::new(false);
//!
//! // 执行简单命令
//! let command = vec!["echo".to_string(), "Hello, World!".to_string()];
//! let output = executor.execute(&command).await?;
//!
//! println!("Output: {}", output.stdout);
//! println!("Exit code: {}", output.exit_code);
//! # Ok(())
//! # }
//! ```
//!
//! ## Shell 特性示例
//!
//! ```no_run
//! use watch::executor::CommandExecutor;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let executor = CommandExecutor::new(false);
//!
//! // 使用管道
//! let command = vec![
//!     "ps".to_string(),
//!     "aux".to_string(),
//!     "|".to_string(),
//!     "grep".to_string(),
//!     "rust".to_string(),
//! ];
//! let output = executor.execute(&command).await?;
//!
//! // 使用重定向
//! let command = vec!["echo".to_string(), "test".to_string(), ">".to_string(), "/tmp/test.txt".to_string()];
//! let output = executor.execute(&command).await?;
//! # Ok(())
//! # }
//! ```
//!
//! ## Direct 模式示例
//!
//! ```no_run
//! use watch::executor::CommandExecutor;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! // 创建 direct 模式执行器
//! let executor = CommandExecutor::new(true);
//!
//! // 直接执行命令（不通过 shell）
//! let command = vec!["ls".to_string(), "-la".to_string(), "/tmp".to_string()];
//! let output = executor.execute(&command).await?;
//!
//! println!("Files: {}", output.stdout);
//! # Ok(())
//! # }
//! ```
//!
//! ## 错误处理
//!
//! ```no_run
//! use watch::executor::CommandExecutor;
//! use watch::types::WatchError;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let executor = CommandExecutor::new(false);
//! let command = vec!["nonexistent_command".to_string()];
//!
//! match executor.execute(&command).await {
//!     Ok(output) => {
//!         // 命令执行成功，但可能有非零退出码
//!         if output.exit_code != 0 {
//!             eprintln!("Command failed with exit code: {}", output.exit_code);
//!             eprintln!("Error output: {}", output.stderr);
//!         }
//!     }
//!     Err(WatchError::ExecuteError(msg)) => {
//!         // 命令执行失败（如命令不存在）
//!         eprintln!("Execution error: {}", msg);
//!     }
//!     Err(e) => {
//!         eprintln!("Other error: {}", e);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # 性能考虑
//!
//! - 命令执行是异步的，不会阻塞其他任务
//! - 大输出会完整捕获到内存中，注意内存使用
//! - 并发执行多个命令是安全的
//!
//! # 注意事项
//!
//! - Shell 模式下，命令字符串会被连接后传递给 `sh -c`
//! - Direct 模式下，第一个元素是命令名，其余是参数
//! - 无效的 UTF-8 输出会被替换为 � 字符
//! - 命令执行失败和命令返回非零退出码是不同的情况

use crate::types::{CommandOutput, WatchError};
use std::time::Instant;

/// 命令执行器
///
/// 负责执行命令并捕获输出。根据配置选择使用 shell 或直接执行。
#[derive(Debug)]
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

    /// 将字节转换为 UTF-8 字符串，处理无效字符
    ///
    /// 使用 `String::from_utf8_lossy` 进行转换，无效的 UTF-8 序列会被替换为 �。
    /// 如果检测到无效字符，会记录警告信息。
    ///
    /// # 参数
    /// - `bytes`: 要转换的字节数组
    /// - `stream_name`: 流名称（用于日志，如 "stdout" 或 "stderr"）
    ///
    /// # 返回值
    /// 转换后的 UTF-8 字符串
    fn decode_output(bytes: &[u8], stream_name: &str) -> String {
        // 尝试直接转换为 UTF-8
        match std::str::from_utf8(bytes) {
            Ok(s) => s.to_string(),
            Err(e) => {
                // 如果包含无效 UTF-8，使用 lossy 转换并记录警告
                eprintln!(
                    "Warning: {} contains invalid UTF-8 at byte {}: {}",
                    stream_name,
                    e.valid_up_to(),
                    e
                );
                String::from_utf8_lossy(bytes).to_string()
            }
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
                WatchError::ExecuteError(format!(
                    "Failed to execute command '{}': {}\nHint: Make sure the command is valid and the shell (sh) is available",
                    cmd_str, e
                ))
            })?;

        // 记录执行完成的时间戳
        let timestamp = Instant::now();

        // 将输出转换为 UTF-8 字符串，处理无效字符
        let stdout = Self::decode_output(&output.stdout, "stdout");
        let stderr = Self::decode_output(&output.stderr, "stderr");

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
            return Err(WatchError::ConfigError(
                "Command cannot be empty".to_string(),
            ));
        }

        // 使用第一个元素作为命令名，其余作为参数
        let output = tokio::process::Command::new(&command[0])
            .args(&command[1..])
            .output()
            .await
            .map_err(|e| {
                WatchError::ExecuteError(format!(
                    "Failed to execute command '{}': {}\nHint: Check if the command exists in PATH and is executable",
                    command[0], e
                ))
            })?;

        // 记录执行完成的时间戳
        let timestamp = Instant::now();

        // 将输出转换为 UTF-8 字符串，处理无效字符
        let stdout = Self::decode_output(&output.stdout, "stdout");
        let stderr = Self::decode_output(&output.stderr, "stderr");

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
        let command = vec![
            "printf".to_string(),
            "test%s".to_string(),
            "123".to_string(),
        ];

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
    async fn test_decode_output_valid_utf8() {
        let valid_utf8 = b"Hello, World!";
        let result = CommandExecutor::decode_output(valid_utf8, "test");
        assert_eq!(result, "Hello, World!");
    }

    #[tokio::test]
    async fn test_decode_output_invalid_utf8() {
        // 创建包含无效 UTF-8 的字节序列
        let invalid_utf8 = vec![0x48, 0x65, 0x6C, 0x6C, 0x6F, 0xFF, 0xFE, 0x21]; // "Hello" + 无效字节 + "!"
        let result = CommandExecutor::decode_output(&invalid_utf8, "test");

        // 应该包含替换字符
        assert!(result.contains("Hello"));
        assert!(result.contains("!"));
        // 无效字节应该被替换为 �
        assert!(result.contains('�'));
    }

    #[tokio::test]
    async fn test_decode_output_empty() {
        let empty = b"";
        let result = CommandExecutor::decode_output(empty, "test");
        assert_eq!(result, "");
    }

    #[tokio::test]
    async fn test_decode_output_multibyte_utf8() {
        // 测试多字节 UTF-8 字符（中文）
        let chinese = "你好世界".as_bytes();
        let result = CommandExecutor::decode_output(chinese, "test");
        assert_eq!(result, "你好世界");
    }

    #[tokio::test]
    async fn test_execute_with_shell_invalid_utf8_output() {
        let executor = CommandExecutor::new(false);
        // 使用 printf 生成包含无效 UTF-8 的输出
        // \xFF 是无效的 UTF-8 字节
        let command = vec!["printf".to_string(), "Hello\\xFFWorld".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        // 输出应该包含替换字符
        assert!(output.stdout.contains("Hello"));
        assert!(output.stdout.contains("World"));
    }

    #[tokio::test]
    async fn test_execute_direct_invalid_utf8_output() {
        let executor = CommandExecutor::new(true);
        // 使用 printf 生成包含无效 UTF-8 的输出
        let command = vec!["printf".to_string(), "Test\\xFFData".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        // 输出应该包含替换字符
        assert!(output.stdout.contains("Test"));
        assert!(output.stdout.contains("Data"));
    }

    #[tokio::test]
    async fn test_execute_direct_no_shell_features() {
        let executor = CommandExecutor::new(true);
        // 管道在 direct 模式下不会被解释，会被当作参数
        let command = vec![
            "echo".to_string(),
            "hello".to_string(),
            "|".to_string(),
            "wc".to_string(),
        ];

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
        let command = vec![
            "sh".to_string(),
            "-c".to_string(),
            "echo error >&2".to_string(),
        ];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout, "");
        assert_eq!(output.stderr.trim(), "error");
        assert_eq!(output.exit_code, 0);
    }

    // ===== 边界情况测试 =====

    #[tokio::test]
    async fn test_execute_very_large_output() {
        let executor = CommandExecutor::new(false);
        // 生成大约 100KB 的输出
        let command = vec!["seq".to_string(), "1".to_string(), "10000".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.exit_code, 0);
        // 验证输出包含预期的行数
        let line_count = output.stdout.lines().count();
        assert_eq!(line_count, 10000);
        // 验证第一行和最后一行
        let lines: Vec<&str> = output.stdout.lines().collect();
        assert_eq!(lines[0], "1");
        assert_eq!(lines[9999], "10000");
    }

    #[tokio::test]
    async fn test_execute_concurrent_commands() {
        // 并发执行多个命令
        let mut handles = vec![];
        for i in 0..5 {
            let exec = CommandExecutor::new(false);
            let cmd = vec!["echo".to_string(), format!("test{}", i)];
            let handle = tokio::spawn(async move { exec.execute(&cmd).await });
            handles.push(handle);
        }

        // 等待所有命令完成
        for handle in handles {
            let result = handle.await.unwrap();
            assert!(result.is_ok());
            let output = result.unwrap();
            assert_eq!(output.exit_code, 0);
            assert!(output.stdout.starts_with("test"));
        }
    }

    #[tokio::test]
    async fn test_execute_long_running_command() {
        let executor = CommandExecutor::new(false);
        // 执行一个需要一定时间的命令（sleep 1 秒）
        let command = vec!["sleep".to_string(), "1".to_string()];

        let start = Instant::now();
        let result = executor.execute(&command).await;
        let duration = start.elapsed();

        assert!(result.is_ok());
        let output = result.unwrap();
        assert_eq!(output.exit_code, 0);
        // 验证命令确实运行了至少 1 秒
        assert!(duration.as_secs() >= 1);
    }

    #[tokio::test]
    async fn test_execute_command_with_special_characters() {
        let executor = CommandExecutor::new(false);
        // 测试包含特殊字符的输出
        let command = vec![
            "echo".to_string(),
            "test$VAR".to_string(),
            "&&".to_string(),
            "echo".to_string(),
            "done".to_string(),
        ];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.exit_code, 0);
        // 在 shell 模式下，&& 会被解释为逻辑与
        assert!(output.stdout.contains("test"));
        assert!(output.stdout.contains("done"));
    }

    #[tokio::test]
    async fn test_execute_command_with_newlines_in_output() {
        let executor = CommandExecutor::new(false);
        // 测试包含多行输出的命令
        let command = vec![
            "printf".to_string(),
            "'line1\\nline2\\nline3\\n'".to_string(),
        ];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.exit_code, 0);
        let lines: Vec<&str> = output.stdout.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "line1");
        assert_eq!(lines[1], "line2");
        assert_eq!(lines[2], "line3");
    }

    #[tokio::test]
    async fn test_execute_command_with_empty_string_arg() {
        let executor = CommandExecutor::new(true);
        // 测试空字符串参数
        let command = vec!["echo".to_string(), "".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.exit_code, 0);
        // echo 空字符串会输出一个换行符
        assert_eq!(output.stdout, "\n");
    }

    #[tokio::test]
    async fn test_execute_command_with_unicode_output() {
        let executor = CommandExecutor::new(false);
        // 测试 Unicode 字符输出
        let command = vec!["echo".to_string(), "Hello 世界 🌍".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.exit_code, 0);
        assert!(output.stdout.contains("Hello"));
        assert!(output.stdout.contains("世界"));
        assert!(output.stdout.contains("🌍"));
    }

    #[tokio::test]
    async fn test_execute_shell_vs_direct_mode_difference() {
        // 测试 shell 模式和 direct 模式的区别
        let shell_executor = CommandExecutor::new(false);
        let direct_executor = CommandExecutor::new(true);

        // 在 shell 模式下，通配符会被展开
        let command = vec!["echo".to_string(), "*.rs".to_string()];

        let shell_result = shell_executor.execute(&command).await;
        let direct_result = direct_executor.execute(&command).await;

        assert!(shell_result.is_ok());
        assert!(direct_result.is_ok());

        let shell_output = shell_result.unwrap();
        let direct_output = direct_result.unwrap();

        // direct 模式下，*.rs 会被当作字面字符串
        assert_eq!(direct_output.stdout.trim(), "*.rs");
        // shell 模式下，*.rs 可能会被展开（如果当前目录有 .rs 文件）
        // 或者保持原样（如果没有匹配的文件）
        assert!(!shell_output.stdout.is_empty());
    }

    // ===== 错误消息测试 =====

    #[tokio::test]
    async fn test_error_message_format_for_invalid_command() {
        let executor = CommandExecutor::new(true);
        let command = vec!["nonexistent_cmd_xyz_123".to_string()];

        let result = executor.execute(&command).await;
        assert!(result.is_err());

        let error = result.unwrap_err();
        let error_msg = format!("{}", error);

        // 验证错误消息包含有用的提示信息
        assert!(error_msg.contains("Failed to execute"));
        assert!(error_msg.contains("nonexistent_cmd_xyz_123"));
        assert!(error_msg.contains("Hint"));
        assert!(error_msg.contains("PATH"));
    }

    #[tokio::test]
    async fn test_error_message_consistency() {
        // 测试错误消息格式的一致性
        let executor = CommandExecutor::new(true);

        // 测试空命令错误
        let empty_result = executor.execute(&[]).await;
        assert!(empty_result.is_err());
        let empty_error = format!("{}", empty_result.unwrap_err());
        assert!(empty_error.contains("Command"));
        assert!(empty_error.contains("empty"));

        // 测试无效命令错误
        let invalid_result = executor.execute(&["invalid_cmd_999".to_string()]).await;
        assert!(invalid_result.is_err());
        let invalid_error = format!("{}", invalid_result.unwrap_err());
        assert!(invalid_error.contains("Failed to execute"));
        assert!(invalid_error.contains("Hint"));
    }
}
