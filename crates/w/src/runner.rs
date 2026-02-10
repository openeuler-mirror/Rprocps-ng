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
    pub fn run(&self) -> i32 {
        // 采集系统信息
        let system_info = match self.collector.collect_system_info() {
            Ok(info) => info,
            Err(e) => {
                eprintln!("w: {e}");
                return e.exit_code();
            }
        };

        // 采集用户会话
        let sessions = match self.collector.collect_sessions() {
            Ok(sessions) => sessions,
            Err(e) => {
                eprintln!("w: {e}");
                return e.exit_code();
            }
        };

        // 过滤用户
        let filtered_sessions: Vec<_> = if !self.config.user_filter.is_empty() {
            sessions
                .into_iter()
                .filter(|s| self.config.user_filter.contains(&s.user))
                .collect()
        } else {
            sessions
        };

        // 格式化并输出
        let output = self.formatter.format(&system_info, &filtered_sessions);
        print!("{output}");

        0
    }
}
