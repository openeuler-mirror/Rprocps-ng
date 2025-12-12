//! 程序运行器
//!
//! 定义 skill 命令的主运行逻辑。

use crate::collector::ProcessCollector;
use crate::config::Config;
use crate::matcher::ProcessMatcher;

/// Skill 运行器
pub struct Runner {
    /// 运行时配置
    #[allow(dead_code)]
    config: Config,
    /// 进程采集器
    #[allow(dead_code)]
    collector: ProcessCollector,
    /// 进程匹配器
    #[allow(dead_code)]
    matcher: ProcessMatcher,
}

impl Runner {
    /// 创建新的运行器
    pub fn new(config: Config) -> Self {
        let collector = ProcessCollector::new();
        let matcher = ProcessMatcher::new(config.criteria.clone());
        Self {
            config,
            collector,
            matcher,
        }
    }

    /// 执行主逻辑
    pub fn run(&self) -> i32 {
        // TODO: 实现主逻辑
        0
    }
}
