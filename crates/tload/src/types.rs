//! 核心类型定义
//!
//! 本模块定义了 tload 命令使用的所有核心数据类型，包括：
//! - 负载历史记录（LoadHistory）
//! - 运行时类型（LoadData, GraphState）
//! - 错误类型（TloadError）

use std::collections::VecDeque;
use std::time::Instant;

/// 负载历史记录
///
/// 存储用于图形显示的历史负载数据，自动管理容量限制。
#[derive(Debug, Clone)]
pub struct LoadHistory {
    /// 历史负载值
    values: VecDeque<f64>,
    /// 最大容量（通常等于终端宽度）
    capacity: usize,
}

impl LoadHistory {
    /// 创建新的负载历史记录
    ///
    /// # 参数
    ///
    /// - `capacity`: 最大容量，通常设置为终端宽度
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::LoadHistory;
    ///
    /// let history = LoadHistory::new(80);
    /// assert_eq!(history.values().len(), 0);
    /// ```
    pub fn new(capacity: usize) -> Self {
        LoadHistory {
            values: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// 添加新的负载值
    ///
    /// 如果历史记录已满，自动移除最旧的值。
    ///
    /// # 参数
    ///
    /// - `value`: 新的负载值
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::LoadHistory;
    ///
    /// let mut history = LoadHistory::new(3);
    /// history.push(1.0);
    /// history.push(2.0);
    /// assert_eq!(history.values().len(), 2);
    /// ```
    pub fn push(&mut self, value: f64) {
        if self.values.len() >= self.capacity {
            self.values.pop_front();
        }
        self.values.push_back(value);
    }

    /// 获取所有历史负载值的引用
    ///
    /// # 返回
    ///
    /// 返回包含所有历史负载值的 VecDeque 引用
    pub fn values(&self) -> &VecDeque<f64> {
        &self.values
    }

    /// 获取最新的负载值
    ///
    /// # 返回
    ///
    /// 返回最新的负载值，如果历史记录为空则返回 0.0
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::LoadHistory;
    ///
    /// let mut history = LoadHistory::new(10);
    /// history.push(1.5);
    /// history.push(2.0);
    /// assert_eq!(history.latest(), 2.0);
    /// ```
    pub fn latest(&self) -> f64 {
        *self.values.back().unwrap_or(&0.0)
    }

    /// 获取历史记录中的最大负载值
    ///
    /// # 返回
    ///
    /// 返回历史记录中的最大值，如果历史记录为空则返回 1.0
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::types::LoadHistory;
    ///
    /// let mut history = LoadHistory::new(10);
    /// history.push(1.5);
    /// history.push(3.0);
    /// history.push(2.0);
    /// assert_eq!(history.max_value(), 3.0);
    /// ```
    pub fn max_value(&self) -> f64 {
        self.values
            .iter()
            .copied()
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap_or(1.0)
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

impl From<crate::collector::CollectorError> for TloadError {
    fn from(err: crate::collector::CollectorError) -> Self {
        TloadError::CollectorError(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    // LoadHistory 测试
    #[test]
    fn test_load_history_new() {
        let history = LoadHistory::new(10);
        assert_eq!(history.values().len(), 0);
        assert_eq!(history.capacity, 10);
    }

    #[test]
    fn test_load_history_push() {
        let mut history = LoadHistory::new(5);
        history.push(1.0);
        history.push(2.0);
        history.push(3.0);
        assert_eq!(history.values().len(), 3);
        assert_eq!(history.latest(), 3.0);
    }

    #[test]
    fn test_load_history_capacity_limit() {
        let mut history = LoadHistory::new(3);
        history.push(1.0);
        history.push(2.0);
        history.push(3.0);
        history.push(4.0);
        assert_eq!(history.values().len(), 3);
        // 应该移除最旧的值（1.0），保留 2.0, 3.0, 4.0
        assert_eq!(history.values()[0], 2.0);
        assert_eq!(history.values()[1], 3.0);
        assert_eq!(history.values()[2], 4.0);
    }

    #[test]
    fn test_load_history_capacity_limit_multiple_pushes() {
        let mut history = LoadHistory::new(3);
        for i in 0..10 {
            history.push(i as f64);
        }
        assert_eq!(history.values().len(), 3);
        // 应该保留最新的 3 个值：7.0, 8.0, 9.0
        assert_eq!(history.values()[0], 7.0);
        assert_eq!(history.values()[1], 8.0);
        assert_eq!(history.values()[2], 9.0);
    }

    #[test]
    fn test_load_history_latest() {
        let mut history = LoadHistory::new(10);
        assert_eq!(history.latest(), 0.0); // 空历史记录返回 0.0

        history.push(1.5);
        assert_eq!(history.latest(), 1.5);

        history.push(2.0);
        assert_eq!(history.latest(), 2.0);
    }

    #[test]
    fn test_load_history_max_value() {
        let mut history = LoadHistory::new(10);
        assert_eq!(history.max_value(), 1.0); // 空历史记录返回 1.0

        history.push(1.5);
        history.push(3.0);
        history.push(2.0);
        assert_eq!(history.max_value(), 3.0);

        history.push(5.5);
        assert_eq!(history.max_value(), 5.5);
    }

    #[test]
    fn test_load_history_max_value_after_capacity_limit() {
        let mut history = LoadHistory::new(3);
        history.push(5.0);
        history.push(2.0);
        history.push(3.0);
        history.push(1.0); // 这会移除 5.0
        assert_eq!(history.max_value(), 3.0); // 最大值应该是 3.0，而不是已移除的 5.0
    }

    #[test]
    fn test_load_history_values() {
        let mut history = LoadHistory::new(5);
        history.push(1.0);
        history.push(2.0);
        history.push(3.0);

        let values = history.values();
        assert_eq!(values.len(), 3);
        assert_eq!(values[0], 1.0);
        assert_eq!(values[1], 2.0);
        assert_eq!(values[2], 3.0);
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
        let load2 = load1;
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
