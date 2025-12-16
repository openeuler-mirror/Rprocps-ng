//! 主运行逻辑协调
//!
//! 本模块负责协调 top 命令的主执行逻辑，包括：
//! - 批处理模式：非交互式输出，适用于脚本处理
//! - 交互模式：TUI 界面，支持实时刷新和用户交互
//!
//! # 示例
//!
//! ```rust,no_run
//! use top::config::Config;
//! use top::runner::Runner;
//!
//! let config = Config::default();
//! let mut runner = Runner::new(config);
//! let exit_code = runner.run();
//! ```

use std::io::{self, Write};

use crate::collector::SystemCollector;
use crate::config::Config;
use crate::error::TopError;
use crate::formatter::TopFormatter;
use crate::types::{ProcessInfo, RunMode, SortKey};

/// Top 运行器
///
/// 协调数据采集、格式化和输出的主要组件。
/// 支持批处理模式和交互模式两种运行方式。
///
/// # 需求
///
/// - 需求 7.1-7.4: 批处理模式
/// - 需求 3.2: 进程排序
/// - 需求 6.1-6.4: 进程过滤
/// - 需求 12.1-12.3: 排序选项
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 系统数据采集器
    collector: SystemCollector,
    /// 输出格式化器
    formatter: TopFormatter,
}

impl Runner {
    /// 创建运行器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 示例
    ///
    /// ```rust
    /// use top::config::Config;
    /// use top::runner::Runner;
    ///
    /// let config = Config::default();
    /// let runner = Runner::new(config);
    /// ```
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
    ///
    /// 根据配置的运行模式执行相应的逻辑。
    ///
    /// # 返回值
    ///
    /// * `0` - 成功
    /// * `1` - 发生错误
    ///
    /// # 需求
    ///
    /// - 需求 10.1: 正常退出返回 0
    /// - 需求 10.2-10.4: 错误时返回非零退出码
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
    ///
    /// # 需求
    ///
    /// - 需求 1.1-1.4: 实时显示
    /// - 需求 4.1-4.6: 交互式命令
    fn run_interactive(&mut self) -> Result<(), TopError> {
        // TODO: 实现交互模式（阶段十二）
        // 目前仅返回 Ok，交互模式将在后续任务中实现
        Ok(())
    }

    /// 批处理模式
    ///
    /// 以非交互方式输出进程信息，适用于脚本处理。
    ///
    /// # 需求
    ///
    /// - 需求 7.1: -b 选项启用批处理模式
    /// - 需求 7.2: 输出纯文本到 stdout
    /// - 需求 7.3: -n 选项指定迭代次数
    /// - 需求 7.4: 输出格式与上游兼容
    fn run_batch(&mut self) -> Result<(), TopError> {
        let iterations = self.config.iterations.unwrap_or(1);
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        for i in 0..iterations {
            // 采集系统摘要
            let summary = self.collector.collect_summary()?;

            // 采集进程列表
            let mut processes = self.collector.collect_processes(&self.config)?;

            // 过滤和排序
            processes = self.filter_processes(processes);
            self.sort_processes(&mut processes);

            // 输出系统摘要
            for line in self.formatter.format_summary(&summary) {
                writeln!(writer, "{}", line)?;
            }
            writeln!(writer)?;

            // 输出进程列表标题
            writeln!(writer, "{}", self.formatter.format_header())?;

            // 输出进程列表
            for process in &processes {
                writeln!(
                    writer,
                    "{}",
                    self.formatter
                        .format_process(process, self.config.show_cmdline)
                )?;
            }

            // 如果有多次迭代且不是最后一次，等待指定间隔
            if i + 1 < iterations {
                writeln!(writer)?;
                writer.flush()?;
                std::thread::sleep(std::time::Duration::from_secs_f64(self.config.delay));
            }
        }

        writer.flush()?;
        Ok(())
    }

    /// 排序进程列表
    ///
    /// 根据配置的排序键对进程列表进行排序。
    ///
    /// # 参数
    ///
    /// * `processes` - 要排序的进程列表
    ///
    /// # 需求
    ///
    /// - 需求 3.2: 默认按 CPU 使用率降序排序
    /// - 需求 12.1: -o 选项指定排序字段
    /// - 需求 12.3: -M 选项按内存排序
    pub fn sort_processes(&self, processes: &mut [ProcessInfo]) {
        let sort_key = self.config.sort_key;
        let descending = self.config.sort_descending;

        processes.sort_by(|a, b| {
            let cmp = match sort_key {
                SortKey::Pid => a.pid.cmp(&b.pid),
                SortKey::User => a.user.cmp(&b.user),
                SortKey::Priority => a.priority.cmp(&b.priority),
                SortKey::Nice => a.nice.cmp(&b.nice),
                SortKey::Virt => a.virt.cmp(&b.virt),
                SortKey::Res => a.res.cmp(&b.res),
                SortKey::Shr => a.shr.cmp(&b.shr),
                SortKey::State => a.state.cmp(&b.state),
                SortKey::Cpu => a
                    .cpu_percent
                    .partial_cmp(&b.cpu_percent)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortKey::Mem => a
                    .mem_percent
                    .partial_cmp(&b.mem_percent)
                    .unwrap_or(std::cmp::Ordering::Equal),
                SortKey::Time => a.time.cmp(&b.time),
                SortKey::Command => a.command.cmp(&b.command),
            };

            if descending {
                cmp.reverse()
            } else {
                cmp
            }
        });
    }

    /// 过滤进程列表
    ///
    /// 根据配置的过滤条件筛选进程。
    ///
    /// # 参数
    ///
    /// * `processes` - 要过滤的进程列表
    ///
    /// # 返回值
    ///
    /// 过滤后的进程列表
    ///
    /// # 需求
    ///
    /// - 需求 6.1: -p 选项按 PID 过滤
    /// - 需求 6.2: -u 选项按有效 UID 过滤
    /// - 需求 6.3: -U 选项按任意 UID 过滤
    pub fn filter_processes(&self, processes: Vec<ProcessInfo>) -> Vec<ProcessInfo> {
        processes
            .into_iter()
            .filter(|p| {
                // PID 过滤（已在 collector 中处理，这里作为双重检查）
                if !self.config.pids.is_empty() && !self.config.pids.contains(&p.pid) {
                    return false;
                }

                // 用户过滤（有效 UID）
                if let Some(ref user) = self.config.user_filter {
                    if p.user != *user {
                        return false;
                    }
                }

                // 用户过滤（任意 UID）
                // 注意：any_user_filter 需要检查所有 UID（real、effective、saved、filesystem）
                // 目前 ProcessInfo 只有 user（来自 euid），所以这里简化处理
                if let Some(ref user) = self.config.any_user_filter {
                    if p.user != *user {
                        return false;
                    }
                }

                true
            })
            .collect()
    }

    /// 获取配置引用
    ///
    /// 用于测试和调试
    #[cfg(test)]
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 获取格式化器引用
    ///
    /// 用于测试和调试
    #[cfg(test)]
    pub fn formatter(&self) -> &TopFormatter {
        &self.formatter
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::MemoryScale;
    use std::time::Duration;

    // ==================== 辅助函数 ====================

    fn create_test_config() -> Config {
        Config::default()
    }

    fn create_test_process(pid: i32, user: &str, cpu: f64, mem: f64) -> ProcessInfo {
        ProcessInfo {
            pid,
            user: user.to_string(),
            priority: 20,
            nice: 0,
            virt: 1024 * 1024,
            res: 512 * 1024,
            shr: 256 * 1024,
            state: 'S',
            cpu_percent: cpu,
            mem_percent: mem,
            time: Duration::from_secs(100),
            command: format!("process_{}", pid),
            cmdline: vec![format!("process_{}", pid), "arg1".to_string()],
        }
    }

    fn create_test_processes() -> Vec<ProcessInfo> {
        vec![
            create_test_process(100, "root", 10.0, 5.0),
            create_test_process(200, "user1", 20.0, 10.0),
            create_test_process(300, "user2", 5.0, 15.0),
            create_test_process(400, "root", 15.0, 8.0),
            create_test_process(500, "user1", 25.0, 3.0),
        ]
    }

    // ==================== Runner 创建测试 ====================

    #[test]
    fn test_runner_new() {
        let config = create_test_config();
        let runner = Runner::new(config);
        assert_eq!(runner.config().mode, RunMode::Interactive);
    }

    #[test]
    fn test_runner_new_with_batch_mode() {
        let mut config = create_test_config();
        config.mode = RunMode::Batch;
        let runner = Runner::new(config);
        assert_eq!(runner.config().mode, RunMode::Batch);
    }

    #[test]
    fn test_runner_new_with_custom_width() {
        let mut config = create_test_config();
        config.width = Some(120);
        let runner = Runner::new(config);
        assert_eq!(runner.formatter().width(), 120);
    }

    #[test]
    fn test_runner_new_with_default_width() {
        let config = create_test_config();
        let runner = Runner::new(config);
        assert_eq!(runner.formatter().width(), 80);
    }

    #[test]
    fn test_runner_new_with_memory_scales() {
        let mut config = create_test_config();
        config.summary_mem_scale = MemoryScale::Gibibytes;
        config.task_mem_scale = MemoryScale::Mebibytes;
        let _runner = Runner::new(config);
        // 验证创建成功即可
    }

    // ==================== sort_processes() 测试 ====================

    #[test]
    fn test_sort_processes_by_cpu_descending() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 默认按 CPU 降序排序
        assert_eq!(processes[0].pid, 500); // 25.0%
        assert_eq!(processes[1].pid, 200); // 20.0%
        assert_eq!(processes[2].pid, 400); // 15.0%
        assert_eq!(processes[3].pid, 100); // 10.0%
        assert_eq!(processes[4].pid, 300); // 5.0%
    }

    #[test]
    fn test_sort_processes_by_cpu_ascending() {
        let mut config = create_test_config();
        config.sort_descending = false;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // CPU 升序排序
        assert_eq!(processes[0].pid, 300); // 5.0%
        assert_eq!(processes[4].pid, 500); // 25.0%
    }

    #[test]
    fn test_sort_processes_by_mem() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Mem;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按内存降序排序
        assert_eq!(processes[0].pid, 300); // 15.0%
        assert_eq!(processes[1].pid, 200); // 10.0%
        assert_eq!(processes[2].pid, 400); // 8.0%
        assert_eq!(processes[3].pid, 100); // 5.0%
        assert_eq!(processes[4].pid, 500); // 3.0%
    }

    #[test]
    fn test_sort_processes_by_pid() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Pid;
        config.sort_descending = false;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按 PID 升序排序
        assert_eq!(processes[0].pid, 100);
        assert_eq!(processes[1].pid, 200);
        assert_eq!(processes[2].pid, 300);
        assert_eq!(processes[3].pid, 400);
        assert_eq!(processes[4].pid, 500);
    }

    #[test]
    fn test_sort_processes_by_pid_descending() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Pid;
        config.sort_descending = true;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按 PID 降序排序
        assert_eq!(processes[0].pid, 500);
        assert_eq!(processes[4].pid, 100);
    }

    #[test]
    fn test_sort_processes_by_user() {
        let mut config = create_test_config();
        config.sort_key = SortKey::User;
        config.sort_descending = false;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按用户名升序排序
        assert!(processes[0].user == "root" || processes[1].user == "root");
        assert!(processes[3].user == "user1" || processes[4].user == "user1");
    }

    #[test]
    fn test_sort_processes_by_command() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Command;
        config.sort_descending = false;
        let runner = Runner::new(config);
        let mut processes = create_test_processes();

        runner.sort_processes(&mut processes);

        // 按命令名升序排序
        assert_eq!(processes[0].command, "process_100");
        assert_eq!(processes[4].command, "process_500");
    }

    #[test]
    fn test_sort_processes_by_time() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Time;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                time: Duration::from_secs(100),
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                time: Duration::from_secs(300),
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                time: Duration::from_secs(200),
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按时间降序排序
        assert_eq!(processes[0].pid, 2); // 300s
        assert_eq!(processes[1].pid, 3); // 200s
        assert_eq!(processes[2].pid, 1); // 100s
    }

    #[test]
    fn test_sort_processes_by_virt() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Virt;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                virt: 1000,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                virt: 3000,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                virt: 2000,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按虚拟内存降序排序
        assert_eq!(processes[0].pid, 2);
        assert_eq!(processes[1].pid, 3);
        assert_eq!(processes[2].pid, 1);
    }

    #[test]
    fn test_sort_processes_by_res() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Res;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                res: 1000,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                res: 3000,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                res: 2000,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按常驻内存降序排序
        assert_eq!(processes[0].pid, 2);
        assert_eq!(processes[1].pid, 3);
        assert_eq!(processes[2].pid, 1);
    }

    #[test]
    fn test_sort_processes_by_shr() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Shr;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                shr: 1000,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                shr: 3000,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                shr: 2000,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按共享内存降序排序
        assert_eq!(processes[0].pid, 2);
        assert_eq!(processes[1].pid, 3);
        assert_eq!(processes[2].pid, 1);
    }

    #[test]
    fn test_sort_processes_by_priority() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Priority;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                priority: 20,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                priority: 10,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                priority: 30,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按优先级降序排序
        assert_eq!(processes[0].pid, 3); // 30
        assert_eq!(processes[1].pid, 1); // 20
        assert_eq!(processes[2].pid, 2); // 10
    }

    #[test]
    fn test_sort_processes_by_nice() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Nice;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                nice: 0,
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                nice: -10,
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                nice: 10,
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按 nice 值降序排序
        assert_eq!(processes[0].pid, 3); // 10
        assert_eq!(processes[1].pid, 1); // 0
        assert_eq!(processes[2].pid, 2); // -10
    }

    #[test]
    fn test_sort_processes_by_state() {
        let mut config = create_test_config();
        config.sort_key = SortKey::State;
        let runner = Runner::new(config);

        let mut processes = vec![
            ProcessInfo {
                state: 'S',
                ..create_test_process(1, "user", 0.0, 0.0)
            },
            ProcessInfo {
                state: 'R',
                ..create_test_process(2, "user", 0.0, 0.0)
            },
            ProcessInfo {
                state: 'Z',
                ..create_test_process(3, "user", 0.0, 0.0)
            },
        ];

        runner.sort_processes(&mut processes);

        // 按状态降序排序
        assert_eq!(processes[0].state, 'Z');
        assert_eq!(processes[1].state, 'S');
        assert_eq!(processes[2].state, 'R');
    }

    #[test]
    fn test_sort_processes_empty_list() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let mut processes: Vec<ProcessInfo> = vec![];

        runner.sort_processes(&mut processes);

        assert!(processes.is_empty());
    }

    #[test]
    fn test_sort_processes_single_element() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let mut processes = vec![create_test_process(100, "user", 10.0, 5.0)];

        runner.sort_processes(&mut processes);

        assert_eq!(processes.len(), 1);
        assert_eq!(processes[0].pid, 100);
    }

    // ==================== filter_processes() 测试 ====================

    #[test]
    fn test_filter_processes_no_filter() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert_eq!(filtered.len(), 5);
    }

    #[test]
    fn test_filter_processes_by_user() {
        let mut config = create_test_config();
        config.user_filter = Some("root".to_string());
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|p| p.user == "root"));
    }

    #[test]
    fn test_filter_processes_by_user_no_match() {
        let mut config = create_test_config();
        config.user_filter = Some("nonexistent".to_string());
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert!(filtered.is_empty());
    }

    #[test]
    fn test_filter_processes_by_any_user() {
        let mut config = create_test_config();
        config.any_user_filter = Some("user1".to_string());
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|p| p.user == "user1"));
    }

    #[test]
    fn test_filter_processes_by_pid() {
        let mut config = create_test_config();
        config.pids = vec![100, 300];
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().any(|p| p.pid == 100));
        assert!(filtered.iter().any(|p| p.pid == 300));
    }

    #[test]
    fn test_filter_processes_by_pid_no_match() {
        let mut config = create_test_config();
        config.pids = vec![999, 888];
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        assert!(filtered.is_empty());
    }

    #[test]
    fn test_filter_processes_combined_filters() {
        let mut config = create_test_config();
        config.user_filter = Some("root".to_string());
        config.pids = vec![100, 200, 400];
        let runner = Runner::new(config);
        let processes = create_test_processes();

        let filtered = runner.filter_processes(processes);

        // 只有 PID 100 和 400 是 root 用户且在 PID 列表中
        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|p| p.user == "root"));
        assert!(filtered.iter().any(|p| p.pid == 100));
        assert!(filtered.iter().any(|p| p.pid == 400));
    }

    #[test]
    fn test_filter_processes_empty_list() {
        let config = create_test_config();
        let runner = Runner::new(config);
        let processes: Vec<ProcessInfo> = vec![];

        let filtered = runner.filter_processes(processes);

        assert!(filtered.is_empty());
    }

    // ==================== run() 方法测试 ====================

    #[test]
    fn test_run_interactive_mode() {
        let config = create_test_config();
        let mut runner = Runner::new(config);

        // 交互模式目前只返回 Ok，所以退出码应该是 0
        let exit_code = runner.run();
        assert_eq!(exit_code, 0);
    }

    // ==================== 配置验证测试 ====================

    #[test]
    fn test_runner_config_preserved() {
        let mut config = create_test_config();
        config.delay = 5.0;
        config.iterations = Some(10);
        config.show_cmdline = true;
        config.secure_mode = true;

        let runner = Runner::new(config);

        assert_eq!(runner.config().delay, 5.0);
        assert_eq!(runner.config().iterations, Some(10));
        assert!(runner.config().show_cmdline);
        assert!(runner.config().secure_mode);
    }

    #[test]
    fn test_runner_sort_key_preserved() {
        let mut config = create_test_config();
        config.sort_key = SortKey::Mem;
        config.sort_descending = false;

        let runner = Runner::new(config);

        assert_eq!(runner.config().sort_key, SortKey::Mem);
        assert!(!runner.config().sort_descending);
    }
}
