//! 运行器
//!
//! 协调各模块执行 pkill 主逻辑。
//! 将在任务 8 中完善实现。

use crate::config::Config;
use crate::error::{exit_code, Result};
use crate::signal::SignalSender;

/// pkill 运行器
///
/// 协调进程匹配和信号发送。
pub struct Runner {
    #[allow(dead_code)]
    config: Config,
    #[allow(dead_code)]
    sender: SignalSender,
}

impl Runner {
    /// 创建新的运行器
    pub fn new(config: Config) -> Result<Self> {
        Ok(Self {
            config,
            sender: SignalSender::new(),
        })
    }

    /// 执行主逻辑
    ///
    /// 返回退出码。
    pub fn run(&self) -> i32 {
        // 临时实现，将在任务 8 中完善
        exit_code::NO_MATCH
    }
}
