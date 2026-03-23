//! 键盘输入处理
//!
//! 本模块负责处理 top 命令的键盘输入，包括：
//! - 定义输入动作枚举
//! - 非阻塞输入轮询
//! - 按键到动作的映射
//!
//! # 示例
//!
//! ```no_run
//! use top::input::{InputHandler, InputAction};
//! use std::time::Duration;
//!
//! let handler = InputHandler::new(false);
//! match handler.poll(Duration::from_millis(100)) {
//!     Ok(Some(InputAction::Quit)) => println!("退出"),
//!     Ok(Some(InputAction::Refresh)) => println!("刷新"),
//!     Ok(Some(_)) => println!("其他动作"),
//!     Ok(None) => println!("无输入"),
//!     Err(e) => eprintln!("错误: {}", e),
//! }
//! ```

use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};

use crate::error::TopError;
use crate::types::SortKey;

/// 输入动作
///
/// 定义了 top 命令支持的所有交互式操作。
/// 每个变体对应一个用户可以执行的动作。
#[derive(Debug, Clone, PartialEq)]
pub enum InputAction {
    /// 无动作（无输入或未识别的按键）
    None,
    /// 退出程序 (q)
    Quit,
    /// 立即刷新显示 (空格)
    Refresh,
    /// 更改刷新间隔 (d/s)
    ChangeDelay(f64),
    /// 更改排序方式 (P/M/T/N)
    ChangeSort(SortKey),
    /// 按用户过滤 (u)
    FilterUser(String),
    /// 终止进程 (k) - (pid, signal)
    KillProcess(i32, i32),
    /// 调整进程优先级 (r) - (pid, nice)
    ReniceProcess(i32, i32),
    /// 显示帮助 (h/?)
    ShowHelp,
    /// 切换命令行显示 (c)
    ToggleCmdline,
    /// 切换空闲进程显示 (i)
    ToggleIdle,
    /// 切换容器 ID 列显示 (C)
    ToggleContainerId,
    /// 切换 Pod 名称列显示 (K)
    TogglePodName,
    /// 切换 Namespace 列显示 (L)
    ToggleNamespace,
    /// 请求输入延迟值
    PromptDelay,
    /// 请求输入用户名
    PromptUser,
    /// 请求输入 PID 以终止进程
    PromptKill,
    /// 请求输入 PID 以调整优先级
    PromptRenice,
}

/// 输入处理器
///
/// 负责处理键盘输入并将其转换为相应的动作。
/// 支持安全模式，在安全模式下禁用危险操作（如 kill、renice）。
///
/// # 示例
///
/// ```no_run
/// use top::input::InputHandler;
/// use std::time::Duration;
///
/// // 创建普通模式的输入处理器
/// let handler = InputHandler::new(false);
///
/// // 创建安全模式的输入处理器
/// let secure_handler = InputHandler::new(true);
/// ```
pub struct InputHandler {
    /// 是否为安全模式
    secure_mode: bool,
}

impl InputHandler {
    /// 创建新的输入处理器
    ///
    /// # 参数
    /// - `secure_mode`: 是否启用安全模式。安全模式下禁用 kill 和 renice 操作。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::input::InputHandler;
    ///
    /// let handler = InputHandler::new(false);
    /// assert!(!handler.is_secure_mode());
    ///
    /// let secure_handler = InputHandler::new(true);
    /// assert!(secure_handler.is_secure_mode());
    /// ```
    pub fn new(secure_mode: bool) -> Self {
        Self { secure_mode }
    }

    /// 检查是否为安全模式
    ///
    /// # 返回
    /// 如果处于安全模式则返回 `true`
    pub fn is_secure_mode(&self) -> bool {
        self.secure_mode
    }
}

impl Default for InputHandler {
    fn default() -> Self {
        Self::new(false)
    }
}

impl InputHandler {
    /// 轮询输入（非阻塞）
    ///
    /// 在指定的超时时间内等待用户输入，并将按键转换为相应的动作。
    ///
    /// # 参数
    /// - `timeout`: 等待输入的最大时间
    ///
    /// # 返回
    /// - `Ok(Some(action))`: 检测到输入并转换为动作
    /// - `Ok(None)`: 超时，无输入
    /// - `Err(TopError)`: 发生错误
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use top::input::{InputHandler, InputAction};
    /// use std::time::Duration;
    ///
    /// let handler = InputHandler::new(false);
    /// match handler.poll(Duration::from_millis(100)) {
    ///     Ok(Some(action)) => println!("动作: {:?}", action),
    ///     Ok(None) => println!("无输入"),
    ///     Err(e) => eprintln!("错误: {}", e),
    /// }
    /// ```
    pub fn poll(&self, timeout: Duration) -> Result<Option<InputAction>, TopError> {
        // 检查是否有可用的输入事件
        if !event::poll(timeout).map_err(|e| TopError::Terminal(format!("轮询事件失败: {}", e)))?
        {
            return Ok(None);
        }

        // 读取事件
        let event =
            event::read().map_err(|e| TopError::Terminal(format!("读取事件失败: {}", e)))?;

        // 处理事件
        match event {
            Event::Key(key_event) => Ok(Some(self.handle_key(key_event))),
            Event::Resize(_, _) => {
                // 窗口大小调整事件，返回刷新动作
                Ok(Some(InputAction::Refresh))
            }
            _ => Ok(Some(InputAction::None)),
        }
    }

    /// 处理按键事件
    ///
    /// 将按键事件转换为相应的输入动作。
    ///
    /// # 参数
    /// - `key_event`: 按键事件
    ///
    /// # 返回
    /// 对应的输入动作
    fn handle_key(&self, key_event: KeyEvent) -> InputAction {
        let KeyEvent {
            code, modifiers, ..
        } = key_event;

        // 处理 Ctrl+C
        if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
            return InputAction::Quit;
        }

        match code {
            // 退出 (q, Q)
            KeyCode::Char('q') | KeyCode::Char('Q') => InputAction::Quit,

            // 立即刷新 (空格)
            KeyCode::Char(' ') => InputAction::Refresh,

            // 显示帮助 (h, ?, H)
            KeyCode::Char('h') | KeyCode::Char('H') | KeyCode::Char('?') => InputAction::ShowHelp,

            // 更改刷新间隔 (d, s)
            KeyCode::Char('d') | KeyCode::Char('s') => {
                if self.secure_mode {
                    InputAction::None
                } else {
                    InputAction::PromptDelay
                }
            }

            // 排序键
            // P - 按 CPU 排序
            KeyCode::Char('P') => InputAction::ChangeSort(SortKey::Cpu),
            // M - 按内存排序
            KeyCode::Char('M') => InputAction::ChangeSort(SortKey::Mem),
            // T - 按时间排序
            KeyCode::Char('T') => InputAction::ChangeSort(SortKey::Time),
            // N - 按 PID 排序
            KeyCode::Char('N') => InputAction::ChangeSort(SortKey::Pid),

            // 切换命令行显示 (c)
            KeyCode::Char('c') => InputAction::ToggleCmdline,

            // 切换空闲进程显示 (i)
            KeyCode::Char('i') => InputAction::ToggleIdle,

            // 切换容器列显示 (C, K, L)
            KeyCode::Char('C') => InputAction::ToggleContainerId,
            KeyCode::Char('K') => InputAction::TogglePodName,
            KeyCode::Char('L') => InputAction::ToggleNamespace,

            // 按用户过滤 (u)
            KeyCode::Char('u') => InputAction::PromptUser,

            // 终止进程 (k)
            KeyCode::Char('k') => {
                if self.secure_mode {
                    InputAction::None
                } else {
                    InputAction::PromptKill
                }
            }

            // 调整优先级 (r)
            KeyCode::Char('r') => {
                if self.secure_mode {
                    InputAction::None
                } else {
                    InputAction::PromptRenice
                }
            }

            // 其他按键
            _ => InputAction::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEventKind, KeyEventState};

    // ==================== 辅助函数 ====================

    /// 创建一个按键事件
    fn key_event(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }
    }

    /// 创建一个带修饰键的按键事件
    fn key_event_with_modifiers(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }
    }

    // ==================== InputAction 测试 ====================

    #[test]
    fn test_input_action_none() {
        let action = InputAction::None;
        assert_eq!(action, InputAction::None);
    }

    #[test]
    fn test_input_action_quit() {
        let action = InputAction::Quit;
        assert_eq!(action, InputAction::Quit);
    }

    #[test]
    fn test_input_action_refresh() {
        let action = InputAction::Refresh;
        assert_eq!(action, InputAction::Refresh);
    }

    #[test]
    fn test_input_action_change_delay() {
        let action = InputAction::ChangeDelay(1.5);
        assert_eq!(action, InputAction::ChangeDelay(1.5));
    }

    #[test]
    fn test_input_action_change_sort() {
        let action = InputAction::ChangeSort(SortKey::Cpu);
        assert_eq!(action, InputAction::ChangeSort(SortKey::Cpu));
    }

    #[test]
    fn test_input_action_filter_user() {
        let action = InputAction::FilterUser("root".to_string());
        assert_eq!(action, InputAction::FilterUser("root".to_string()));
    }

    #[test]
    fn test_input_action_kill_process() {
        let action = InputAction::KillProcess(1234, 15);
        assert_eq!(action, InputAction::KillProcess(1234, 15));
    }

    #[test]
    fn test_input_action_renice_process() {
        let action = InputAction::ReniceProcess(1234, 10);
        assert_eq!(action, InputAction::ReniceProcess(1234, 10));
    }

    #[test]
    fn test_input_action_show_help() {
        let action = InputAction::ShowHelp;
        assert_eq!(action, InputAction::ShowHelp);
    }

    #[test]
    fn test_input_action_toggle_cmdline() {
        let action = InputAction::ToggleCmdline;
        assert_eq!(action, InputAction::ToggleCmdline);
    }

    #[test]
    fn test_input_action_toggle_idle() {
        let action = InputAction::ToggleIdle;
        assert_eq!(action, InputAction::ToggleIdle);
    }

    #[test]
    fn test_input_action_clone() {
        let action = InputAction::ChangeSort(SortKey::Mem);
        let cloned = action.clone();
        assert_eq!(action, cloned);
    }

    #[test]
    fn test_input_action_debug() {
        let action = InputAction::Quit;
        let debug_str = format!("{:?}", action);
        assert!(debug_str.contains("Quit"));
    }

    // ==================== InputHandler 创建测试 ====================

    #[test]
    fn test_input_handler_new_normal_mode() {
        let handler = InputHandler::new(false);
        assert!(!handler.is_secure_mode());
    }

    #[test]
    fn test_input_handler_new_secure_mode() {
        let handler = InputHandler::new(true);
        assert!(handler.is_secure_mode());
    }

    #[test]
    fn test_input_handler_default() {
        let handler = InputHandler::default();
        assert!(!handler.is_secure_mode());
    }

    // ==================== handle_key 测试 - 退出 ====================

    #[test]
    fn test_handle_key_quit_lowercase() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('q')));
        assert_eq!(action, InputAction::Quit);
    }

    #[test]
    fn test_handle_key_quit_uppercase() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('Q')));
        assert_eq!(action, InputAction::Quit);
    }

    #[test]
    fn test_handle_key_ctrl_c() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event_with_modifiers(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
        ));
        assert_eq!(action, InputAction::Quit);
    }

    // ==================== handle_key 测试 - 刷新 ====================

    #[test]
    fn test_handle_key_refresh_space() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char(' ')));
        assert_eq!(action, InputAction::Refresh);
    }

    // ==================== handle_key 测试 - 帮助 ====================

    #[test]
    fn test_handle_key_help_h() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('h')));
        assert_eq!(action, InputAction::ShowHelp);
    }

    #[test]
    fn test_handle_key_help_h_uppercase() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('H')));
        assert_eq!(action, InputAction::ShowHelp);
    }

    #[test]
    fn test_handle_key_help_question_mark() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('?')));
        assert_eq!(action, InputAction::ShowHelp);
    }

    // ==================== handle_key 测试 - 延迟 ====================

    #[test]
    fn test_handle_key_delay_d() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('d')));
        assert_eq!(action, InputAction::PromptDelay);
    }

    #[test]
    fn test_handle_key_delay_s() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('s')));
        assert_eq!(action, InputAction::PromptDelay);
    }

    #[test]
    fn test_handle_key_delay_secure_mode() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('d')));
        assert_eq!(action, InputAction::None);
    }

    // ==================== handle_key 测试 - 排序 ====================

    #[test]
    fn test_handle_key_sort_cpu() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('P')));
        assert_eq!(action, InputAction::ChangeSort(SortKey::Cpu));
    }

    #[test]
    fn test_handle_key_sort_mem() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('M')));
        assert_eq!(action, InputAction::ChangeSort(SortKey::Mem));
    }

    #[test]
    fn test_handle_key_sort_time() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('T')));
        assert_eq!(action, InputAction::ChangeSort(SortKey::Time));
    }

    #[test]
    fn test_handle_key_sort_pid() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('N')));
        assert_eq!(action, InputAction::ChangeSort(SortKey::Pid));
    }

    // ==================== handle_key 测试 - 切换 ====================

    #[test]
    fn test_handle_key_toggle_cmdline() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('c')));
        assert_eq!(action, InputAction::ToggleCmdline);
    }

    #[test]
    fn test_handle_key_toggle_idle() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('i')));
        assert_eq!(action, InputAction::ToggleIdle);
    }

    // ==================== handle_key 测试 - 用户过滤 ====================

    #[test]
    fn test_handle_key_filter_user() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('u')));
        assert_eq!(action, InputAction::PromptUser);
    }

    // ==================== handle_key 测试 - kill ====================

    #[test]
    fn test_handle_key_kill() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('k')));
        assert_eq!(action, InputAction::PromptKill);
    }

    #[test]
    fn test_handle_key_kill_secure_mode() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('k')));
        assert_eq!(action, InputAction::None);
    }

    // ==================== handle_key 测试 - renice ====================

    #[test]
    fn test_handle_key_renice() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('r')));
        assert_eq!(action, InputAction::PromptRenice);
    }

    #[test]
    fn test_handle_key_renice_secure_mode() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('r')));
        assert_eq!(action, InputAction::None);
    }

    // ==================== handle_key 测试 - 未知按键 ====================

    #[test]
    fn test_handle_key_unknown() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Char('x')));
        assert_eq!(action, InputAction::None);
    }

    #[test]
    fn test_handle_key_enter() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Enter));
        assert_eq!(action, InputAction::None);
    }

    #[test]
    fn test_handle_key_escape() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Esc));
        assert_eq!(action, InputAction::None);
    }

    #[test]
    fn test_handle_key_arrow_up() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Up));
        assert_eq!(action, InputAction::None);
    }

    #[test]
    fn test_handle_key_arrow_down() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::Down));
        assert_eq!(action, InputAction::None);
    }

    #[test]
    fn test_handle_key_function_key() {
        let handler = InputHandler::new(false);
        let action = handler.handle_key(key_event(KeyCode::F(1)));
        assert_eq!(action, InputAction::None);
    }

    // ==================== 安全模式综合测试 ====================

    #[test]
    fn test_secure_mode_allows_quit() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('q')));
        assert_eq!(action, InputAction::Quit);
    }

    #[test]
    fn test_secure_mode_allows_refresh() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char(' ')));
        assert_eq!(action, InputAction::Refresh);
    }

    #[test]
    fn test_secure_mode_allows_help() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('h')));
        assert_eq!(action, InputAction::ShowHelp);
    }

    #[test]
    fn test_secure_mode_allows_sort() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('P')));
        assert_eq!(action, InputAction::ChangeSort(SortKey::Cpu));
    }

    #[test]
    fn test_secure_mode_allows_toggle_cmdline() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('c')));
        assert_eq!(action, InputAction::ToggleCmdline);
    }

    #[test]
    fn test_secure_mode_allows_toggle_idle() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('i')));
        assert_eq!(action, InputAction::ToggleIdle);
    }

    #[test]
    fn test_secure_mode_allows_filter_user() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('u')));
        assert_eq!(action, InputAction::PromptUser);
    }

    #[test]
    fn test_secure_mode_blocks_delay() {
        let handler = InputHandler::new(true);
        let action_d = handler.handle_key(key_event(KeyCode::Char('d')));
        let action_s = handler.handle_key(key_event(KeyCode::Char('s')));
        assert_eq!(action_d, InputAction::None);
        assert_eq!(action_s, InputAction::None);
    }

    #[test]
    fn test_secure_mode_blocks_kill() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('k')));
        assert_eq!(action, InputAction::None);
    }

    #[test]
    fn test_secure_mode_blocks_renice() {
        let handler = InputHandler::new(true);
        let action = handler.handle_key(key_event(KeyCode::Char('r')));
        assert_eq!(action, InputAction::None);
    }

    // ==================== InputAction Prompt 变体测试 ====================

    #[test]
    fn test_input_action_prompt_delay() {
        let action = InputAction::PromptDelay;
        assert_eq!(action, InputAction::PromptDelay);
    }

    #[test]
    fn test_input_action_prompt_user() {
        let action = InputAction::PromptUser;
        assert_eq!(action, InputAction::PromptUser);
    }

    #[test]
    fn test_input_action_prompt_kill() {
        let action = InputAction::PromptKill;
        assert_eq!(action, InputAction::PromptKill);
    }

    #[test]
    fn test_input_action_prompt_renice() {
        let action = InputAction::PromptRenice;
        assert_eq!(action, InputAction::PromptRenice);
    }
}
