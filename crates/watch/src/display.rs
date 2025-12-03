//! 终端显示管理
//!
//! 本模块负责管理终端显示，包括：
//! - 渲染命令输出
//! - 应用差异高亮
//! - 显示标题栏
//! - 处理换行和颜色

use crate::terminal::Terminal;
use crate::types::{ColorMode, DiffMode, DisplayState, WatchError};

/// 显示配置
///
/// 从主配置中提取的显示相关配置。
#[derive(Debug, Clone)]
pub struct DisplayConfig {
    /// 是否显示标题栏
    pub show_title: bool,

    /// 是否启用自动换行
    pub wrap: bool,

    /// 颜色模式
    pub color_mode: ColorMode,

    /// 差异高亮模式（None 表示不启用）
    pub diff_mode: Option<DiffMode>,
}

impl DisplayConfig {
    /// 创建新的显示配置
    ///
    /// # 参数
    ///
    /// - `show_title`: 是否显示标题栏
    /// - `wrap`: 是否启用自动换行
    /// - `color_mode`: 颜色模式
    /// - `diff_mode`: 差异高亮模式
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::display::DisplayConfig;
    /// use watch::types::ColorMode;
    ///
    /// let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
    /// assert!(config.show_title);
    /// ```
    pub fn new(
        show_title: bool,
        wrap: bool,
        color_mode: ColorMode,
        diff_mode: Option<DiffMode>,
    ) -> Self {
        Self {
            show_title,
            wrap,
            color_mode,
            diff_mode,
        }
    }
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            show_title: true,
            wrap: true,
            color_mode: ColorMode::Auto,
            diff_mode: None,
        }
    }
}

/// 显示管理器
///
/// 负责管理终端显示的所有方面，包括渲染输出、应用差异高亮和显示标题栏。
///
/// # 示例
///
/// ```no_run
/// use watch::display::{DisplayManager, DisplayConfig};
/// use watch::types::ColorMode;
///
/// let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
/// let manager = DisplayManager::new(config).unwrap();
/// ```
pub struct DisplayManager {
    /// 终端控制器
    terminal: Terminal,

    /// 显示配置
    config: DisplayConfig,

    /// 显示状态
    state: DisplayState,
}

impl DisplayManager {
    /// 创建新的显示管理器
    ///
    /// # 参数
    ///
    /// - `config`: 显示配置
    ///
    /// # 返回值
    ///
    /// - `Ok(DisplayManager)`: 成功创建显示管理器
    /// - `Err(WatchError)`: 创建失败
    ///
    /// # 错误
    ///
    /// 如果无法初始化终端控制器，将返回 `WatchError::TerminalError`。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use watch::display::{DisplayManager, DisplayConfig};
    /// use watch::types::ColorMode;
    ///
    /// let config = DisplayConfig::new(true, true, ColorMode::Auto, None);
    /// let manager = DisplayManager::new(config).unwrap();
    /// ```
    pub fn new(config: DisplayConfig) -> Result<Self, WatchError> {
        let terminal = Terminal::new()?;
        let terminal_size = terminal.size().unwrap_or((80, 24));

        let state = DisplayState {
            current_output: String::new(),
            previous_output: None,
            changes: Vec::new(),
            terminal_size,
            run_count: 0,
        };

        Ok(Self {
            terminal,
            config,
            state,
        })
    }

    /// 获取终端控制器的引用
    ///
    /// # 返回值
    ///
    /// 终端控制器的不可变引用
    pub fn terminal(&self) -> &Terminal {
        &self.terminal
    }

    /// 获取终端控制器的可变引用
    ///
    /// # 返回值
    ///
    /// 终端控制器的可变引用
    pub fn terminal_mut(&mut self) -> &mut Terminal {
        &mut self.terminal
    }

    /// 获取显示配置的引用
    ///
    /// # 返回值
    ///
    /// 显示配置的不可变引用
    pub fn config(&self) -> &DisplayConfig {
        &self.config
    }

    /// 获取显示状态的引用
    ///
    /// # 返回值
    ///
    /// 显示状态的不可变引用
    pub fn state(&self) -> &DisplayState {
        &self.state
    }

    /// 获取显示状态的可变引用
    ///
    /// # 返回值
    ///
    /// 显示状态的可变引用
    pub fn state_mut(&mut self) -> &mut DisplayState {
        &mut self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_config_new() {
        let config = DisplayConfig::new(true, false, ColorMode::Always, Some(DiffMode::Permanent));
        
        assert!(config.show_title);
        assert!(!config.wrap);
        assert_eq!(config.color_mode, ColorMode::Always);
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_display_config_default() {
        let config = DisplayConfig::default();
        
        assert!(config.show_title);
        assert!(config.wrap);
        assert_eq!(config.color_mode, ColorMode::Auto);
        assert_eq!(config.diff_mode, None);
    }

    #[test]
    fn test_display_manager_new() {
        let config = DisplayConfig::default();
        let result = DisplayManager::new(config);
        
        assert!(result.is_ok());
        
        let manager = result.unwrap();
        assert_eq!(manager.state.run_count, 0);
        assert!(manager.state.current_output.is_empty());
        assert!(manager.state.previous_output.is_none());
        assert!(manager.state.changes.is_empty());
    }

    #[test]
    fn test_display_manager_accessors() {
        let config = DisplayConfig::new(false, true, ColorMode::Never, None);
        let mut manager = DisplayManager::new(config).unwrap();
        
        // 测试配置访问
        assert!(!manager.config().show_title);
        assert!(manager.config().wrap);
        assert_eq!(manager.config().color_mode, ColorMode::Never);
        
        // 测试状态访问
        assert_eq!(manager.state().run_count, 0);
        
        // 测试可变状态访问
        manager.state_mut().run_count = 5;
        assert_eq!(manager.state().run_count, 5);
        
        // 测试终端访问
        let _terminal = manager.terminal();
        let _terminal_mut = manager.terminal_mut();
    }
}
