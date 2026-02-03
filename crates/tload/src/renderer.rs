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
            .map(|load| load.one_min.max(load.five_min).max(load.fifteen_min))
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

            // 如果没有数据，默认缩放比例为 1.0
            if max_load < 0.01 {
                return 1.0;
            }

            // 尽量让图形填满高度
            let available_height = (terminal_height).max(1.0);

            // 计算缩放比例：scale = max_load / height
            // 这样 load 为 max_load 时，正好占据 height 行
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
    /// 返回对应的图形高度，限制在可用图形高度范围内（终端高度）
    ///
    /// # 计算公式
    ///
    /// 在原生 tload 中，scale 参数表示"每个字符代表多少负载单位"。
    /// 因此，高度计算公式为：height = load * terminal_height / scale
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
        let max_height = self.state.terminal_size.1 as usize;

        // 原生 tload 的计算方式：达到该高度所需的负载
        let height = (load / scale).floor() as usize;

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

        let scale = self.calculate_scale();
        
        // 获取当前负载值（三个值）
        let (load_1min, load_5min, load_15min) = if let Some(latest) = self.state.history.back() {
            (latest.one_min, latest.five_min, latest.fifteen_min)
        } else {
            (0.0, 0.0, 0.0)
        };

        // 创建二维字符数组
        let mut grid: Vec<Vec<char>> = vec![vec![' '; width]; height];

        // 1. 填充背景
        for row in 0..height {
            for col in 0..width {
                grid[row][col] = ' ';
            }
        }

        // 2. 为每个历史数据点绘制一列
        // 原生 tload 的最新数据在右侧，图形从左往右滚动
        let history_len = self.state.history.iter().count();
        
        // 计算起始偏移：如果历史数据超过宽度，只显示最新的 width 个数据点
        let start_offset = if history_len > width {
            history_len - width
        } else {
            0
        };
        
        for (i, load_data) in self.state.history.iter().enumerate().skip(start_offset) {
            // 计算列索引：从左到右排列，最新数据在最右边
            let col_index = i - start_offset;

            if col_index >= width {
                continue;
            }

            // 从底部向上绘制
            for row in 0..height {
                // 计算当前行对应的负载水平
                // row height-1 是最低负载 (0.0)
                // row 0 是最高负载
                let row_load_level = (height as f64 - 1.0 - row as f64) * scale;

                // 只显示1分钟负载（与原生 tload 一致）
                if load_data.one_min > row_load_level {
                    grid[row][col_index] = '*';
                }
            }
        }

        // 3. 在左上角显示当前负载值
        // 原生 tload 在数值前有一个空格
        let load_str = format!(" {:.2}, {:.2}, {:.2}", load_1min, load_5min, load_15min);
        let load_chars: Vec<char> = load_str.chars().collect();
        for (i, &ch) in load_chars.iter().enumerate() {
            if i < width {
                grid[0][i] = ch;
            }
        }

        // 4. 将二维数组转换为字符串（不添加换行符）
        // 原生 tload 输出连续的字符，每行 width 个字符，总共 height 行
        // 不在行末添加换行符，只是连续输出所有字符
        let mut output = String::with_capacity(height * width);
        for row in 0..height {
            for col in 0..width {
                output.push(grid[row][col]);
            }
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
    pub fn draw_row(&self, row_index: usize) -> Vec<char> {
        let width = self.state.terminal_size.0 as usize;
        let height = self.state.terminal_size.1 as usize;
        
        if row_index >= height {
            return vec![' '; width];
        }

        let mut row = vec![' '; width];

        let scale = self.calculate_scale();
        let row_load_level = (height as f64 - 1.0 - row_index as f64) * scale;

        let history_len = self.state.history.len();
        
        // 计算起始偏移：如果历史数据超过宽度，只显示最新的 width 个数据点
        let start_offset = if history_len > width {
            history_len - width
        } else {
            0
        };
        
        for (i, load_data) in self.state.history.iter().enumerate().skip(start_offset) {
            // 计算列索引：从左到右排列，最新数据在最右边
            let col_index = i - start_offset;

            if col_index >= width {
                continue;
            }

            // 只显示1分钟负载（与原生 tload 一致）
            if load_data.one_min > row_load_level {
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
        // scale = 1.0 / 24 ≈ 0.0416
        assert!(scale > 0.04);
        assert!(scale < 0.05);
    }

    #[test]
    fn test_calculate_scale_auto_with_data() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));

        renderer.update(LoadData::new(4.4, 3.0, 2.0));

        let scale = renderer.calculate_scale();
        // scale = 4.4 / 24 ≈ 0.1833
        assert!((scale - 0.1833).abs() < 0.01);
    }

    #[test]
    fn test_calculate_scale_auto_high_load() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 24));

        renderer.update(LoadData::new(44.0, 30.0, 20.0));

        let scale = renderer.calculate_scale();
        // scale = 44.0 / 24 ≈ 1.8333
        assert!((scale - 1.8333).abs() < 0.01);
    }

    #[test]
    fn test_calculate_scale_small_terminal() {
        let config = RenderConfig::new(None);
        let mut renderer = GraphRenderer::new(config, (80, 5));

        renderer.update(LoadData::new(3.0, 2.0, 1.0));

        let scale = renderer.calculate_scale();
        // scale = 3.0 / 5 = 0.6
        assert!((scale - 0.6).abs() < 0.01);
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

        // 测试向下取整
        assert_eq!(renderer.calculate_height(2.3), 2);
        assert_eq!(renderer.calculate_height(2.5), 2);
        assert_eq!(renderer.calculate_height(2.7), 2);
        assert_eq!(renderer.calculate_height(3.5), 3);
    }

    #[test]
    fn test_calculate_height_max_limit() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (80, 24));

        // 高度限制在终端高度
        assert_eq!(renderer.calculate_height(100.0), 24);
        assert_eq!(renderer.calculate_height(1000.0), 24);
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

        // 添加最大负载为 24.0 的数据
        renderer.update(LoadData::new(24.0, 15.0, 10.0));

        // scale = 24.0 / 24 = 1.0
        // height(12.0) = 12.0 / 1.0 = 12
        assert_eq!(renderer.calculate_height(12.0), 12);
    }

    #[test]
    fn test_calculate_height_small_terminal() {
        let config = RenderConfig::new(Some(1.0));
        let renderer = GraphRenderer::new(config, (80, 3));

        // 终端高度为 3，最大高度为 3
        assert_eq!(renderer.calculate_height(5.0), 3);
        assert_eq!(renderer.calculate_height(10.0), 3);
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

        // 输出长度应该是 height * width
        assert_eq!(output.len(), 5 * 10);

        // 包含负载值
        assert!(output.contains("0.00"));
    }

    #[test]
    fn test_render_single_data() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (10, 5));

        renderer.update(LoadData::new(3.0, 2.0, 1.0));

        let output = renderer.render();

        // 输出长度应该是 height * width
        assert_eq!(output.len(), 5 * 10);

        // 包含负载值
        assert!(output.contains("3.00"));

        // 检查渲染列
        let lines: Vec<String> = output.as_bytes()
            .chunks(10)
            .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
            .collect();
        
        // row 0 被负载值覆盖
        assert!(lines[0].contains("3.00"));
        // history_len = 1, width = 10 -> col 0 (从左到右排列)
        // 3.0 > (5-1-2)*1.0 = 2.0. So row 2 is '*'.
        assert_eq!(lines[2].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[3].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[1].chars().nth(0).unwrap(), ' ');
    }

    #[test]
    fn test_render_multiple_data() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (10, 5));

        renderer.update(LoadData::new(2.0, 1.5, 1.0));
        renderer.update(LoadData::new(4.0, 3.0, 2.0));
        renderer.update(LoadData::new(3.0, 2.5, 2.0));

        let output = renderer.render();
        let lines: Vec<String> = output.as_bytes()
            .chunks(10)
            .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
            .collect();

        assert_eq!(lines.len(), 5);

        // 第一行包含最新负载值 3.0
        assert!(lines[0].contains("3.00"));

        // 检查渲染结果中的列（从左向右）
        // history_len = 3, width = 10. data at col 0, 1, 2 (从左到右排列)
        // Col 0 (load 2.0): row 3, 4 should be '*'
        assert_eq!(lines[3].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[2].chars().nth(0).unwrap(), ' ');

        // Col 1 (load 4.0): row 1, 2, 3, 4 should be '*'
        assert_eq!(lines[1].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[2].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[3].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(1).unwrap(), '*');

        // Col 2 (load 3.0): row 2, 3, 4 should be '*'
        assert_eq!(lines[2].chars().nth(2).unwrap(), '*');
        assert_eq!(lines[3].chars().nth(2).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(2).unwrap(), '*');
        
        // Row 0 has " 3.00, 2.50, 2.00" which is more than 10 chars.
        // It will be truncated to width 10.
        let row0 = &lines[0];
        assert_eq!(row0.len(), 10);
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
        let mut renderer = GraphRenderer::new(config, (10, 5));

        // 添加一个超过终端高度的负载
        renderer.update(LoadData::new(100.0, 50.0, 25.0));

        let output = renderer.render();
        let lines: Vec<String> = output.as_bytes()
            .chunks(10)
            .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
            .collect();

        assert_eq!(lines.len(), 5);

        // 包含负载值
        assert!(output.contains("100.00"));

        // 第一列应该填满（除去被负载值覆盖的部分）
        // history_len = 1, width = 10 -> col 0 (从左到右排列)
        // row 0 is load info
        // row 1-4 should be '*'
        assert_eq!(lines[1].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[2].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[3].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(0).unwrap(), '*');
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

        // 底部 3 个应该是 *，前 7 个应该是空格
        for item in column.iter().rev().take(3) {
            assert_eq!(*item, '*');
        }
        for item in column.iter().take(7) {
            assert_eq!(*item, ' ');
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

        let row = renderer.draw_row(9);
        assert!(row.iter().all(|&c| c == ' '));
    }

    #[test]
    fn test_draw_row_with_data() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (20, 10));

        renderer.update(LoadData::new(5.0, 3.0, 2.0));
        renderer.update(LoadData::new(3.0, 2.0, 1.0));

        // 绘制底部行（索引 9，row_load_level = 0.0）
        let row = renderer.draw_row(9);
        assert_eq!(row.len(), 20);

        // 两列都应该有 *（从左到右排列，history_len=2, width=20 -> index 0, 1）
        assert_eq!(row[0], '*');
        assert_eq!(row[1], '*');
    }

    #[test]
    fn test_draw_row_middle() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (20, 10));

        renderer.update(LoadData::new(5.0, 3.0, 2.0)); // 高度 5 (rows 4, 5, 6, 7, 8, 9)
        renderer.update(LoadData::new(3.0, 2.0, 1.0)); // 高度 3 (rows 7, 8, 9)

        // 绘制底部第 3 行（索引 7，row_load_level = (10-1-7)*1.0 = 2.0）
        let row = renderer.draw_row(7);

        // 第一列（索引 0）应该有 *（负载 5.0 > 2.0）
        assert_eq!(row[0], '*');

        // 第二列（索引 1）应该有 *（负载 3.0 > 2.0）
        assert_eq!(row[1], '*');

        // 绘制第 4 行（索引 6，row_load_level = (10-1-6)*1.0 = 3.0）
        let row = renderer.draw_row(6);
        assert_eq!(row[0], '*'); // 5.0 > 3.0
        assert_eq!(row[1], ' '); // 3.0 > 3.0 is False
    }

    #[test]
    fn test_draw_row_top() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (20, 10));

        renderer.update(LoadData::new(3.0, 2.0, 1.0));

        // 绘制顶部行（索引 0，row_load_level = (10-1-0)*1.0 = 9.0）
        let row = renderer.draw_row(0);

        // 应该全是 ' '（高度 3 不够到顶部）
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
        let lines: Vec<String> = output.as_bytes()
            .chunks(5)
            .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
            .collect();

        assert_eq!(lines.len(), 5);

        // 检查渲染结果中的列（从左向右）
        // width=5, history_len=3. data at col 0, 1, 2 (从左到右排列)
        // Col 0 (load 1.0): row 4 should be '*'
        assert_eq!(lines[4].chars().nth(0).unwrap(), '*');
        assert_eq!(lines[3].chars().nth(0).unwrap(), ' ');

        // Col 1 (load 2.0): row 3, 4 should be '*'
        assert_eq!(lines[3].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(1).unwrap(), '*');
        assert_eq!(lines[2].chars().nth(1).unwrap(), ' ');

        // Col 2 (load 3.0): row 2, 3, 4 should be '*'
        assert_eq!(lines[2].chars().nth(2).unwrap(), '*');
        assert_eq!(lines[3].chars().nth(2).unwrap(), '*');
        assert_eq!(lines[4].chars().nth(2).unwrap(), '*');
        assert_eq!(lines[1].chars().nth(2).unwrap(), ' ');
    }

    #[test]
    fn test_render_output_format() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (5, 4));

        renderer.update(LoadData::new(2.0, 1.0, 1.0));

        let output = renderer.render();

        // 验证输出长度
        assert_eq!(output.len(), 5 * 4);

        let lines: Vec<String> = output.as_bytes()
            .chunks(5)
            .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
            .collect();
        // 总高度 4
        assert_eq!(lines.len(), 4);

        // 第一行包含负载值
        assert!(lines[0].contains("2.00"));

        // 其余行是图形
        for line in &lines {
            assert_eq!(line.len(), 5);
        }
    }

    #[test]
    fn test_render_includes_current_load() {
        let config = RenderConfig::new(Some(1.0));
        let mut renderer = GraphRenderer::new(config, (20, 10));

        renderer.update(LoadData::new(2.5, 2.0, 1.5));

        let output = renderer.render();

        // 输出应该包含当前负载值
        assert!(output.contains("2.50"));
        assert!(output.contains("2.00"));
        assert!(output.contains("1.50"));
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
