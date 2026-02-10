//! 动态命令结果类型
//!
//! 定义动态命令执行结果、配置和错误类型

use std::fmt;
use std::time::{Duration, Instant};

/// 单次输出迭代
#[derive(Debug, Clone)]
pub struct OutputIteration {
    /// 迭代序号（从0开始）
    pub index: usize,
    /// 捕获时间戳
    pub timestamp: Instant,
    /// 原始输出内容（包括ANSI转义序列）
    pub raw_output: String,
    /// 解析后的屏幕状态（去除ANSI序列后）
    pub parsed_output: String,
}

impl OutputIteration {
    /// 创建新的输出迭代
    pub fn new(index: usize, timestamp: Instant, raw_output: String, parsed_output: String) -> Self {
        Self {
            index,
            timestamp,
            raw_output,
            parsed_output,
        }
    }
}

/// 动态命令执行结果
#[derive(Debug, Clone)]
pub struct DynamicCommandResult {
    /// 所有捕获的输出迭代
    pub iterations: Vec<OutputIteration>,
    /// 命令退出码（如果命令正常退出）
    pub exit_code: Option<i32>,
    /// 捕获是否因超时而终止
    pub timed_out: bool,
    /// 捕获是否因达到最大迭代次数而终止
    pub max_iterations_reached: bool,
    /// 总捕获时长
    pub total_duration: Duration,
}

impl DynamicCommandResult {
    /// 创建新的动态命令结果
    pub fn new() -> Self {
        Self {
            iterations: Vec::new(),
            exit_code: None,
            timed_out: false,
            max_iterations_reached: false,
            total_duration: Duration::from_secs(0),
        }
    }

    /// 添加一次输出迭代
    pub fn add_iteration(&mut self, raw_output: String, parsed_output: String) {
        let index = self.iterations.len();
        let timestamp = Instant::now();
        self.iterations.push(OutputIteration::new(
            index,
            timestamp,
            raw_output,
            parsed_output,
        ));
    }

    /// 获取迭代次数
    pub fn iteration_count(&self) -> usize {
        self.iterations.len()
    }

    /// 获取指定索引的迭代
    pub fn get_iteration(&self, index: usize) -> Option<&OutputIteration> {
        self.iterations.get(index)
    }

    /// 清理内存缓冲区，释放资源
    pub fn cleanup(&mut self) {
        self.iterations.clear();
        self.iterations.shrink_to_fit();
    }
}

impl Drop for DynamicCommandResult {
    fn drop(&mut self) {
        // 确保内存被释放
        self.cleanup();
    }
}

impl Default for DynamicCommandResult {
    fn default() -> Self {
        Self::new()
    }
}

/// 捕获配置
#[derive(Debug, Clone)]
pub struct CaptureConfig {
    /// 最大捕获时长
    pub max_duration: Duration,
    /// 最大迭代次数（None表示无限制）
    pub max_iterations: Option<usize>,
    /// 总超时时间（包括启动和捕获）
    pub timeout: Duration,
    /// 迭代间隔检测超时
    pub iteration_timeout: Duration,
}

/// 默认配置常量
pub mod defaults {
    use std::time::Duration;

    /// 默认最大捕获时长：5秒
    pub const MAX_DURATION: Duration = Duration::from_secs(5);

    /// 默认最大迭代次数：10次
    pub const MAX_ITERATIONS: usize = 10;

    /// 默认总超时时间：10秒
    pub const TIMEOUT: Duration = Duration::from_secs(10);

    /// 默认迭代间隔超时：2秒
    pub const ITERATION_TIMEOUT: Duration = Duration::from_secs(2);
}

impl CaptureConfig {
    /// 创建新的捕获配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置最大捕获时长
    pub fn with_max_duration(mut self, duration: Duration) -> Self {
        self.max_duration = duration;
        self
    }

    /// 设置最大迭代次数
    pub fn with_max_iterations(mut self, count: Option<usize>) -> Self {
        self.max_iterations = count;
        self
    }

    /// 设置总超时时间
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// 设置迭代间隔超时
    pub fn with_iteration_timeout(mut self, timeout: Duration) -> Self {
        self.iteration_timeout = timeout;
        self
    }
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            max_duration: defaults::MAX_DURATION,
            max_iterations: Some(defaults::MAX_ITERATIONS),
            timeout: defaults::TIMEOUT,
            iteration_timeout: defaults::ITERATION_TIMEOUT,
        }
    }
}

/// 比较选项
#[derive(Debug, Clone)]
pub struct ComparisonOptions {
    /// 是否忽略时间戳差异
    pub ignore_timestamps: bool,
    /// 是否规范化空白字符
    pub normalize_whitespace: bool,
    /// 是否规范化环境特定数据（主机名、用户名、PID等）
    pub normalize_environment_data: bool,
    /// 自定义规范化函数
    pub custom_normalizer: Option<fn(&str) -> String>,
}

impl ComparisonOptions {
    /// 创建新的比较选项
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置是否忽略时间戳
    pub fn with_ignore_timestamps(mut self, ignore: bool) -> Self {
        self.ignore_timestamps = ignore;
        self
    }

    /// 设置是否规范化空白字符
    pub fn with_normalize_whitespace(mut self, normalize: bool) -> Self {
        self.normalize_whitespace = normalize;
        self
    }

    /// 设置是否规范化环境特定数据
    pub fn with_normalize_environment_data(mut self, normalize: bool) -> Self {
        self.normalize_environment_data = normalize;
        self
    }

    /// 设置自定义规范化函数
    pub fn with_custom_normalizer(mut self, normalizer: fn(&str) -> String) -> Self {
        self.custom_normalizer = Some(normalizer);
        self
    }
}

impl Default for ComparisonOptions {
    fn default() -> Self {
        Self {
            ignore_timestamps: true,
            normalize_whitespace: false,
            normalize_environment_data: false,
            custom_normalizer: None,
        }
    }
}

/// 动态命令错误类型
#[derive(Debug, Clone)]
pub enum DynamicCommandError {
    /// 命令启动失败
    FailedToStart(String),
    /// 命令执行超时
    Timeout,
    /// 命令意外退出
    UnexpectedExit {
        exit_code: i32,
        partial_output: Vec<OutputIteration>,
    },
    /// 输出解析失败
    ParseError { raw_output: String, error: String },
    /// PTY创建失败
    PtyError(String),
    /// I/O错误
    IoError(String),
}

impl fmt::Display for DynamicCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DynamicCommandError::FailedToStart(msg) => {
                write!(f, "命令启动失败: {}", msg)
            }
            DynamicCommandError::Timeout => {
                write!(f, "命令执行超时")
            }
            DynamicCommandError::UnexpectedExit {
                exit_code,
                partial_output,
            } => {
                write!(
                    f,
                    "命令意外退出 (退出码: {}, 已捕获 {} 次迭代)",
                    exit_code,
                    partial_output.len()
                )
            }
            DynamicCommandError::ParseError { raw_output, error } => {
                write!(
                    f,
                    "输出解析失败: {} (原始输出长度: {} 字节)",
                    error,
                    raw_output.len()
                )
            }
            DynamicCommandError::PtyError(msg) => {
                write!(f, "PTY创建失败: {}", msg)
            }
            DynamicCommandError::IoError(msg) => {
                write!(f, "I/O错误: {}", msg)
            }
        }
    }
}

impl std::error::Error for DynamicCommandError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_iteration_new() {
        let timestamp = Instant::now();
        let iteration = OutputIteration::new(
            0,
            timestamp,
            "raw".to_string(),
            "parsed".to_string(),
        );
        assert_eq!(iteration.index, 0);
        assert_eq!(iteration.raw_output, "raw");
        assert_eq!(iteration.parsed_output, "parsed");
    }

    #[test]
    fn test_dynamic_command_result_new() {
        let result = DynamicCommandResult::new();
        assert_eq!(result.iterations.len(), 0);
        assert_eq!(result.exit_code, None);
        assert!(!result.timed_out);
        assert!(!result.max_iterations_reached);
    }

    #[test]
    fn test_dynamic_command_result_add_iteration() {
        let mut result = DynamicCommandResult::new();
        result.add_iteration("raw1".to_string(), "parsed1".to_string());
        result.add_iteration("raw2".to_string(), "parsed2".to_string());

        assert_eq!(result.iteration_count(), 2);
        assert_eq!(result.iterations[0].index, 0);
        assert_eq!(result.iterations[1].index, 1);
        assert_eq!(result.iterations[0].raw_output, "raw1");
        assert_eq!(result.iterations[1].raw_output, "raw2");
    }

    #[test]
    fn test_dynamic_command_result_get_iteration() {
        let mut result = DynamicCommandResult::new();
        result.add_iteration("raw".to_string(), "parsed".to_string());

        let iteration = result.get_iteration(0);
        assert!(iteration.is_some());
        assert_eq!(iteration.unwrap().raw_output, "raw");

        let missing = result.get_iteration(1);
        assert!(missing.is_none());
    }

    #[test]
    fn test_capture_config_default() {
        let config = CaptureConfig::default();
        assert_eq!(config.max_duration, defaults::MAX_DURATION);
        assert_eq!(config.max_iterations, Some(defaults::MAX_ITERATIONS));
        assert_eq!(config.timeout, defaults::TIMEOUT);
        assert_eq!(config.iteration_timeout, defaults::ITERATION_TIMEOUT);
    }

    #[test]
    fn test_capture_config_builder() {
        let config = CaptureConfig::new()
            .with_max_duration(Duration::from_secs(3))
            .with_max_iterations(Some(5))
            .with_timeout(Duration::from_secs(15))
            .with_iteration_timeout(Duration::from_secs(1));

        assert_eq!(config.max_duration, Duration::from_secs(3));
        assert_eq!(config.max_iterations, Some(5));
        assert_eq!(config.timeout, Duration::from_secs(15));
        assert_eq!(config.iteration_timeout, Duration::from_secs(1));
    }

    #[test]
    fn test_comparison_options_default() {
        let options = ComparisonOptions::default();
        assert!(options.ignore_timestamps);
        assert!(!options.normalize_whitespace);
        assert!(!options.normalize_environment_data);
        assert!(options.custom_normalizer.is_none());
    }

    #[test]
    fn test_comparison_options_builder() {
        fn custom_norm(s: &str) -> String {
            s.to_uppercase()
        }

        let options = ComparisonOptions::new()
            .with_ignore_timestamps(false)
            .with_normalize_whitespace(true)
            .with_normalize_environment_data(true)
            .with_custom_normalizer(custom_norm);

        assert!(!options.ignore_timestamps);
        assert!(options.normalize_whitespace);
        assert!(options.normalize_environment_data);
        assert!(options.custom_normalizer.is_some());
    }

    #[test]
    fn test_dynamic_command_error_display() {
        let err = DynamicCommandError::FailedToStart("binary not found".to_string());
        assert!(err.to_string().contains("命令启动失败"));
        assert!(err.to_string().contains("binary not found"));

        let err = DynamicCommandError::Timeout;
        assert!(err.to_string().contains("超时"));

        let err = DynamicCommandError::UnexpectedExit {
            exit_code: 1,
            partial_output: vec![],
        };
        assert!(err.to_string().contains("意外退出"));
        assert!(err.to_string().contains("1"));

        let err = DynamicCommandError::ParseError {
            raw_output: "test".to_string(),
            error: "invalid sequence".to_string(),
        };
        assert!(err.to_string().contains("解析失败"));
        assert!(err.to_string().contains("invalid sequence"));

        let err = DynamicCommandError::PtyError("pty allocation failed".to_string());
        assert!(err.to_string().contains("PTY"));
        assert!(err.to_string().contains("pty allocation failed"));

        let err = DynamicCommandError::IoError("read failed".to_string());
        assert!(err.to_string().contains("I/O"));
        assert!(err.to_string().contains("read failed"));
    }

    #[test]
    fn test_dynamic_command_error_is_error() {
        let err = DynamicCommandError::Timeout;
        let _: &dyn std::error::Error = &err;
    }

    #[test]
    fn test_dynamic_command_result_cleanup() {
        let mut result = DynamicCommandResult::new();
        
        // 添加大量迭代
        for i in 0..100 {
            result.add_iteration(
                format!("raw output {}", i),
                format!("parsed output {}", i),
            );
        }
        
        // 清理
        result.cleanup();
        
        // 验证迭代已清空且容量已收缩
        assert_eq!(result.iterations.len(), 0);
        assert_eq!(result.iterations.capacity(), 0);
    }

    #[test]
    fn test_dynamic_command_result_drop_calls_cleanup() {
        let mut result = DynamicCommandResult::new();
        
        // 添加迭代
        for i in 0..50 {
            result.add_iteration(
                format!("raw {}", i),
                format!("parsed {}", i),
            );
        }
        
        // Drop会自动调用cleanup
        drop(result);
        
        // 测试通过表示没有panic或内存泄漏
    }
}
