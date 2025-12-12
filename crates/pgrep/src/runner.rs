//! 运行器
//!
//! 协调各模块执行 pgrep 主逻辑。

use crate::config::Config;
use crate::error::PgrepError;

/// Pgrep 运行器
pub struct Runner {
    #[allow(dead_code)]
    config: Config,
}

impl Runner {
    /// 创建新的运行器
    pub fn new(config: Config) -> Result<Self, PgrepError> {
        Ok(Self { config })
    }

    /// 执行主逻辑
    ///
    /// # 返回值
    ///
    /// - `0`: 找到匹配进程
    /// - `1`: 未找到匹配进程
    /// - `2`: 错误
    pub fn run(&self) -> i32 {
        // TODO: 实现主逻辑
        1 // 暂时返回未找到
    }
}
