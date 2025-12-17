//! 交互模式测试支持
//!
//! 提供对交互式命令（如 top、slabtop）的测试支持，
//! 包括按键序列发送、超时控制和 PTY 支持。

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use crate::{CommandResult, Comparator, CompareMode, CompareResult};

/// 按键序列类型别名
pub type KeySequence = Vec<KeyEvent>;

/// 按键事件
///
/// 表示测试过程中发送给交互式命令的按键事件
#[derive(Debug, Clone, PartialEq)]
pub enum KeyEvent {
    /// 字符按键
    Char(char),
    /// 特殊按键
    Special(SpecialKey),
    /// 等待指定时间
    Wait(Duration),
    /// 发送字符串
    String(String),
}

/// 特殊按键
///
/// 表示非字符按键，如方向键、回车等
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialKey {
    /// 回车键
    Enter,
    /// ESC 键
    Escape,
    /// 上方向键
    Up,
    /// 下方向键
    Down,
    /// 左方向键
    Left,
    /// 右方向键
    Right,
    /// Tab 键
    Tab,
    /// 退格键
    Backspace,
    /// Ctrl+C
    CtrlC,
    /// Ctrl+D
    CtrlD,
    /// Ctrl+Z
    CtrlZ,
}

impl SpecialKey {
    /// 获取按键对应的字节序列
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            SpecialKey::Enter => b"\n",
            SpecialKey::Escape => b"\x1b",
            SpecialKey::Up => b"\x1b[A",
            SpecialKey::Down => b"\x1b[B",
            SpecialKey::Left => b"\x1b[D",
            SpecialKey::Right => b"\x1b[C",
            SpecialKey::Tab => b"\t",
            SpecialKey::Backspace => b"\x7f",
            SpecialKey::CtrlC => b"\x03",
            SpecialKey::CtrlD => b"\x04",
            SpecialKey::CtrlZ => b"\x1a",
        }
    }
}

impl KeyEvent {
    /// 创建字符按键事件
    pub fn char(c: char) -> Self {
        KeyEvent::Char(c)
    }

    /// 创建特殊按键事件
    pub fn special(key: SpecialKey) -> Self {
        KeyEvent::Special(key)
    }

    /// 创建等待事件
    pub fn wait(duration: Duration) -> Self {
        KeyEvent::Wait(duration)
    }

    /// 创建等待毫秒事件
    pub fn wait_ms(ms: u64) -> Self {
        KeyEvent::Wait(Duration::from_millis(ms))
    }

    /// 创建字符串事件
    pub fn string(s: &str) -> Self {
        KeyEvent::String(s.to_string())
    }
}

/// 交互模式运行器
///
/// 用于运行和测试交互式命令，支持按键序列发送、超时控制和 PTY
pub struct InteractiveRunner {
    /// 超时时间
    timeout: Duration,
    /// 是否使用 PTY（伪终端）
    use_pty: bool,
}

impl Default for InteractiveRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl InteractiveRunner {
    /// 创建新的交互模式运行器
    ///
    /// 默认超时时间为 5 秒，不使用 PTY
    pub fn new() -> Self {
        Self {
            timeout: Duration::from_secs(5),
            use_pty: false,
        }
    }

    /// 设置超时时间
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// 启用 PTY 支持
    ///
    /// 注意：PTY 支持需要额外的系统依赖，目前使用管道模拟
    pub fn with_pty(mut self) -> Self {
        self.use_pty = true;
        self
    }

    /// 获取超时时间
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// 是否使用 PTY
    pub fn uses_pty(&self) -> bool {
        self.use_pty
    }

    /// 运行交互式命令
    ///
    /// # 参数
    /// - `command`: 命令路径
    /// - `args`: 命令参数
    /// - `keys`: 按键序列
    ///
    /// # 返回
    /// 命令执行结果
    pub fn run(
        &self,
        command: &str,
        args: &[&str],
        keys: &[KeyEvent],
    ) -> std::io::Result<CommandResult> {
        if self.use_pty {
            self.run_with_pty(command, args, keys)
        } else {
            self.run_with_pipes(command, args, keys)
        }
    }

    /// 使用管道运行命令
    fn run_with_pipes(
        &self,
        command: &str,
        args: &[&str],
        keys: &[KeyEvent],
    ) -> std::io::Result<CommandResult> {
        let mut child = Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("LANG", "C")
            .env("LC_ALL", "C")
            .env("TERM", "xterm")
            .spawn()?;

        // 发送按键序列
        self.send_keys(&mut child, keys)?;

        // 等待命令完成或超时
        let output = self.wait_with_timeout(&mut child)?;

        Ok(output)
    }

    /// 使用 PTY 运行命令（简化实现）
    ///
    /// 注意：完整的 PTY 支持需要使用 nix 或 pty 等 crate
    /// 这里提供一个基于管道的简化实现
    fn run_with_pty(
        &self,
        command: &str,
        args: &[&str],
        keys: &[KeyEvent],
    ) -> std::io::Result<CommandResult> {
        // PTY 模式下，我们设置更多的终端相关环境变量
        let mut child = Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("LANG", "C")
            .env("LC_ALL", "C")
            .env("TERM", "xterm-256color")
            .env("COLUMNS", "80")
            .env("LINES", "24")
            .spawn()?;

        // 发送按键序列
        self.send_keys(&mut child, keys)?;

        // 等待命令完成或超时
        let output = self.wait_with_timeout(&mut child)?;

        Ok(output)
    }

    /// 发送按键序列到子进程
    fn send_keys(&self, child: &mut Child, keys: &[KeyEvent]) -> std::io::Result<()> {
        if let Some(ref mut stdin) = child.stdin {
            for key in keys {
                match key {
                    KeyEvent::Char(c) => {
                        let mut buf = [0u8; 4];
                        let s = c.encode_utf8(&mut buf);
                        stdin.write_all(s.as_bytes())?;
                        stdin.flush()?;
                    }
                    KeyEvent::Special(special) => {
                        stdin.write_all(special.as_bytes())?;
                        stdin.flush()?;
                    }
                    KeyEvent::Wait(duration) => {
                        std::thread::sleep(*duration);
                    }
                    KeyEvent::String(s) => {
                        stdin.write_all(s.as_bytes())?;
                        stdin.flush()?;
                    }
                }
            }
        }
        Ok(())
    }

    /// 等待子进程完成或超时
    fn wait_with_timeout(&self, child: &mut Child) -> std::io::Result<CommandResult> {
        use std::sync::mpsc;
        use std::thread;

        // 关闭 stdin 以通知子进程输入结束
        drop(child.stdin.take());

        let (tx, rx) = mpsc::channel();
        let timeout = self.timeout;

        // 在单独的线程中读取输出
        let mut stdout_handle = child.stdout.take();
        let mut stderr_handle = child.stderr.take();

        let stdout_thread = thread::spawn(move || {
            let mut stdout = String::new();
            if let Some(ref mut handle) = stdout_handle {
                let _ = handle.read_to_string(&mut stdout);
            }
            stdout
        });

        let stderr_thread = thread::spawn(move || {
            let mut stderr = String::new();
            if let Some(ref mut handle) = stderr_handle {
                let _ = handle.read_to_string(&mut stderr);
            }
            stderr
        });

        // 在单独的线程中等待子进程
        let child_id = child.id();
        thread::spawn(move || {
            let _ = tx.send(());
        });

        // 等待超时或完成
        match rx.recv_timeout(timeout) {
            Ok(_) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                // 正常完成或发送者断开
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // 超时，尝试终止进程
                #[cfg(unix)]
                unsafe {
                    libc::kill(child_id as i32, libc::SIGTERM);
                }
                // 给进程一点时间来清理
                std::thread::sleep(Duration::from_millis(100));
            }
        }

        // 等待子进程结束
        let status = child.wait()?;

        // 获取输出
        let stdout = stdout_thread.join().unwrap_or_default();
        let stderr = stderr_thread.join().unwrap_or_default();

        Ok(CommandResult::new(
            stdout,
            stderr,
            status.code().unwrap_or(-1),
        ))
    }

    /// 运行并对比两个交互式命令
    ///
    /// # 参数
    /// - `our_command`: 我们的实现命令路径
    /// - `system_command`: 系统命令路径
    /// - `args`: 命令参数
    /// - `keys`: 按键序列
    /// - `comparator`: 对比器
    /// - `modes`: 对比模式
    ///
    /// # 返回
    /// 对比结果
    pub fn compare(
        &self,
        our_command: &str,
        system_command: &str,
        args: &[&str],
        keys: &[KeyEvent],
        comparator: &Comparator,
        modes: &[CompareMode],
    ) -> CompareResult {
        // 运行我们的实现
        let our_result = match self.run(our_command, args, keys) {
            Ok(result) => result,
            Err(e) => {
                return CompareResult::with_error(format!("运行我们的命令失败: {}", e));
            }
        };

        // 运行系统命令
        let system_result = match self.run(system_command, args, keys) {
            Ok(result) => result,
            Err(e) => {
                return CompareResult::with_error(format!("运行系统命令失败: {}", e));
            }
        };

        // 使用对比器进行对比
        comparator.compare(&our_result, &system_result, modes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_special_key_bytes() {
        assert_eq!(SpecialKey::Enter.as_bytes(), b"\n");
        assert_eq!(SpecialKey::Escape.as_bytes(), b"\x1b");
        assert_eq!(SpecialKey::Up.as_bytes(), b"\x1b[A");
        assert_eq!(SpecialKey::Down.as_bytes(), b"\x1b[B");
        assert_eq!(SpecialKey::Left.as_bytes(), b"\x1b[D");
        assert_eq!(SpecialKey::Right.as_bytes(), b"\x1b[C");
        assert_eq!(SpecialKey::Tab.as_bytes(), b"\t");
        assert_eq!(SpecialKey::Backspace.as_bytes(), b"\x7f");
        assert_eq!(SpecialKey::CtrlC.as_bytes(), b"\x03");
        assert_eq!(SpecialKey::CtrlD.as_bytes(), b"\x04");
        assert_eq!(SpecialKey::CtrlZ.as_bytes(), b"\x1a");
    }

    #[test]
    fn test_key_event_constructors() {
        let char_event = KeyEvent::char('q');
        assert_eq!(char_event, KeyEvent::Char('q'));

        let special_event = KeyEvent::special(SpecialKey::Enter);
        assert_eq!(special_event, KeyEvent::Special(SpecialKey::Enter));

        let wait_event = KeyEvent::wait(Duration::from_millis(100));
        assert_eq!(wait_event, KeyEvent::Wait(Duration::from_millis(100)));

        let wait_ms_event = KeyEvent::wait_ms(200);
        assert_eq!(wait_ms_event, KeyEvent::Wait(Duration::from_millis(200)));

        let string_event = KeyEvent::string("hello");
        assert_eq!(string_event, KeyEvent::String("hello".to_string()));
    }

    #[test]
    fn test_interactive_runner_new() {
        let runner = InteractiveRunner::new();
        assert_eq!(runner.timeout(), Duration::from_secs(5));
        assert!(!runner.uses_pty());
    }

    #[test]
    fn test_interactive_runner_with_timeout() {
        let runner = InteractiveRunner::new().with_timeout(Duration::from_secs(10));
        assert_eq!(runner.timeout(), Duration::from_secs(10));
    }

    #[test]
    fn test_interactive_runner_with_pty() {
        let runner = InteractiveRunner::new().with_pty();
        assert!(runner.uses_pty());
    }

    #[test]
    fn test_interactive_runner_builder_chain() {
        let runner = InteractiveRunner::new()
            .with_timeout(Duration::from_secs(3))
            .with_pty();
        assert_eq!(runner.timeout(), Duration::from_secs(3));
        assert!(runner.uses_pty());
    }

    #[test]
    fn test_run_simple_command() {
        let runner = InteractiveRunner::new().with_timeout(Duration::from_secs(2));

        // 运行一个简单的 echo 命令
        let result = runner.run("echo", &["hello"], &[]);
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.stdout.trim(), "hello");
        assert_eq!(output.exit_code, 0);
    }

    #[test]
    fn test_run_with_input() {
        let runner = InteractiveRunner::new().with_timeout(Duration::from_secs(2));

        // 运行 cat 命令并发送输入
        let keys = vec![
            KeyEvent::string("test input"),
            KeyEvent::Special(SpecialKey::Enter),
        ];

        let result = runner.run("cat", &[], &keys);
        assert!(result.is_ok());

        let output = result.unwrap();
        assert!(output.stdout.contains("test input"));
    }
}
