//! 核心类型定义
//!
//! 本模块定义了 tload 命令使用的所有核心数据类型，包括：
//! - 配置类型（Config）
//! - 运行时类型（LoadData, GraphState）
//! - 错误类型（TloadError）

use std::collections::VecDeque;
use std::time::Instant;

/// tload 命令的配置
///
/// 包含所有命令行选项和运行时配置。
#[derive(Debug, Clone)]
pub struct Config {
    /// 更新延迟（秒），默认为 2.0
    pub delay: f64,

    /// 垂直缩放比例（None 表示自动缩放）
    pub scale: Option<u32>,

    /// TTY 设备路径（None 表示使用标准输出）
    pub tty: Option<String>,
}

impl Config {
    /// 创建一个新的配置实例，使用默认值
    ///
    /// # 默认值
    /// - `delay`: 2.0 秒
    /// - `scale`: None（自动缩放）
    /// - `tty`: None（使用标准输出）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::Config;
    ///
    /// let config = Config::new();
    /// assert_eq!(config.delay, 2.0);
    /// assert_eq!(config.scale, None);
    /// assert_eq!(config.tty, None);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// 验证配置的有效性
    ///
    /// # 验证规则
    /// - `delay` 必须大于 0
    /// - `scale` 如果存在，必须大于 0
    ///
    /// # 返回值
    /// - `Ok(())` - 配置有效
    /// - `Err(String)` - 配置无效，返回错误消息
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::Config;
    ///
    /// let config = Config::new();
    /// assert!(config.validate().is_ok());
    /// ```
    pub fn validate(&self) -> Result<(), String> {
        // 验证 delay > 0
        if self.delay <= 0.0 {
            return Err(format!(
                "Delay must be greater than 0, got {}",
                self.delay
            ));
        }

        if self.delay.is_nan() {
            return Err("Delay cannot be NaN (Not a Number)".to_string());
        }

        if self.delay.is_infinite() {
            return Err("Delay cannot be infinite".to_string());
        }

        // 验证 scale > 0（如果存在）
        if let Some(scale) = self.scale {
            if scale == 0 {
                return Err("Scale must be greater than 0".to_string());
            }
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            delay: 2.0,
            scale: None,
            tty: None,
        }
    }
}

/// 系统负载数据
///
/// 包含从 `/proc/loadavg` 读取的负载平均值。
#[derive(Debug, Clone, Copy)]
pub struct LoadData {
    /// 1分钟负载平均值
    pub one_min: f64,

    /// 5分钟负载平均值
    pub five_min: f64,

    /// 15分钟负载平均值
    pub fifteen_min: f64,

    /// 采集时间戳
    pub timestamp: Instant,
}

impl LoadData {
    /// 创建新的负载数据
    ///
    /// # 参数
    ///
    /// - `one_min`: 1分钟负载平均值
    /// - `five_min`: 5分钟负载平均值
    /// - `fifteen_min`: 15分钟负载平均值
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::LoadData;
    ///
    /// let load = LoadData::new(1.5, 1.2, 1.0);
    /// assert_eq!(load.one_min, 1.5);
    /// ```
    pub fn new(one_min: f64, five_min: f64, fifteen_min: f64) -> Self {
        Self {
            one_min,
            five_min,
            fifteen_min,
            timestamp: Instant::now(),
        }
    }
}

/// 图形显示状态
///
/// 管理历史负载数据和图形渲染状态。
#[derive(Debug)]
pub struct GraphState {
    /// 历史负载数据（用于绘制图形）
    pub history: VecDeque<LoadData>,

    /// 最大历史记录数（基于终端宽度）
    pub max_history: usize,

    /// 当前缩放比例
    pub scale: f64,

    /// 终端尺寸（宽度，高度）
    pub terminal_size: (u16, u16),
}

impl GraphState {
    /// 创建新的图形状态
    ///
    /// # 参数
    ///
    /// - `terminal_size`: 终端尺寸（宽度，高度）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::GraphState;
    ///
    /// let state = GraphState::new((80, 24));
    /// assert_eq!(state.terminal_size, (80, 24));
    /// assert_eq!(state.max_history, 80);
    /// ```
    pub fn new(terminal_size: (u16, u16)) -> Self {
        Self {
            history: VecDeque::new(),
            max_history: terminal_size.0 as usize,
            scale: 1.0,
            terminal_size,
        }
    }

    /// 更新终端尺寸
    ///
    /// # 参数
    ///
    /// - `size`: 新的终端尺寸（宽度，高度）
    pub fn update_terminal_size(&mut self, size: (u16, u16)) {
        self.terminal_size = size;
        self.max_history = size.0 as usize;

        // 如果历史数据超过新的最大值，移除旧数据
        while self.history.len() > self.max_history {
            self.history.pop_front();
        }
    }

    /// 添加新的负载数据
    ///
    /// # 参数
    ///
    /// - `load`: 新的负载数据
    pub fn add_load(&mut self, load: LoadData) {
        self.history.push_back(load);

        // 如果超过最大历史记录数，移除最旧的数据
        if self.history.len() > self.max_history {
            self.history.pop_front();
        }
    }
}

/// tload 命令的错误类型
///
/// 统一的错误处理机制，涵盖所有可能的错误情况。
#[derive(Debug)]
pub enum TloadError {
    /// 负载数据收集错误
    CollectorError(String),

    /// 图形渲染错误
    RendererError(String),

    /// 终端操作错误
    TerminalError(String),

    /// 配置错误
    ConfigError(String),

    /// I/O 错误
    IoError(std::io::Error),
}

impl std::fmt::Display for TloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TloadError::CollectorError(msg) => write!(f, "Collector error: {}", msg),
            TloadError::RendererError(msg) => write!(f, "Renderer error: {}", msg),
            TloadError::TerminalError(msg) => write!(f, "Terminal error: {}", msg),
            TloadError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            TloadError::IoError(err) => write!(f, "I/O error: {}", err),
        }
    }
}

impl std::error::Error for TloadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TloadError::IoError(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for TloadError {
    fn from(err: std::io::Error) -> Self {
        TloadError::IoError(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    // Config 测试
    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.delay, 2.0);
        assert_eq!(config.scale, None);
        assert_eq!(config.tty, None);
    }

    #[test]
    fn test_config_new() {
        let config = Config::new();
        assert_eq!(config.delay, 2.0);
        assert_eq!(config.scale, None);
        assert_eq!(config.tty, None);
    }

    #[test]
    fn test_config_validate_valid() {
        let config = Config::new();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validate_invalid_delay_zero() {
        let mut config = Config::new();
        config.delay = 0.0;
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_config_validate_invalid_delay_negative() {
        let mut config = Config::new();
        config.delay = -1.0;
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("greater than 0"));
    }

    #[test]
    fn test_config_validate_invalid_delay_nan() {
        let mut config = Config::new();
        config.delay = f64::NAN;
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("NaN"));
    }

    #[test]
    fn test_config_validate_invalid_delay_infinite() {
        let mut config = Config::new();
        config.delay = f64::INFINITY;
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("infinite"));
    }

    #[test]
    fn test_config_validate_invalid_scale_zero() {
        let mut config = Config::new();
        config.scale = Some(0);
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Scale"));
    }

    #[test]
    fn test_config_validate_valid_scale() {
        let mut config = Config::new();
        config.scale = Some(5);
        assert!(config.validate().is_ok());
    }

    // LoadData 测试
    #[test]
    fn test_load_data_new() {
        let load = LoadData::new(1.5, 1.2, 1.0);
        assert_eq!(load.one_min, 1.5);
        assert_eq!(load.five_min, 1.2);
        assert_eq!(load.fifteen_min, 1.0);
    }

    #[test]
    fn test_load_data_clone() {
        let load1 = LoadData::new(1.5, 1.2, 1.0);
        let load2 = load1.clone();
        assert_eq!(load1.one_min, load2.one_min);
        assert_eq!(load1.five_min, load2.five_min);
        assert_eq!(load1.fifteen_min, load2.fifteen_min);
    }

    #[test]
    fn test_load_data_copy() {
        let load1 = LoadData::new(1.5, 1.2, 1.0);
        let load2 = load1;
        assert_eq!(load1.one_min, load2.one_min);
    }

    // GraphState 测试
    #[test]
    fn test_graph_state_new() {
        let state = GraphState::new((80, 24));
        assert_eq!(state.terminal_size, (80, 24));
        assert_eq!(state.max_history, 80);
        assert_eq!(state.history.len(), 0);
        assert_eq!(state.scale, 1.0);
    }

    #[test]
    fn test_graph_state_add_load() {
        let mut state = GraphState::new((80, 24));
        let load = LoadData::new(1.5, 1.2, 1.0);
        state.add_load(load);
        assert_eq!(state.history.len(), 1);
    }

    #[test]
    fn test_graph_state_max_history() {
        let mut state = GraphState::new((5, 24));
        for i in 0..10 {
            let load = LoadData::new(i as f64, 0.0, 0.0);
            state.add_load(load);
        }
        assert_eq!(state.history.len(), 5);
        // 应该保留最新的5个
        assert_eq!(state.history[0].one_min, 5.0);
        assert_eq!(state.history[4].one_min, 9.0);
    }

    #[test]
    fn test_graph_state_update_terminal_size() {
        let mut state = GraphState::new((80, 24));
        for i in 0..10 {
            let load = LoadData::new(i as f64, 0.0, 0.0);
            state.add_load(load);
        }
        assert_eq!(state.history.len(), 10);

        // 缩小终端尺寸
        state.update_terminal_size((5, 24));
        assert_eq!(state.terminal_size, (5, 24));
        assert_eq!(state.max_history, 5);
        assert_eq!(state.history.len(), 5);
    }

    // TloadError 测试
    #[test]
    fn test_tload_error_display() {
        let err = TloadError::CollectorError("test error".to_string());
        let display = format!("{}", err);
        assert!(display.contains("Collector error"));
        assert!(display.contains("test error"));
    }

    #[test]
    fn test_tload_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let tload_err: TloadError = io_err.into();
        match tload_err {
            TloadError::IoError(_) => (),
            _ => panic!("Expected IoError variant"),
        }
    }

    #[test]
    fn test_tload_error_source() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let tload_err = TloadError::IoError(io_err);
        assert!(tload_err.source().is_some());

        let config_err = TloadError::ConfigError("test".to_string());
        assert!(config_err.source().is_none());
    }
}