//! 运行器模块
//!
//! 协调各模块执行 w 命令的主逻辑。

use crate::collector::SessionCollector;
use crate::config::Config;
use crate::formatter::WFormatter;

/// W 运行器
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 数据采集器
    collector: SessionCollector,
    /// 输出格式化器
    formatter: WFormatter,
}

impl Runner {
    /// 创建新的运行器
    pub fn new(config: Config) -> Self {
        let formatter = WFormatter::new(
            config.format,
            config.show_header,
            config.show_from,
            config.show_ip,
            config.old_style,
        );
        let collector = SessionCollector::new();

        Self {
            config,
            collector,
            formatter,
        }
    }

    /// 执行主逻辑
    ///
    /// 调用 run_impl() 执行实际逻辑，统一处理错误并返回退出码。
    pub fn run(&self) -> i32 {
        match self.run_impl() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("w: {e}");
                e.exit_code()
            }
        }
    }

    /// 运行实现
    ///
    /// 执行 w 命令的核心逻辑：
    /// 1. 收集系统信息
    /// 2. 收集用户会话
    /// 3. 过滤用户会话
    /// 4. 更新系统信息中的用户数
    /// 5. 格式化输出
    /// 6. 输出到标准输出
    fn run_impl(&self) -> crate::error::Result<()> {
        // 采集系统信息
        let mut system_info = self.collector.collect_system_info()?;

        // 采集用户会话
        let sessions = self.collector.collect_sessions()?;

        // 过滤用户会话
        let filtered_sessions = self.filter_sessions(sessions);

        // 更新系统信息中的用户数
        system_info.users = filtered_sessions.len() as u32;

        // 格式化并输出
        let output = self.formatter.format(&system_info, &filtered_sessions);
        print!("{output}");

        Ok(())
    }

    /// 过滤用户会话
    ///
    /// 根据配置中的用户过滤列表过滤会话。
    /// 如果 user_filter 为空，返回所有会话；
    /// 否则只返回匹配的用户会话。
    fn filter_sessions(
        &self,
        sessions: Vec<crate::types::UserSession>,
    ) -> Vec<crate::types::UserSession> {
        if self.config.user_filter.is_empty() {
            sessions
        } else {
            sessions
                .into_iter()
                .filter(|s| self.config.user_filter.contains(&s.user))
                .collect()
        }
    }
}
