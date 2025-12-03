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

    /// 查找历史数据中的最大负载值
    ///
    /// # 返回值
    ///
    /// 返回历史数据中 1 分钟负载的最大值。
    /// 如果历史为空，返回 1.0 作为默认值。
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
    /// renderer.update(LoadData::new(1.5, 1.2, 1.0));
    /// renderer.update(LoadData::new(2.3, 1.8, 1.5));
    /// renderer.update(LoadData::new(1.8, 1.5, 1.2));
    ///
    /// assert_eq!(renderer.find_max_load(), 2.3);
    /// ```
    pub fn find_max_load(&self) -> f64 {
        self.state
            .history
            .iter()
            .map(|load| load.one_min)
            .fold(1.0, f64::max)
    }

    /// 计算当前的缩放比例
    ///
    /// 根据配置决定使用自动缩放还是手动缩放。
    ///
    /// # 自动缩放
    ///
    /// 自动缩放基于历史数据中的最大负载和终端高度：
    /// ```text
    /// scale = max_load / (terminal_height - 2)
    /// ```
    ///
    /// 其中 `-2` 是为了留出顶部和底部的边距。
    ///
    /// # 手动缩放
    ///
    /// 如果配置中指定了缩放值，则直接使用该值。
    ///
    /// # 返回值
    ///
    /// 返回计算得到的缩放比例
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    /// use tload::types::LoadData;
    ///
    /// // 自动缩放
    /// let config = RenderConfig::new(None);
    /// let mut renderer = GraphRenderer::new(config, (80, 24));
    /// renderer.update(LoadData::new(4.4, 3.0, 2.0));
    ///
    /// let scale = renderer.calculate_scale();
    /// assert!(scale > 0.0);
    ///
    /// // 手动缩放
    /// let config = RenderConfig::new(Some(2.0));
    /// let renderer = GraphRenderer::new(config, (80, 24));
    /// assert_eq!(renderer.calculate_scale(), 2.0);
    /// ```
    pub fn calculate_scale(&self) -> f64 {
        if let Some(manual_scale) = self.config.scale {
            // 手动缩放：使用配置的值
            manual_scale
        } else {
            // 自动缩放：基于最大负载和终端高度
            let max_load = self.find_max_load();
            let terminal_height = self.state.terminal_size.1 as f64;
            
            // 留出 2 行的边距（顶部和底部）
            let available_height = (terminal_height - 2.0).max(1.0);
            
            // 计算缩放比例
            let scale = max_load / available_height;
            
            // 确保缩放比例至少为一个很小的正数，避免除零
            scale.max(0.01)
        }
    }

    /// 将负载值转换为图形高度
    ///
    /// 根据当前的缩放比例，将负载值转换为对应的图形高度（字符行数）。
    ///
    /// # 参数
    ///
    /// - `load`: 负载值
    ///
    /// # 返回值
    ///
    /// 返回对应的图形高度，限制在终端高度范围内
    ///
    /// # 计算公式
    ///
    /// ```text
    /// height = round(load / scale)
    /// height = min(height, terminal_height - 1)
    /// ```
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    ///
    /// let config = RenderConfig::new(Some(1.0));
    /// let renderer = GraphRenderer::new(config, (80, 24));
    ///
    /// assert_eq!(renderer.calculate_height(5.0), 5);
    /// assert_eq!(renderer.calculate_height(2.3), 2);
    /// assert_eq!(renderer.calculate_height(0.0), 0);
    /// ```
    pub fn calculate_height(&self, load: f64) -> usize {
        let scale = self.calculate_scale();
        
        // 计算高度
        let height = (load / scale).round() as usize;
        
        // 限制高度不超过终端高度（留出 1 行）
        let max_height = (self.state.terminal_size.1 as usize).saturating_sub(1);
        
        height.min(max_height)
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

    // 缩放计算测试
    #[test]
    fn test_find_max_load_empty() {
        let config = RenderConfig::new(None);
        let renderer = GraphRenderer::new(config, (80, 24));
        
        // 空历史应该返回默认值 1.0
        assert_eq!(renderer.find_max_load(), 1.0);
    }

    #[test]
    fn test_find_max_load_single() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        renderer.update(LoadData::new(2.5, 2.0, 1.5));
        assert_eq!(renderer.find_max_load(), 2.5);
    }

    #[test]
    fn test_find_max_load_multiple() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        renderer.update(LoadData::new(1.5, 1.2, 1.0));
        renderer.update(LoadData::new(3.2, 2.8, 2.5));
        renderer.update(LoadData::new(2.1, 1.9, 1.7));
        renderer.update(LoadData::new(4.5, 3.5, 3.0));
        renderer.update(LoadData::new(2.8, 2.3, 2.0));
        
        assert_eq!(renderer.find_max_load(), 4.5);
    }

    #[test]
    fn test_find_max_load_zero() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        renderer.update(LoadData::new(0.0, 0.0, 0.0));
        // 即使负载为 0，也应该返回至少 1.0
        assert_eq!(renderer.find_max_load(), 1.0);
    }

    #[test]
    fn test_calculate_scale_manual() {
        let config = RenderConfig::new(Some(2.5));
        let renderer = GraphRenderer::new(config, (80, 24));
        
        // 手动缩放应该返回配置的值
        assert_eq!(renderer.calculate_scale(), 2.5);
    }

    #[test]
    fn test_calculate_scale_auto_empty() {
        let config = RenderConfig::new(None);
        let renderer = GraphRenderer::new(config, (80, 24));
        
        // 自动缩放，空历史
        let scale = renderer.calculate_scale();
        // scale = 1.0 / (24 - 2) = 1.0 / 22 ≈ 0.045
        assert!(scale > 0.0);
        assert!(scale < 0.1);
    }

    #[test]
    fn test_calculate_scale_auto_with_data() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        renderer.update(LoadData::new(4.4, 3.0, 2.0));
        
        let scale = renderer.calculate_scale();
        // scale = 4.4 / (24 - 2) = 4.4 / 22 = 0.2
        assert!((scale - 0.2).abs() < 0.01);
    }

    #[test]
    fn test_calculate_scale_auto_high_load() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        renderer.update(LoadData::new(44.0, 30.0, 20.0));
        
        let scale = renderer.calculate_scale();
        // scale = 44.0 / (24 - 2) = 44.0 / 22 = 2.0
        assert!((scale - 2.0).abs() < 0.01);
    }

    #[test]
    fn test_calculate_scale_small_terminal() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 5));
        
        renderer.update(LoadData::new(3.0, 2.0, 1.0));
        
        let scale = renderer.calculate_scale();
        // scale = 3.0 / (5 - 2) = 3.0 / 3 = 1.0
        assert!((scale - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_calculate_height_manual_scale() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (80, 24));
        
        assert_eq!(renderer.calculate_height(0.0), 0);
        assert_eq!(renderer.calculate_height(1.0), 1);
        assert_eq!(renderer.calculate_height(5.0), 5);
        assert_eq!(renderer.calculate_height(10.0), 10);
    }

    #[test]
    fn test_calculate_height_rounding() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (80, 24));
        
        // 测试四舍五入
        assert_eq!(renderer.calculate_height(2.3), 2);
        assert_eq!(renderer.calculate_height(2.5), 3); // round() 在 Rust 中是 banker's rounding，2.5 舍入到 3
        assert_eq!(renderer.calculate_height(2.7), 3);
        assert_eq!(renderer.calculate_height(3.5), 4); // 3.5 舍入到 4
    }

    #[test]
    fn test_calculate_height_max_limit() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (80, 24));
        
        // 高度不应超过终端高度 - 1
        assert_eq!(renderer.calculate_height(100.0), 23);
        assert_eq!(renderer.calculate_height(1000.0), 23);
    }

    #[test]
    fn test_calculate_height_with_scale() {
        let config = RenderConfig::new(Some(2.0));
        let renderer = GraphRenderer::new(config, (80, 24));
        
        // 使用 scale = 2.0
        assert_eq!(renderer.calculate_height(4.0), 2);
        assert_eq!(renderer.calculate_height(10.0), 5);
        assert_eq!(renderer.calculate_height(20.0), 10);
    }

    #[test]
    fn test_calculate_height_auto_scale() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        // 添加最大负载为 22.0 的数据
        renderer.update(LoadData::new(22.0, 15.0, 10.0));
        
        // scale = 22.0 / 22 = 1.0
        // height(11.0) = 11.0 / 1.0 = 11
        assert_eq!(renderer.calculate_height(11.0), 11);
    }

    #[test]
    fn test_calculate_height_small_terminal() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (80, 3));
        
        // 终端高度为 3，最大高度为 2
        assert_eq!(renderer.calculate_height(5.0), 2);
        assert_eq!(renderer.calculate_height(10.0), 2);
    }

    #[test]
    fn test_scale_consistency() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        renderer.update(LoadData::new(4.4, 3.0, 2.0));
        
        // 多次调用应该返回相同的值
        let scale1 = renderer.calculate_scale();
        let scale2 = renderer.calculate_scale();
        assert_eq!(scale1, scale2);
    }

    #[test]
    fn test_scale_updates_with_new_data() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        renderer.update(LoadData::new(2.0, 1.5, 1.0));
        let scale1 = renderer.calculate_scale();
        
        // 添加更高的负载
        renderer.update(LoadData::new(8.0, 6.0, 4.0));
        let scale2 = renderer.calculate_scale();
        
        // 新的缩放应该更大（因为最大负载增加了）
        assert!(scale2 > scale1);
    }

    #[test]
    fn test_height_calculation_integration() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));
        
        // 添加一些数据
        renderer.update(LoadData::new(11.0, 8.0, 6.0));
        renderer.update(LoadData::new(22.0, 15.0, 10.0));
        
        // 最大负载是 22.0
        // scale = 22.0 / 22 = 1.0
        // 所以 height(11.0) 应该约为 11
        let height = renderer.calculate_height(11.0);
        assert!(height >= 10 && height <= 12);
    }
}