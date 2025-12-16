//! 运行器模块
//!
//! 协调各模块执行 snice 主逻辑。

use crate::config::Config;

/// Snice 运行器
pub struct Runner {
    #[allow(dead_code)]
    config: Config,
}

impl Runner {
    /// 创建新的运行器
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行主逻辑
    ///
    /// # 返回值
    ///
    /// 退出码：
    /// - `0`: 成功
    /// - `1`: 错误
    pub fn run(&self) -> i32 {
        // TODO: 实现主逻辑
        0
    }
}
