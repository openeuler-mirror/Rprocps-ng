//! 键盘输入处理

use std::time::Duration;

use crate::error::TopError;
use crate::types::SortKey;

/// 输入动作
#[derive(Debug, Clone)]
pub enum InputAction {
    None,
    Quit,
    Refresh,
    ChangeDelay(f64),
    ChangeSort(SortKey),
    FilterUser(String),
    KillProcess(i32, i32),
    ReniceProcess(i32, i32),
    ShowHelp,
    ToggleCmdline,
    ToggleIdle,
}

/// 输入处理器
pub struct InputHandler {
    secure_mode: bool,
}

impl InputHandler {
    /// 创建新的输入处理器
    pub fn new(secure_mode: bool) -> Self {
        Self { secure_mode }
    }

    /// 轮询输入（非阻塞）
    pub fn poll(&self, _timeout: Duration) -> Result<Option<InputAction>, TopError> {
        // TODO: 实现输入轮询
        let _ = self.secure_mode;
        Ok(None)
    }
}
