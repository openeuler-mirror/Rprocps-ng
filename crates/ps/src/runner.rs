//! 主运行逻辑模块
//!
//! 本模块负责协调各组件完成 ps 命令的执行。

use crate::collector::Collector;
use crate::config::Config;
use crate::error::Result;
use crate::formatter::Formatter;
use crate::selector::Selector;
use crate::sorter::Sorter;

/// ps 运行器
pub struct Runner {
    config: Config,
}

impl Runner {
    /// 创建新的运行器
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 运行 ps 命令
    pub fn run(&self) -> Result<()> {
        // 1. 采集进程数据
        let collector = Collector::new();
        let processes = if !self.config.selection.pids.is_empty()
            && self.config.selection.quick_mode
        {
            // 快速模式：只采集指定的 PID
            collector.collect_pids(&self.config.selection.pids)?
        } else {
            collector.collect_all()?
        };

        // 2. 筛选进程
        let selector = Selector::new(self.config.selection.clone());
        let mut processes = selector.select(processes);

        // 3. 排序进程
        let sorter = Sorter::new(self.config.sort.keys.clone());
        sorter.sort(&mut processes);

        // 4. 格式化输出
        let formatter = Formatter::new(
            self.config.format.clone(),
            self.config.output.clone(),
        )?;

        let output = if self.config.format.show_forest {
            formatter.format_forest(&processes)
        } else {
            formatter.format(&processes)
        };

        // 5. 输出结果
        print!("{}", output);

        Ok(())
    }
}
