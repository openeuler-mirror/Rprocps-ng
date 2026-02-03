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
    /// 注意：图形高度不包括负载值显示行。
    ///
    /// # 参数
    ///
    /// - `load`: 负载值
    ///
    /// # 返回值
    ///
    /// 返回对应的图形高度，限制在可用图形高度范围内（终端高度 - 1）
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

        // 限制高度不超过可用图形高度（终端高度 - 1，为负载值显示预留一行）
        let max_height = (self.state.terminal_size.1 as usize).saturating_sub(1);

        height.min(max_height)
    }

    /// 渲染 ASCII 图形
    ///
    /// 将历史负载数据渲染为 ASCII 图形字符串。
    ///
    /// # 返回值
    ///
    /// 返回包含完整图形的字符串，每行以换行符结束。
    /// 输出包含图形和当前负载值显示。
    ///
    /// # 图形格式
    ///
    /// - 使用 `*` 字符绘制图形
    /// - 从底部向上绘制（y 轴从下到上）
    /// - 从左到右显示历史数据（最新数据在右侧）
    /// - 空白位置使用空格填充
    /// - 在图形顶部显示当前负载值
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    /// use tload::types::LoadData;
    ///
    /// let config = RenderConfig::new(Some(1.0));
    /// let mut renderer = GraphRenderer::new(config, (20, 10));
    ///
    /// renderer.update(LoadData::new(3.0, 2.0, 1.0));
    /// renderer.update(LoadData::new(5.0, 3.0, 2.0));
    /// renderer.update(LoadData::new(4.0, 3.0, 2.0));
    ///
    /// let output = renderer.render();
    /// assert!(!output.is_empty());
    /// ```
    pub fn render(&self) -> String {
        let (width, height) = self.state.terminal_size;
        let width = width as usize;
        let height = height as usize;

        if height == 0 || width == 0 {
            return String::new();
        }

        // 获取当前负载值
        let current_load = if let Some(latest) = self.state.history.back() {
            latest.one_min
        } else {
            0.0
        };

        // 创建二维字符数组（为负载值显示预留一行）
        let graph_height = height.saturating_sub(1);
        let mut grid = vec![vec![' '; width]; graph_height];

        // 为每个历史数据点绘制一列
        for (col_index, load_data) in self.state.history.iter().enumerate() {
            if col_index >= width {
                break;
            }

            // 计算这个负载值对应的高度
            let col_height = self.calculate_height(load_data.one_min);

            // 从底部向上绘制
            for row in 0..col_height {
                if row < graph_height {
                    // 注意：grid[0] 是顶部，grid[graph_height-1] 是底部
                    // 所以我们需要从底部开始填充
                    let grid_row = graph_height - 1 - row;
                    grid[grid_row][col_index] = '*';
                }
            }
        }

        // 将二维数组转换为字符串
        let mut output = String::new();

        // 首先输出当前负载值
        output.push_str(&format!("Load: {:.2}\n", current_load));

        // 然后输出图形
        for row in &grid {
            for &ch in row {
                output.push(ch);
            }
            output.push('\n');
        }

        output
    }

    /// 绘制单列
    ///
    /// 为指定的高度生成一列字符。
    ///
    /// # 参数
    ///
    /// - `height`: 列的高度
    /// - `max_height`: 最大高度（终端高度）
    ///
    /// # 返回值
    ///
    /// 返回一个字符向量，从底部到顶部
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    ///
    /// let config = RenderConfig::new(None);
    /// let renderer = GraphRenderer::new(config, (80, 24));
    ///
    /// let column = renderer.draw_column(5, 10);
    /// assert_eq!(column.len(), 10);
    /// ```
    pub fn draw_column(&self, height: usize, max_height: usize) -> Vec<char> {
        let mut column = vec![' '; max_height];

        // 从底部向上填充
        for i in 0..height.min(max_height) {
            column[max_height - 1 - i] = '*';
        }

        column
    }

    /// 绘制单行
    ///
    /// 为指定的行索引生成一行字符。
    ///
    /// # 参数
    ///
    /// - `row_index`: 行索引（0 是顶部）
    ///
    /// # 返回值
    ///
    /// 返回一个字符向量，表示这一行的内容
    ///
    /// # 示例
    ///
    /// ```
    /// use tload::renderer::{GraphRenderer, RenderConfig};
    /// use tload::types::LoadData;
    ///
    /// let config = RenderConfig::new(Some(1.0));
    /// let mut renderer = GraphRenderer::new(config, (20, 10));
    ///
    /// renderer.update(LoadData::new(5.0, 3.0, 2.0));
    ///
    /// let row = renderer.draw_row(5);
    /// assert_eq!(row.len(), 20);
    /// ```
    pub fn draw_row(&self, row_index: usize) -> Vec<char> {
        let width = self.state.terminal_size.0 as usize;
        let height = self.state.terminal_size.1 as usize;
        let mut row = vec![' '; width];

        if row_index >= height {
            return row;
        }

        // 为每个历史数据点检查是否在这一行有字符
        for (col_index, load_data) in self.state.history.iter().enumerate() {
            if col_index >= width {
                break;
            }

            let col_height = self.calculate_height(load_data.one_min);

            // 检查这一行是否应该有字符
            // row_index = 0 是顶部，height - 1 是底部
            let rows_from_bottom = height - 1 - row_index;

            if rows_from_bottom < col_height {
                row[col_index] = '*';
            }
        }

        row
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
        assert!((10..=12).contains(&height));
    }

    // ASCII 图形绘制测试
    #[test]
    fn test_render_empty() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (10, 5));

        let output = renderer.render();

        // 应该有 1 行负载值 + 4 行图形（总高度 5 - 1）
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 5);

        // 第一行应该是负载值显示
        assert!(lines[0].starts_with("Load:"));

        // 其余行都应该是空格
        for line in &lines[1..] {
            assert_eq!(line.len(), 10);
            assert!(line.chars().all(|c| c == ' '));
        }
    }

    #[test]
    fn test_render_single_data() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (10, 5));

        renderer.update(LoadData::new(3.0, 2.0, 1.0));

        let output = renderer.render();
        let lines: Vec<&str> = output.lines().collect();

        assert_eq!(lines.len(), 5);

        // 第一行应该是负载值
        assert!(lines[0].starts_with("Load:"));
        assert!(lines[0].contains("3.00"));

        // 第一列应该有 3 个 * (从底部数起)
        // 行索引: 0(负载值), 1(顶), 2(有*), 3(有*), 4(有*,底)
        assert_eq!(lines[1].chars().next().unwrap(), ' ');
        assert_eq!(lines[2].chars().next().unwrap(), '*');
        assert_eq!(lines[3].chars().next().unwrap(), '*');
        assert_eq!(lines[4].chars().next().unwrap(), '*');
    }

    #[test]
    fn test_render_multiple_data() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (10, 5));

        renderer.update(LoadData::new(2.0, 1.5, 1.0));
        renderer.update(LoadData::new(4.0, 3.0, 2.0));
        renderer.update(LoadData::new(3.0, 2.5, 2.0));

        let output = renderer.render();
        let lines: Vec<&str> = output.lines().collect();

        assert_eq!(lines.len(), 5);

        // 第一行应该是负载值（最新的是 3.0）
        assert!(lines[0].starts_with("Load:"));
        assert!(lines[0].contains("3.00"));

        // 检查第一列（高度 2）- 注意现在索引偏移了1
        assert_eq!(lines[3].chars().next().unwrap(), '*');
        assert_eq!(lines[4].chars().next().unwrap(), '*');

        // 检查第二列（高度 4，但最大高度是 4）
        assert_eq!(lines[1].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[2].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[3].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(1).unwrap(), '*');

        // 检查第三列（高度 3）
        assert_eq!(lines[2].chars().nth(2).unwrap(), '*');
        assert_eq!(lines[3].chars().nth(2).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(2).unwrap(), '*');
    }

    #[test]
    fn test_render_zero_size() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (0, 0));

        let output = renderer.render();
        assert!(output.is_empty());
    }

    #[test]
    fn test_render_max_height() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (5, 5));

        // 添加一个超过终端高度的负载
        renderer.update(LoadData::new(100.0, 50.0, 25.0));

        let output = renderer.render();
        let lines: Vec<&str> = output.lines().collect();

        // 第一行是负载值，剩余 4 行是图形
        assert_eq!(lines.len(), 5);

        // 第一行应该是负载值
        assert!(lines[0].starts_with("Load:"));

        // 第一列应该填满整个图形高度（4 行）
        let first_col_stars = lines[1..]
            .iter()
            .filter(|line| line.starts_with('*'))
            .count();

        assert_eq!(first_col_stars, 4); // 最大高度是 5 - 1 = 4
    }

    #[test]
    fn test_draw_column_empty() {
        let config = RenderConfig::new(None);
        let renderer = GraphRenderer::new(config, (80, 24));

        let column = renderer.draw_column(0, 10);
        assert_eq!(column.len(), 10);
        assert!(column.iter().all(|&c| c == ' '));
    }

    #[test]
    fn test_draw_column_partial() {
        let config = RenderConfig::new(None);
        let renderer = GraphRenderer::new(config, (80, 24));

        let column = renderer.draw_column(3, 10);
        assert_eq!(column.len(), 10);

        // 前 7 个应该是空格，后 3 个应该是 *
        for item in column.iter().take(7) {
            assert_eq!(*item, ' ');
        }
        for item in column.iter().skip(7).take(3) {
            assert_eq!(*item, '*');
        }
    }

    #[test]
    fn test_draw_column_full() {
        let config = RenderConfig::new(None);
        let renderer = GraphRenderer::new(config, (80, 24));

        let column = renderer.draw_column(10, 10);
        assert_eq!(column.len(), 10);
        assert!(column.iter().all(|&c| c == '*'));
    }

    #[test]
    fn test_draw_column_overflow() {
        let config = RenderConfig::new(None);
        let renderer = GraphRenderer::new(config, (80, 24));

        // 高度超过最大值
        let column = renderer.draw_column(15, 10);
        assert_eq!(column.len(), 10);
        assert!(column.iter().all(|&c| c == '*'));
    }

    #[test]
    fn test_draw_row_empty() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (20, 10));

        let row = renderer.draw_row(0);
        assert_eq!(row.len(), 20);
        assert!(row.iter().all(|&c| c == ' '));
    }

    #[test]
    fn test_draw_row_with_data() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (20, 10));

        renderer.update(LoadData::new(5.0, 3.0, 2.0));
        renderer.update(LoadData::new(3.0, 2.0, 1.0));

        // 绘制底部行（索引 9）
        let row = renderer.draw_row(9);
        assert_eq!(row.len(), 20);

        // 两列都应该有 *
        assert_eq!(row[0], '*');
        assert_eq!(row[1], '*');
    }

    #[test]
    fn test_draw_row_middle() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (20, 10));

        renderer.update(LoadData::new(5.0, 3.0, 2.0)); // 高度 5
        renderer.update(LoadData::new(3.0, 2.0, 1.0)); // 高度 3

        // 绘制中间行（索引 7，从底部数第 3 行）
        let row = renderer.draw_row(7);

        // 第一列应该有 *（高度 5 >= 3）
        assert_eq!(row[0], '*');

        // 第二列应该有 *（高度 3 >= 3）
        assert_eq!(row[1], '*');
    }

    #[test]
    fn test_draw_row_top() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (20, 10));

        renderer.update(LoadData::new(3.0, 2.0, 1.0));

        // 绘制顶部行（索引 0）
        let row = renderer.draw_row(0);

        // 应该全是空格（高度 3 不够到顶部）
        assert!(row.iter().all(|&c| c == ' '));
    }

    #[test]
    fn test_draw_row_out_of_bounds() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (20, 10));

        let row = renderer.draw_row(100);
        assert_eq!(row.len(), 20);
        assert!(row.iter().all(|&c| c == ' '));
    }

    #[test]
    fn test_render_scrolling_effect() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (5, 5));

        // 添加多个数据点
        for i in 1..=3 {
            renderer.update(LoadData::new(i as f64, i as f64, i as f64));
        }

        let output = renderer.render();
        let lines: Vec<&str> = output.lines().collect();

        // 第一行是负载值，剩余 4 行是图形
        assert_eq!(lines.len(), 5);

        // 验证数据从左到右排列
        // 第一列高度 1，第二列高度 2，第三列高度 3
        // 注意：lines[0] 是负载值，lines[1-4] 是图形
        assert_eq!(lines[4].chars().next().unwrap(), '*'); // 第一列底部
        assert_eq!(lines[3].chars().nth(1).unwrap(), '*'); // 第二列
        assert_eq!(lines[4].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[2].chars().nth(2).unwrap(), '*'); // 第三列
        assert_eq!(lines[3].chars().nth(2).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(2).unwrap(), '*');
    }

    #[test]
    fn test_render_output_format() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (5, 4));

        renderer.update(LoadData::new(2.0, 1.0, 1.0));

        let output = renderer.render();

        // 验证输出格式
        assert!(output.ends_with('\n'));

        let lines: Vec<&str> = output.lines().collect();
        // 1 行负载值 + 3 行图形（总高度 4 - 1）
        assert_eq!(lines.len(), 4);

        // 第一行是负载值
        assert!(lines[0].starts_with("Load:"));

        // 其余行是图形
        for line in &lines[1..] {
            assert_eq!(line.len(), 5);
        }
    }

    #[test]
    fn test_render_includes_current_load() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (10, 10));

        renderer.update(LoadData::new(2.5, 2.0, 1.5));

        let output = renderer.render();

        // 输出应该包含当前负载值
        assert!(output.contains("Load:"));
        assert!(output.contains("2.50"));
    }

    #[test]
    fn test_render_load_value_updates() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (10, 10));

        renderer.update(LoadData::new(1.5, 1.0, 0.5));
        let output1 = renderer.render();
        assert!(output1.contains("1.50"));

        renderer.update(LoadData::new(3.2, 2.5, 2.0));
        let output2 = renderer.render();
        assert!(output2.contains("3.20"));
    }
}
