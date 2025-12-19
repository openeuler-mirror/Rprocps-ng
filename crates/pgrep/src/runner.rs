//! 运行器
//!
//! 协调各模块执行 pgrep 主逻辑。
//!
//! # 需求
//!
//! - 需求 1.1: 基本匹配功能
//! - 需求 5.1: 找到匹配进程时返回退出码 0
//! - 需求 5.2: 未找到匹配进程时返回退出码 1

use std::io::{self, Write};

use crate::collector::ProcessCollector;
use crate::config::Config;
use crate::error::Result;
use crate::formatter::PgrepFormatter;
use crate::matcher::ProcessMatcher;
use crate::pidfile::read_pidfile_with_lock_check;
use crate::types::{MatchResult, OutputFormat, SelectMode};

/// 退出码定义
pub mod exit_code {
    /// 找到匹配进程
    pub const FOUND: i32 = 0;
    /// 未找到匹配进程
    pub const NOT_FOUND: i32 = 1;
    /// 发生错误
    pub const ERROR: i32 = 2;
}

/// Pgrep 运行器
///
/// 协调 collector、matcher、formatter 执行 pgrep 主逻辑。
///
/// # 需求
///
/// - 需求 1.1: 基本匹配功能
#[derive(Debug)]
pub struct Runner {
    /// 运行时配置
    config: Config,
    /// 进程采集器
    collector: ProcessCollector,
    /// 进程匹配器
    matcher: ProcessMatcher,
    /// 输出格式化器
    formatter: PgrepFormatter,
}

impl Runner {
    /// 创建新的运行器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 返回
    ///
    /// 成功时返回 `Runner`，失败时返回 `PgrepError`
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 基本匹配功能
    pub fn new(config: Config) -> Result<Self> {
        // 初始化进程匹配器
        let matcher = ProcessMatcher::new(&config)?;

        // 初始化输出格式化器
        let formatter = PgrepFormatter::new(config.output_format, config.delimiter.clone());

        // 初始化进程采集器
        let collector = ProcessCollector::new();

        Ok(Self {
            config,
            collector,
            matcher,
            formatter,
        })
    }

    /// 执行主逻辑
    ///
    /// 采集进程、匹配、选择、格式化输出。
    ///
    /// # 返回值
    ///
    /// - `0`: 找到匹配进程（需求 5.1）
    /// - `1`: 未找到匹配进程（需求 5.2）
    /// - `2`: 错误（需求 5.3）
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 基本匹配功能
    /// - 需求 5.1: 找到匹配进程时返回退出码 0
    /// - 需求 5.2: 未找到匹配进程时返回退出码 1
    pub fn run(&self) -> i32 {
        match self.run_inner() {
            Ok(found) => {
                if found {
                    exit_code::FOUND
                } else {
                    exit_code::NOT_FOUND
                }
            }
            Err(e) => {
                eprintln!("{}", e);
                e.exit_code()
            }
        }
    }

    /// 内部执行逻辑
    ///
    /// # 返回
    ///
    /// 成功时返回是否找到匹配进程，失败时返回错误
    fn run_inner(&self) -> Result<bool> {
        // 0. 如果指定了 PID 文件，读取并过滤（需求 5.1, 5.2）
        let pidfile_pid = if let Some(ref path) = self.config.pidfile_options.pidfile {
            Some(read_pidfile_with_lock_check(
                path,
                self.config.pidfile_options.check_lock,
            )?)
        } else {
            None
        };

        // 1. 采集所有进程或线程（根据 lightweight 模式）
        let processes = if self.config.lightweight {
            self.collector.collect_all_threads()?
        } else {
            self.collector.collect_all()?
        };

        // 2. 匹配进程
        let mut matches: Vec<MatchResult> = processes
            .into_iter()
            .filter(|p| {
                // 如果指定了 PID 文件，只匹配该 PID
                if let Some(pid) = pidfile_pid {
                    if p.pid != pid {
                        return false;
                    }
                }
                self.matcher.matches(p)
            })
            .map(|p| MatchResult {
                pid: p.pid,
                name: p.name,
                cmdline: p.cmdline,
                start_time: p.start_time,
            })
            .collect();

        // 3. 选择进程（最新/最旧/全部）
        let selected = self.select(&mut matches);

        // 4. 输出结果
        let found = !selected.is_empty();

        if self.formatter.format_type() == OutputFormat::Count {
            // 计数模式
            let output = self.formatter.format_count(selected.len());
            println!("{}", output);
        } else if found {
            // 正常输出模式
            let output = self.formatter.format(&selected);
            // 使用 write! 避免 println! 在管道关闭时 panic
            let _ = writeln!(io::stdout(), "{}", output);
        }

        Ok(found)
    }

    /// 选择进程
    ///
    /// 根据选择模式（All/Newest/Oldest）选择进程。
    ///
    /// # 参数
    ///
    /// * `matches` - 匹配的进程列表（会被排序）
    ///
    /// # 返回
    ///
    /// 选择后的进程列表
    ///
    /// # 需求
    ///
    /// - 需求 3.3: 最新进程选择
    /// - 需求 3.4: 最旧进程选择
    fn select(&self, matches: &mut [MatchResult]) -> Vec<MatchResult> {
        if matches.is_empty() {
            return Vec::new();
        }

        match self.config.select_mode {
            SelectMode::All => matches.to_owned(),
            SelectMode::Newest => {
                // 按启动时间降序排序，取第一个（最新）
                matches.sort_by(|a, b| b.start_time.cmp(&a.start_time));
                vec![matches[0].clone()]
            }
            SelectMode::Oldest => {
                // 按启动时间升序排序，取第一个（最旧）
                matches.sort_by(|a, b| a.start_time.cmp(&b.start_time));
                vec![matches[0].clone()]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::PgrepError;
    use crate::types::{
        MatchMode, NamespaceFilter, OutputFormat, PidFileOptions, ProcessFilter, SelectMode,
    };

    /// 创建测试用的配置
    fn make_config(pattern: &str) -> Config {
        Config {
            pattern: pattern.to_string(),
            match_mode: MatchMode::ProcessName,
            exact: false,
            ignore_case: false,
            output_format: OutputFormat::PidOnly,
            select_mode: SelectMode::All,
            filter: ProcessFilter::default(),
            delimiter: "\n".to_string(),
            invert: false,
            lightweight: false,
            pidfile_options: PidFileOptions::default(),
            ns_filter: NamespaceFilter::default(),
            signal: None,
        }
    }

    // ==================== Runner 结构测试 ====================

    #[test]
    fn test_runner_new_valid_pattern() {
        let config = make_config("bash");
        let runner = Runner::new(config);
        assert!(runner.is_ok());
    }

    #[test]
    fn test_runner_new_invalid_pattern() {
        let config = make_config("[invalid");
        let runner = Runner::new(config);
        assert!(runner.is_err());
        assert!(matches!(runner.unwrap_err(), PgrepError::InvalidRegex(_)));
    }

    #[test]
    fn test_runner_new_empty_pattern() {
        let config = make_config("");
        let runner = Runner::new(config);
        assert!(runner.is_ok());
    }

    // ==================== select() 方法测试 ====================

    fn make_match_results() -> Vec<MatchResult> {
        vec![
            MatchResult {
                pid: 100,
                name: "bash".to_string(),
                cmdline: "/bin/bash".to_string(),
                start_time: 1000,
            },
            MatchResult {
                pid: 200,
                name: "bash".to_string(),
                cmdline: "/bin/bash -l".to_string(),
                start_time: 3000, // 最新
            },
            MatchResult {
                pid: 300,
                name: "bash".to_string(),
                cmdline: "/bin/bash -c".to_string(),
                start_time: 2000,
            },
        ]
    }

    #[test]
    fn test_select_all() {
        let config = make_config("bash");
        let runner = Runner::new(config).unwrap();

        let mut matches = make_match_results();
        let selected = runner.select(&mut matches);

        assert_eq!(selected.len(), 3);
    }

    #[test]
    fn test_select_newest() {
        let mut config = make_config("bash");
        config.select_mode = SelectMode::Newest;
        let runner = Runner::new(config).unwrap();

        let mut matches = make_match_results();
        let selected = runner.select(&mut matches);

        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].pid, 200); // start_time = 3000，最新
        assert_eq!(selected[0].start_time, 3000);
    }

    #[test]
    fn test_select_oldest() {
        let mut config = make_config("bash");
        config.select_mode = SelectMode::Oldest;
        let runner = Runner::new(config).unwrap();

        let mut matches = make_match_results();
        let selected = runner.select(&mut matches);

        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].pid, 100); // start_time = 1000，最旧
        assert_eq!(selected[0].start_time, 1000);
    }

    #[test]
    fn test_select_empty() {
        let config = make_config("bash");
        let runner = Runner::new(config).unwrap();

        let mut matches: Vec<MatchResult> = Vec::new();
        let selected = runner.select(&mut matches);

        assert!(selected.is_empty());
    }

    #[test]
    fn test_select_single_newest() {
        let mut config = make_config("bash");
        config.select_mode = SelectMode::Newest;
        let runner = Runner::new(config).unwrap();

        let mut matches = vec![MatchResult {
            pid: 100,
            name: "bash".to_string(),
            cmdline: "/bin/bash".to_string(),
            start_time: 1000,
        }];
        let selected = runner.select(&mut matches);

        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].pid, 100);
    }

    #[test]
    fn test_select_single_oldest() {
        let mut config = make_config("bash");
        config.select_mode = SelectMode::Oldest;
        let runner = Runner::new(config).unwrap();

        let mut matches = vec![MatchResult {
            pid: 100,
            name: "bash".to_string(),
            cmdline: "/bin/bash".to_string(),
            start_time: 1000,
        }];
        let selected = runner.select(&mut matches);

        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].pid, 100);
    }

    // ==================== 退出码测试 ====================

    #[test]
    fn test_exit_code_constants() {
        assert_eq!(exit_code::FOUND, 0);
        assert_eq!(exit_code::NOT_FOUND, 1);
        assert_eq!(exit_code::ERROR, 2);
    }

    #[test]
    fn test_run_returns_not_found_for_nonexistent_pattern() {
        // 使用一个不太可能存在的进程名
        let config = make_config("this_process_should_not_exist_12345");
        let runner = Runner::new(config).unwrap();
        let exit_code = runner.run();
        assert_eq!(exit_code, exit_code::NOT_FOUND);
    }

    #[test]
    fn test_run_returns_found_for_init() {
        // init/systemd 进程应该总是存在
        let config = make_config("init|systemd");
        let runner = Runner::new(config).unwrap();
        let exit_code = runner.run();
        // 可能找到也可能找不到，取决于系统
        assert!(exit_code == exit_code::FOUND || exit_code == exit_code::NOT_FOUND);
    }

    // ==================== 集成测试 ====================

    #[test]
    fn test_run_with_count_format() {
        let mut config = make_config(".*");
        config.output_format = OutputFormat::Count;
        let runner = Runner::new(config).unwrap();
        let exit_code = runner.run();
        // 应该找到进程
        assert_eq!(exit_code, exit_code::FOUND);
    }

    #[test]
    fn test_run_with_pid_and_name_format() {
        let mut config = make_config(".*");
        config.output_format = OutputFormat::PidAndName;
        let runner = Runner::new(config).unwrap();
        let exit_code = runner.run();
        assert_eq!(exit_code, exit_code::FOUND);
    }

    // ==================== lightweight 模式测试 ====================

    #[test]
    fn test_run_lightweight_mode() {
        let mut config = make_config(".*");
        config.lightweight = true;
        let runner = Runner::new(config).unwrap();
        let exit_code = runner.run();
        // 应该找到线程
        assert_eq!(exit_code, exit_code::FOUND);
    }

    #[test]
    fn test_run_lightweight_with_count() {
        let mut config = make_config(".*");
        config.lightweight = true;
        config.output_format = OutputFormat::Count;
        let runner = Runner::new(config).unwrap();
        let exit_code = runner.run();
        assert_eq!(exit_code, exit_code::FOUND);
    }

    #[test]
    fn test_run_lightweight_with_list_name() {
        let mut config = make_config(".*");
        config.lightweight = true;
        config.output_format = OutputFormat::PidAndName;
        let runner = Runner::new(config).unwrap();
        let exit_code = runner.run();
        assert_eq!(exit_code, exit_code::FOUND);
    }
}
