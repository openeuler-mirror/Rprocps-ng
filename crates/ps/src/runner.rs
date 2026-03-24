//! 主运行逻辑模块
//!
//! 本模块负责协调各组件完成 ps 命令的执行。
//!
//! # 运行流程
//!
//! 1. 采集进程数据（使用 Collector）
//! 2. 处理线程显示（如果配置了线程选项）
//! 3. 筛选进程（使用 Selector）
//! 4. 排序进程（使用 Sorter）
//! 5. 格式化输出（使用 Formatter）
//! 6. 输出结果到 stdout
//!
//! # 示例
//!
//! ```rust,no_run
//! use ps::{Config, Runner};
//! use ps::cli;
//!
//! let cli_args = cli::parse();
//! let config = Config::from_cli(&cli_args).unwrap();
//! let runner = Runner::new(config);
//! runner.run().unwrap();
//! ```

use crate::collector::Collector;
use crate::config::Config;
use crate::error::Result;
use crate::formatter::Formatter;
use crate::selector::Selector;
use crate::sorter::Sorter;
use crate::types::ProcessInfo;

/// ps 运行器
///
/// 协调各组件完成 ps 命令的执行。
/// 负责数据采集、筛选、排序和格式化输出的整体流程控制。
pub struct Runner {
    /// 运行时配置
    config: Config,
}

impl Runner {
    /// 创建新的运行器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置，从命令行参数构建
    ///
    /// # 返回值
    ///
    /// 新的 Runner 实例
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 获取配置的引用
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 运行 ps 命令
    ///
    /// 执行完整的 ps 命令流程：
    /// 1. 采集进程数据
    /// 2. 处理线程显示
    /// 3. 筛选进程
    /// 4. 排序进程
    /// 5. 格式化输出
    /// 6. 输出结果
    ///
    /// # 返回值
    ///
    /// 成功时返回 `Ok(true)`，没有匹配进程时返回 `Ok(false)`，失败时返回错误
    ///
    /// # 错误
    ///
    /// - 数据采集失败（如权限不足）
    /// - 格式化配置无效
    /// - I/O 错误
    pub fn run(&self) -> Result<bool> {
        // 1. 采集进程数据
        let collector = Collector::new();
        let processes = self.collect_processes(&collector)?;

        // 2. 处理线程显示（H 模式：线程作为进程，需参与筛选）
        let processes = if self.config.threads.threads_as_processes {
            self.process_threads(&collector, processes)?
        } else {
            processes
        };

        // 3. 筛选进程
        let selector = Selector::new(self.config.selection.clone());
        let mut processes = selector.select(processes);

        // 检查是否有列表选择条件且没有匹配的进程
        // 与上游 procps-ng ps 保持一致：当使用列表选择条件但没有匹配时返回退出码 1
        let has_list_selection = self.has_list_selection();
        let no_matches = processes.is_empty();

        // 3.5 在选择之后追加线程（-m：在进程后显示线程，不参与选择过滤）
        if self.config.threads.show_threads && !self.config.threads.threads_as_processes {
            processes = self.process_threads(&collector, processes)?;
        }

        // 4. 排序进程
        let sorter = Sorter::new(self.config.sort.keys.clone());
        sorter.sort(&mut processes);

        // 5. 格式化输出
        let formatter = Formatter::new(self.config.format.clone(), self.config.output.clone())?;

        let output = if self.config.format.show_forest {
            formatter.format_forest(&processes)
        } else {
            formatter.format(&processes)
        };

        // 6. 输出结果
        print!("{}", output);

        // 如果有列表选择条件但没有匹配的进程，返回 false（对应退出码 1）
        Ok(!(has_list_selection && no_matches))
    }

    /// 检查是否有列表选择条件
    ///
    /// 列表选择条件包括：PID、父 PID、用户、组、终端、命令名、会话 ID
    fn has_list_selection(&self) -> bool {
        !self.config.selection.pids.is_empty()
            || !self.config.selection.ppids.is_empty()
            || !self.config.selection.effective_users.is_empty()
            || !self.config.selection.real_users.is_empty()
            || !self.config.selection.effective_groups.is_empty()
            || !self.config.selection.real_groups.is_empty()
            || !self.config.selection.ttys.is_empty()
            || !self.config.selection.commands.is_empty()
            || !self.config.selection.sids.is_empty()
    }

    /// 采集进程数据
    ///
    /// 根据配置决定采集方式：
    /// - 快速模式：只采集指定的 PID
    /// - 普通模式：采集所有进程
    fn collect_processes(&self, collector: &Collector) -> Result<Vec<ProcessInfo>> {
        if !self.config.selection.pids.is_empty() && self.config.selection.quick_mode {
            // 快速模式：只采集指定的 PID
            collector.collect_pids(&self.config.selection.pids)
        } else {
            // 普通模式：采集所有进程
            collector.collect_all()
        }
    }

    /// 处理线程显示
    ///
    /// 根据线程配置处理进程列表：
    /// - `show_threads`: 在每个进程后显示其线程（-m 选项）
    /// - `threads_as_processes`: 将线程显示为独立进程（H 选项）
    fn process_threads(
        &self,
        collector: &Collector,
        processes: Vec<ProcessInfo>,
    ) -> Result<Vec<ProcessInfo>> {
        // 如果没有启用线程显示，直接返回原列表
        if !self.config.threads.show_threads && !self.config.threads.threads_as_processes {
            return Ok(processes);
        }

        let mut result = Vec::new();

        for process in processes {
            if self.config.threads.threads_as_processes {
                // H 选项：将线程显示为独立进程
                // 采集进程的所有线程并添加到结果中
                if let Ok(threads) = collector.collect_threads(process.pid) {
                    result.extend(threads);
                } else {
                    // 如果无法采集线程，至少保留主进程
                    result.push(process);
                }
            } else if self.config.threads.show_threads {
                // -m 选项：在进程后显示其线程
                // 主进程行：隐藏 STAT，显示其他信息
                let mut main_process = process.clone();
                main_process.hide_stat = true;
                result.push(main_process);

                // 线程占位行：隐藏 PID、TTY、COMMAND，显示 STAT 和 TIME
                let mut placeholder = process.clone();
                placeholder.is_thread = true;
                placeholder.lwp = Some(process.pid);
                placeholder.cpu_time = 0;
                placeholder.hide_pid = true;
                placeholder.hide_tty = true;
                placeholder.hide_command = true;
                result.push(placeholder);

                if let Ok(threads) = collector.collect_threads(process.pid) {
                    // 只添加非主线程
                    for mut thread in threads {
                        if thread.is_thread {
                            // 线程行：隐藏 PID、TTY、COMMAND
                            thread.hide_pid = true;
                            thread.hide_tty = true;
                            thread.hide_command = true;
                            result.push(thread);
                        }
                    }
                }
            } else {
                result.push(process);
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FormatConfig, OutputConfig, SelectionConfig, SortConfig, ThreadsConfig};

    fn create_default_config() -> Config {
        Config {
            selection: SelectionConfig {
                all: true,
                ..Default::default()
            },
            format: FormatConfig::default(),
            sort: SortConfig::default(),
            output: OutputConfig::default(),
            threads: ThreadsConfig::default(),
            container_aware: crate::config::ContainerAwareConfig::default(),
        }
    }

    #[test]
    fn test_runner_new() {
        let config = create_default_config();
        let runner = Runner::new(config.clone());
        assert!(runner.config().selection.all);
    }

    #[test]
    fn test_runner_run_basic() {
        let config = Config {
            selection: SelectionConfig {
                pids: vec![1], // 只选择 init 进程
                ..Default::default()
            },
            format: FormatConfig::default(),
            sort: SortConfig::default(),
            output: OutputConfig::default(),
            threads: ThreadsConfig::default(),
            container_aware: crate::config::ContainerAwareConfig::default(),
        };
        let runner = Runner::new(config);

        // 运行应该成功
        let result = runner.run();
        assert!(result.is_ok());
        // PID 1 应该存在，所以返回 true
        assert!(result.unwrap());
    }

    #[test]
    fn test_collect_processes_quick_mode() {
        let config = Config {
            selection: SelectionConfig {
                pids: vec![1],
                quick_mode: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let runner = Runner::new(config);
        let collector = Collector::new();

        let result = runner.collect_processes(&collector);
        assert!(result.is_ok());

        let processes = result.unwrap();
        // 快速模式应该只返回指定的 PID
        assert!(processes.iter().all(|p| p.pid == 1));
    }

    #[test]
    fn test_collect_processes_normal_mode() {
        let config = Config {
            selection: SelectionConfig {
                all: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let runner = Runner::new(config);
        let collector = Collector::new();

        let result = runner.collect_processes(&collector);
        assert!(result.is_ok());

        let processes = result.unwrap();
        // 普通模式应该返回多个进程
        assert!(processes.len() > 1);
    }

    #[test]
    fn test_process_threads_disabled() {
        let config = Config {
            threads: ThreadsConfig {
                show_threads: false,
                threads_as_processes: false,
                ..Default::default()
            },
            ..Default::default()
        };
        let runner = Runner::new(config);
        let collector = Collector::new();

        let processes = vec![ProcessInfo {
            pid: 1,
            ..Default::default()
        }];

        let result = runner.process_threads(&collector, processes.clone());
        assert!(result.is_ok());

        // 线程显示禁用时，应该返回原列表
        let result_processes = result.unwrap();
        assert_eq!(result_processes.len(), processes.len());
    }
}
