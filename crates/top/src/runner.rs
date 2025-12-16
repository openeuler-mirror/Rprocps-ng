//! 主运行逻辑协调

use crate::collector::SystemCollector;
use crate::config::Config;
use crate::error::TopError;
use crate::formatter::TopFormatter;
use crate::types::{ProcessInfo, RunMode};

/// Top 运行器
pub struct Runner {
    config: Config,
    collector: SystemCollector,
    formatter: TopFormatter,
}

impl Runner {
    /// 创建运行器
    pub fn new(config: Config) -> Self {
        let width = config.width.unwrap_or(80);
        let formatter = TopFormatter::new(width, config.summary_mem_scale, config.task_mem_scale);

        Self {
            config,
            collector: SystemCollector::new(),
            formatter,
        }
    }

    /// 执行主逻辑
    pub fn run(&mut self) -> i32 {
        let result = match self.config.mode {
            RunMode::Interactive => self.run_interactive(),
            RunMode::Batch => self.run_batch(),
        };

        match result {
            Ok(_) => 0,
            Err(e) => {
                eprintln!("top: {}", e);
                e.exit_code()
            }
        }
    }

    /// 交互模式主循环
    fn run_interactive(&mut self) -> Result<(), TopError> {
        // TODO: 实现交互模式
        Ok(())
    }

    /// 批处理模式
    fn run_batch(&mut self) -> Result<(), TopError> {
        let iterations = self.config.iterations.unwrap_or(1);

        for _ in 0..iterations {
            let summary = self.collector.collect_summary()?;
            let mut processes = self.collector.collect_processes(&self.config)?;

            // 过滤和排序
            processes = self.filter_processes(processes);
            self.sort_processes(&mut processes);

            // 输出
            for line in self.formatter.format_summary(&summary) {
                println!("{}", line);
            }
            println!();
            println!("{}", self.formatter.format_header());
            for process in &processes {
                println!(
                    "{}",
                    self.formatter
                        .format_process(process, self.config.show_cmdline)
                );
            }

            if self.config.iterations.map_or(false, |n| n > 1) {
                std::thread::sleep(std::time::Duration::from_secs_f64(self.config.delay));
            }
        }

        Ok(())
    }

    /// 排序进程列表
    fn sort_processes(&self, _processes: &mut [ProcessInfo]) {
        // TODO: 实现进程排序
        let _ = &self.config.sort_key;
    }

    /// 过滤进程列表
    fn filter_processes(&self, processes: Vec<ProcessInfo>) -> Vec<ProcessInfo> {
        // TODO: 实现进程过滤
        let _ = &self.formatter;
        processes
    }
}
