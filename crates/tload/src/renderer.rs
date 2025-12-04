//! 图形渲染
//!
//! 本模块负责将负载数据渲染为 ASCII 图形。
//! 主要功能：
//! - 管理图形状态和历史数据
//! - 计算缩放比例（自动或手动）
//! - 渲染 ASCII 图形

use crate::types::{GraphState, LoadData};

/// 渲染配置
///
/// 控制图形渲染的行为。
#[derive(Debug, Clone)]
pub struct RenderConfig {
    /// 缩放比例（如果为 None，使用自动缩放）
    pub scale: Option<f64>,
    
    /// 是否使用自动缩放
    pub use_auto_scale: bool,
}

impl RenderConfig {
    /// 创建新的渲染配置
    ///
    /// # 参数
    ///
    /// - `scale`: 手动缩放比例（None 表示自动缩放）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::RenderConfig;
    ///
    /// // 自动缩放
    /// let config = RenderConfig::new(None);
    /// assert!(config.use_auto_scale);
    ///
    /// // 手动缩放
    /// let config = RenderConfig::new(Some(2.0));
    /// assert!(!config.use_auto_scale);
    /// ```
    pub fn new(scale: Option<f64>) -> Self {
        Self {
            scale,
            use_auto_scale: scale.is_none(),
        }
    }
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self::new(None)
    }
}

/// 图形渲染器
///
/// 负责管理图形状态并渲染 ASCII 图形。
///
/// # 示例
///
/// ```no_run
/// use tload::renderer::{GraphRenderer, RenderConfig};
/// use tload::types::LoadData;
///
/// let config = RenderConfig::new(None);
/// let mut renderer = GraphRenderer::new(config, (80, 24));
///
/// // 添加负载数据
/// let load = LoadData::new(1.5, 1.2, 1.0);
/// renderer.update(load);
/// ```
pub struct GraphRenderer {
    /// 图形状态
    state: GraphState,
    
    /// 渲染配置
    config: RenderConfig,
}

impl GraphRenderer {
    /// 创建新的图形渲染器
    ///
    /// # 参数
    ///
    /// - `config`: 渲染配置
    /// - `terminal_size`: 终端尺寸（宽度，高度）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    ///
    /// let config = RenderConfig::new(None);
    /// let renderer = GraphRenderer::new(config, (80, 24));
    /// ```
    pub fn new(config: RenderConfig, terminal_size: (u16, u16)) -> Self {
        Self {
            state: GraphState::new(terminal_size),
            config,
        }
    }

    /// 更新负载数据
    ///
    /// 添加新的负载数据到历史记录中。
    ///
    /// # 参数
    ///
    /// - `load_data`: 新的负载数据
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    /// use tload::types::LoadData;
    ///
    /// let config = RenderConfig::new(None);
    /// let mut renderer = GraphRenderer::new(config, (80, 24));
    ///
    /// let load = LoadData::new(1.5, 1.2, 1.0);
    /// renderer.update(load);
    /// ```
    pub fn update(&mut self, load_data: LoadData) {
        self.state.add_load(load_data);
    }

    /// 更新终端尺寸
    ///
    /// 当终端大小改变时调用此方法。
    ///
    /// # 参数
    ///
    /// - `size`: 新的终端尺寸（宽度，高度）
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    ///
    /// let config = RenderConfig::new(None);
    /// let mut renderer = GraphRenderer::new(config, (80, 24));
    ///
    /// // 终端大小改变
    /// renderer.update_terminal_size((100, 30));
    /// ```
    pub fn update_terminal_size(&mut self, size: (u16, u16)) {
        self.state.update_terminal_size(size);
    }

    /// 获取当前图形状态的引用
    ///
    /// # 返回值
    ///
    /// 返回图形状态的不可变引用
    pub fn state(&self) -> &GraphState {
        &self.state
    }

    /// 获取当前渲染配置的引用
    ///
    /// # 返回值
    ///
    /// 返回渲染配置的不可变引用
    pub fn config(&self) -> &RenderConfig {
        &self.config
    }

    /// 获取历史数据数量
    ///
    /// # 返回值
    ///
    /// 返回当前历史记录中的数据点数量
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    /// use tload::types::LoadData;
    ///
    /// let config = RenderConfig::new(None);
    /// let mut renderer = GraphRenderer::new(config, (80, 24));
    ///
    /// assert_eq!(renderer.history_len(), 0);
    ///
    /// let load = LoadData::new(1.5, 1.2, 1.0);
    /// renderer.update(load);
    /// assert_eq!(renderer.history_len(), 1);
    /// ```
    pub fn history_len(&self) -> usize {
        self.state.history.len()
    }

    /// 检查历史记录是否为空
    ///
    /// # 返回值
    ///
    /// - `true`: 历史记录为空
    /// - `false`: 历史记录不为空
    pub fn is_empty(&self) -> bool {
        self.state.history.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_config_new_auto_scale() {
        let config = RenderConfig::new(None);
        assert!(config.use_auto_scale);
        assert!(config.scale.is_none());
    }

    #[test]
    fn test_render_config_new_manual_scale() {
        let config = RenderConfig::new(Some(2.0));
        assert!(!config.use_auto_scale);
        assert_eq!(config.scale, Some(2.0));
    }

    #[test]
    fn test_render_config_default() {
        let config = RenderConfig::default();
        assert!(config.use_auto_scale);
        assert!(config.scale.is_none());
    }

    #[test]
    fn test_graph_renderer_new() {
        let config = RenderConfig::new(None);
        let renderer = GraphRenderer::new(config, (80, 24));
        
        assert_eq!(renderer.state().terminal_size, (80, 24));
        assert_eq!(renderer.state().max_history, 80);
        assert!(renderer.is_empty());
    }

    #[test]
    fn test_graph_renderer_update() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        assert_eq!(renderer.history_len(), 0);
        
        let load = LoadData::new(1.5, 1.2, 1.0);
        renderer.update(load);
        
        assert_eq!(renderer.history_len(), 1);
        assert!(!renderer.is_empty());
    }

    #[test]
    fn test_graph_renderer_update_multiple() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        for i in 0..10 {
            let load = LoadData::new(i as f64, i as f64, i as f64);
            renderer.update(load);
        }
        
        assert_eq!(renderer.history_len(), 10);
    }

    #[test]
    fn test_graph_renderer_update_max_history() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (10, 24));
        
        // 添加超过最大历史数的数据
        for i in 0..20 {
            let load = LoadData::new(i as f64, i as f64, i as f64);
            renderer.update(load);
        }
        
        // 应该只保留最新的 10 个
        assert_eq!(renderer.history_len(), 10);
    }

    #[test]
    fn test_graph_renderer_update_terminal_size() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        assert_eq!(renderer.state().terminal_size, (80, 24));
        assert_eq!(renderer.state().max_history, 80);
        
        renderer.update_terminal_size((100, 30));
        
        assert_eq!(renderer.state().terminal_size, (100, 30));
        assert_eq!(renderer.state().max_history, 100);
    }

    #[test]
    fn test_graph_renderer_update_terminal_size_shrink() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        // 添加一些数据
        for i in 0..50 {
            let load = LoadData::new(i as f64, i as f64, i as f64);
            renderer.update(load);
        }
        
        assert_eq!(renderer.history_len(), 50);
        
        // 缩小终端
        renderer.update_terminal_size((30, 20));
        
        // 历史数据应该被截断
        assert_eq!(renderer.history_len(), 30);
    }

    #[test]
    fn test_graph_renderer_state_access() {
        let config = RenderConfig::new(None);
        let renderer = GraphRenderer::new(config, (80, 24));
        
        let state = renderer.state();
        assert_eq!(state.terminal_size, (80, 24));
    }

    #[test]
    fn test_graph_renderer_config_access() {
        let config = RenderConfig::new(Some(3.0));
        let renderer = GraphRenderer::new(config, (80, 24));
        
        let cfg = renderer.config();
        assert_eq!(cfg.scale, Some(3.0));
        assert!(!cfg.use_auto_scale);
    }

    #[test]
    fn test_graph_renderer_is_empty() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        assert!(renderer.is_empty());
        
        let load = LoadData::new(1.0, 1.0, 1.0);
        renderer.update(load);
        
        assert!(!renderer.is_empty());
    }

    #[test]
    fn test_graph_renderer_with_different_sizes() {
        let config = RenderConfig::new(None);
        
        let renderer1 = GraphRenderer::new(config.clone(), (40, 20));
        assert_eq!(renderer1.state().max_history, 40);
        
        let renderer2 = GraphRenderer::new(config, (120, 30));
        assert_eq!(renderer2.state().max_history, 120);
    }
}