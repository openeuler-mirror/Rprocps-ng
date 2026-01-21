//! slabtop 运行器模块
//!
//! 提供 slabtop 命令的主运行逻辑，协调数据采集、排序和输出。
//!
//! # 示例
//!
//! ```rust,no_run
//! use slabtop::{Config, runner::Runner};
//!
//! let config = Config::once();
//! let mut runner = Runner::new(config);
//! let exit_code = runner.run();
//! std::process::exit(exit_code);
//! ```

use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use libproc::slabinfo::SlabInfo;

use crate::collector::SlabCollector;
use crate::config::Config;
use crate::error::{Result, SlabtopError};
use crate::formatter::SlabtopFormatter;
use crate::types::{RunMode, SortKey};
use crate::ui::SlabtopUI;

/// 页大小常量（字节）
const PAGE_SIZE: u64 = 4096;

/// Slabtop 运行器
///
/// 负责协调 slabtop 的主运行逻辑，包括：
/// - 数据采集
/// - 排序
/// - 格式化输出
/// - 运行模式控制
#[derive(Debug)]
pub struct Runner {
    /// 配置
    config: Config,
    /// 数据采集器
    collector: SlabCollector,
}

impl Runner {
    /// 创建新的运行器
    ///
    /// # 参数
    ///
    /// * `config` - 运行时配置
    ///
    /// # 示例
    ///
    /// ```rust
    /// use slabtop::{Config, runner::Runner};
    ///
    /// let config = Config::once();
    /// let runner = Runner::new(config);
    /// ```
    pub fn new(config: Config) -> Self {
        Self {
            config,
            collector: SlabCollector::new(),
        }
    }

    /// 执行主逻辑，返回退出码
    ///
    /// 根据配置的运行模式执行相应的逻辑：
    /// - `Once`: 一次性模式，输出一次后退出
    /// - `Interactive`: 交互模式（待实现）
    ///
    /// # 返回值
    ///
    /// 退出码：
    /// - 0: 成功
    /// - 非零: 错误（具体值由错误类型决定）
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use slabtop::{Config, runner::Runner};
    ///
    /// let config = Config::once();
    /// let mut runner = Runner::new(config);
    /// let exit_code = runner.run();
    /// ```
    pub fn run(&mut self) -> i32 {
        let result = match self.config.mode {
            RunMode::Once => self.run_once(),
            RunMode::Interactive => self.run_interactive(),
        };

        match result {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("slabtop: {}", e);
                e.exit_code()
            }
        }
    }

    /// 一次性模式
    ///
    /// 采集数据、排序、格式化输出后退出。
    fn run_once(&mut self) -> Result<()> {
        // 采集数据
        let mut slabs = self.collector.collect()?;

        // 排序
        self.sort_slabs(&mut slabs);

        // 计算摘要
        let summary = self.collector.calculate_summary(&slabs);

        // 获取终端尺寸
        let (width, height) = terminal_size::terminal_size()
            .map(|(w, h)| (w.0, h.0))
            .unwrap_or((80, 24));

        // 格式化输出
        let formatter = SlabtopFormatter::new(width, height);

        // 输出摘要
        for line in formatter.format_summary(&summary) {
            println!("{}", line);
        }
        println!(); // 空行分隔

        // 输出标题
        println!("{}", formatter.format_header());

        // 输出 slab 列表
        for slab in &slabs {
            println!("{}", formatter.format_slab(slab));
        }

        Ok(())
    }

    /// 交互模式主循环
    ///
    /// 持续刷新显示，直到用户退出。
    ///
    /// # 需求
    ///
    /// - 需求 1.1: 从 /proc/slabinfo 读取数据并显示 slab 缓存实时列表
    /// - 需求 2.1: 使用指定的秒数作为刷新间隔
    /// - 需求 2.2: 默认使用 3 秒作为刷新间隔
    fn run_interactive(&mut self) -> Result<()> {
        // 创建 UI
        let mut ui = SlabtopUI::new()?;

        // 初始化终端
        ui.init()?;

        // 主循环
        let result = self.main_loop(&mut ui);

        // 清理终端（无论是否出错都要执行）
        let _ = ui.cleanup();

        result
    }

    /// 交互模式主循环实现
    ///
    /// # 参数
    ///
    /// * `ui` - 用户界面
    fn main_loop(&mut self, ui: &mut SlabtopUI) -> Result<()> {
        loop {
            // 采集数据
            let mut slabs = self.collector.collect()?;

            // 排序
            self.sort_slabs(&mut slabs);

            // 计算摘要
            let summary = self.collector.calculate_summary(&slabs);

            // 处理窗口大小调整
            ui.handle_resize()?;

            // 渲染界面
            ui.render(&summary, &slabs)?;

            // 等待输入或超时
            let delay = Duration::from_secs_f64(self.config.delay);
            if self.poll_input(delay)? {
                // 返回 true 表示退出
                break;
            }
        }

        Ok(())
    }

    /// 轮询输入事件
    ///
    /// # 参数
    ///
    /// * `timeout` - 超时时间
    ///
    /// # 返回值
    ///
    /// * `Ok(true)` - 应该退出
    /// * `Ok(false)` - 继续运行
    fn poll_input(&self, timeout: Duration) -> Result<bool> {
        // 等待事件或超时
        if event::poll(timeout).map_err(|e| SlabtopError::Terminal(e.to_string()))? {
            // 有事件发生
            if let Event::Key(key_event) =
                event::read().map_err(|e| SlabtopError::Terminal(e.to_string()))?
            {
                return Ok(self.handle_key(key_event));
            }
        }
        Ok(false)
    }

    /// 处理按键事件
    ///
    /// # 参数
    ///
    /// * `key_event` - 按键事件
    ///
    /// # 返回值
    ///
    /// * `true` - 应该退出
    /// * `false` - 继续运行
    fn handle_key(&self, key_event: KeyEvent) -> bool {
        match key_event.code {
            // 'q' 或 'Q' 退出
            KeyCode::Char('q') | KeyCode::Char('Q') => true,
            // Ctrl+C 退出
            KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => true,
            // Esc 退出
            KeyCode::Esc => true,
            // 其他按键忽略
            _ => false,
        }
    }

    /// 排序 slab 列表
    ///
    /// 根据配置的排序键对 slab 列表进行排序。
    /// 除名称排序外，其他排序均为降序。
    ///
    /// # 参数
    ///
    /// * `slabs` - 要排序的 slab 列表
    pub fn sort_slabs(&self, slabs: &mut [SlabInfo]) {
        match self.config.sort_key {
            SortKey::ActiveObjs => {
                slabs.sort_by(|a, b| b.active_objs.cmp(&a.active_objs));
            }
            SortKey::ObjsPerSlab => {
                slabs.sort_by(|a, b| b.objs_per_slab.cmp(&a.objs_per_slab));
            }
            SortKey::CacheSize => {
                slabs.sort_by(|a, b| {
                    let size_a = a.num_slabs * a.pages_per_slab * PAGE_SIZE;
                    let size_b = b.num_slabs * b.pages_per_slab * PAGE_SIZE;
                    size_b.cmp(&size_a)
                });
            }
            SortKey::NumSlabs => {
                slabs.sort_by(|a, b| b.num_slabs.cmp(&a.num_slabs));
            }
            SortKey::ActiveSlabs => {
                slabs.sort_by(|a, b| b.active_slabs.cmp(&a.active_slabs));
            }
            SortKey::Name => {
                slabs.sort_by(|a, b| a.name.cmp(&b.name));
            }
            SortKey::NumObjs => {
                slabs.sort_by(|a, b| b.num_objs.cmp(&a.num_objs));
            }
            SortKey::PagesPerSlab => {
                slabs.sort_by(|a, b| b.pages_per_slab.cmp(&a.pages_per_slab));
            }
            SortKey::ObjSize => {
                slabs.sort_by(|a, b| b.obj_size.cmp(&a.obj_size));
            }
            SortKey::Use => {
                slabs.sort_by(|a, b| {
                    let use_a = SlabtopFormatter::use_percent(a);
                    let use_b = SlabtopFormatter::use_percent(b);
                    use_b
                        .partial_cmp(&use_a)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 创建测试用的 SlabInfo
    #[allow(clippy::too_many_arguments)]
    fn make_slab(
        name: &str,
        active_objs: u64,
        num_objs: u64,
        obj_size: u64,
        objs_per_slab: u64,
        pages_per_slab: u64,
        active_slabs: u64,
        num_slabs: u64,
    ) -> SlabInfo {
        SlabInfo {
            name: name.to_string(),
            active_objs,
            num_objs,
            obj_size,
            objs_per_slab,
            pages_per_slab,
            active_slabs,
            num_slabs,
        }
    }

    /// 创建测试用的 slab 列表
    fn make_test_slabs() -> Vec<SlabInfo> {
        vec![
            make_slab("kmalloc-64", 100, 200, 64, 32, 1, 5, 10),
            make_slab("kmalloc-256", 50, 100, 256, 16, 2, 3, 8),
            make_slab("dentry", 1000, 1500, 192, 21, 1, 50, 75),
            make_slab("inode_cache", 500, 600, 512, 8, 1, 60, 80),
            make_slab("buffer_head", 200, 400, 104, 39, 1, 8, 12),
        ]
    }

    // ==================== Runner 基础测试 ====================

    #[test]
    fn test_runner_new() {
        let config = Config::once();
        let runner = Runner::new(config);
        assert_eq!(runner.config.mode, RunMode::Once);
    }

    #[test]
    fn test_runner_debug() {
        let config = Config::once();
        let runner = Runner::new(config);
        let debug_str = format!("{:?}", runner);
        assert!(debug_str.contains("Runner"));
    }

    // ==================== sort_slabs 测试 - 按活跃对象数排序 ====================

    #[test]
    fn test_sort_by_active_objs() {
        let config = Config::once().with_sort_key(SortKey::ActiveObjs);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 验证降序排序
        assert_eq!(slabs[0].name, "dentry"); // 1000
        assert_eq!(slabs[1].name, "inode_cache"); // 500
        assert_eq!(slabs[2].name, "buffer_head"); // 200
        assert_eq!(slabs[3].name, "kmalloc-64"); // 100
        assert_eq!(slabs[4].name, "kmalloc-256"); // 50
    }

    // ==================== sort_slabs 测试 - 按每 slab 对象数排序 ====================

    #[test]
    fn test_sort_by_objs_per_slab() {
        let config = Config::once().with_sort_key(SortKey::ObjsPerSlab);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 验证降序排序
        assert_eq!(slabs[0].name, "buffer_head"); // 39
        assert_eq!(slabs[1].name, "kmalloc-64"); // 32
        assert_eq!(slabs[2].name, "dentry"); // 21
        assert_eq!(slabs[3].name, "kmalloc-256"); // 16
        assert_eq!(slabs[4].name, "inode_cache"); // 8
    }

    // ==================== sort_slabs 测试 - 按缓存大小排序 ====================

    #[test]
    fn test_sort_by_cache_size() {
        let config = Config::once().with_sort_key(SortKey::CacheSize);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 缓存大小 = num_slabs * pages_per_slab * PAGE_SIZE
        // inode_cache: 80 * 1 * 4096 = 327680
        // dentry: 75 * 1 * 4096 = 307200
        // kmalloc-256: 8 * 2 * 4096 = 65536
        // buffer_head: 12 * 1 * 4096 = 49152
        // kmalloc-64: 10 * 1 * 4096 = 40960
        assert_eq!(slabs[0].name, "inode_cache");
        assert_eq!(slabs[1].name, "dentry");
        assert_eq!(slabs[2].name, "kmalloc-256");
        assert_eq!(slabs[3].name, "buffer_head");
        assert_eq!(slabs[4].name, "kmalloc-64");
    }

    // ==================== sort_slabs 测试 - 按 slab 数排序 ====================

    #[test]
    fn test_sort_by_num_slabs() {
        let config = Config::once().with_sort_key(SortKey::NumSlabs);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 验证降序排序
        assert_eq!(slabs[0].name, "inode_cache"); // 80
        assert_eq!(slabs[1].name, "dentry"); // 75
        assert_eq!(slabs[2].name, "buffer_head"); // 12
        assert_eq!(slabs[3].name, "kmalloc-64"); // 10
        assert_eq!(slabs[4].name, "kmalloc-256"); // 8
    }

    // ==================== sort_slabs 测试 - 按活跃 slab 数排序 ====================

    #[test]
    fn test_sort_by_active_slabs() {
        let config = Config::once().with_sort_key(SortKey::ActiveSlabs);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 验证降序排序
        assert_eq!(slabs[0].name, "inode_cache"); // 60
        assert_eq!(slabs[1].name, "dentry"); // 50
        assert_eq!(slabs[2].name, "buffer_head"); // 8
        assert_eq!(slabs[3].name, "kmalloc-64"); // 5
        assert_eq!(slabs[4].name, "kmalloc-256"); // 3
    }

    // ==================== sort_slabs 测试 - 按名称排序 ====================

    #[test]
    fn test_sort_by_name() {
        let config = Config::once().with_sort_key(SortKey::Name);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 验证字母顺序排序
        assert_eq!(slabs[0].name, "buffer_head");
        assert_eq!(slabs[1].name, "dentry");
        assert_eq!(slabs[2].name, "inode_cache");
        assert_eq!(slabs[3].name, "kmalloc-256");
        assert_eq!(slabs[4].name, "kmalloc-64");
    }

    // ==================== sort_slabs 测试 - 按对象数排序（默认） ====================

    #[test]
    fn test_sort_by_num_objs() {
        let config = Config::once().with_sort_key(SortKey::NumObjs);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 验证降序排序
        assert_eq!(slabs[0].name, "dentry"); // 1500
        assert_eq!(slabs[1].name, "inode_cache"); // 600
        assert_eq!(slabs[2].name, "buffer_head"); // 400
        assert_eq!(slabs[3].name, "kmalloc-64"); // 200
        assert_eq!(slabs[4].name, "kmalloc-256"); // 100
    }

    #[test]
    fn test_sort_by_num_objs_default() {
        // 验证默认排序键是 NumObjs
        let config = Config::once();
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        assert_eq!(slabs[0].name, "dentry"); // 1500
    }

    // ==================== sort_slabs 测试 - 按每 slab 页数排序 ====================

    #[test]
    fn test_sort_by_pages_per_slab() {
        let config = Config::once().with_sort_key(SortKey::PagesPerSlab);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 验证降序排序
        assert_eq!(slabs[0].name, "kmalloc-256"); // 2
                                                  // 其他都是 1，顺序取决于稳定排序
    }

    // ==================== sort_slabs 测试 - 按对象大小排序 ====================

    #[test]
    fn test_sort_by_obj_size() {
        let config = Config::once().with_sort_key(SortKey::ObjSize);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 验证降序排序
        assert_eq!(slabs[0].name, "inode_cache"); // 512
        assert_eq!(slabs[1].name, "kmalloc-256"); // 256
        assert_eq!(slabs[2].name, "dentry"); // 192
        assert_eq!(slabs[3].name, "buffer_head"); // 104
        assert_eq!(slabs[4].name, "kmalloc-64"); // 64
    }

    // ==================== sort_slabs 测试 - 按使用率排序 ====================

    #[test]
    fn test_sort_by_use() {
        let config = Config::once().with_sort_key(SortKey::Use);
        let runner = Runner::new(config);
        let mut slabs = make_test_slabs();

        runner.sort_slabs(&mut slabs);

        // 使用率 = active_objs / num_objs * 100
        // inode_cache: 500/600 = 83.3%
        // dentry: 1000/1500 = 66.7%
        // kmalloc-64: 100/200 = 50%
        // kmalloc-256: 50/100 = 50%
        // buffer_head: 200/400 = 50%
        assert_eq!(slabs[0].name, "inode_cache"); // 83.3%
        assert_eq!(slabs[1].name, "dentry"); // 66.7%
                                             // 后面三个都是 50%，顺序取决于稳定排序
    }

    #[test]
    fn test_sort_by_use_with_zero_objs() {
        let config = Config::once().with_sort_key(SortKey::Use);
        let runner = Runner::new(config);
        let mut slabs = vec![
            make_slab("full", 100, 100, 64, 32, 1, 5, 10),
            make_slab("empty", 0, 0, 64, 32, 1, 0, 0), // 0% (num_objs = 0)
            make_slab("half", 50, 100, 64, 32, 1, 3, 5),
        ];

        runner.sort_slabs(&mut slabs);

        // 验证降序排序，0% 应该在最后
        assert_eq!(slabs[0].name, "full"); // 100%
        assert_eq!(slabs[1].name, "half"); // 50%
        assert_eq!(slabs[2].name, "empty"); // 0%
    }

    // ==================== sort_slabs 边界情况测试 ====================

    #[test]
    fn test_sort_empty_list() {
        let config = Config::once();
        let runner = Runner::new(config);
        let mut slabs: Vec<SlabInfo> = vec![];

        runner.sort_slabs(&mut slabs);

        assert!(slabs.is_empty());
    }

    #[test]
    fn test_sort_single_element() {
        let config = Config::once();
        let runner = Runner::new(config);
        let mut slabs = vec![make_slab("single", 100, 200, 64, 32, 1, 5, 10)];

        runner.sort_slabs(&mut slabs);

        assert_eq!(slabs.len(), 1);
        assert_eq!(slabs[0].name, "single");
    }

    #[test]
    fn test_sort_equal_values() {
        let config = Config::once().with_sort_key(SortKey::NumObjs);
        let runner = Runner::new(config);
        let mut slabs = vec![
            make_slab("a", 100, 200, 64, 32, 1, 5, 10),
            make_slab("b", 100, 200, 64, 32, 1, 5, 10),
            make_slab("c", 100, 200, 64, 32, 1, 5, 10),
        ];

        runner.sort_slabs(&mut slabs);

        // 所有值相等，排序应该稳定
        assert_eq!(slabs.len(), 3);
    }

    // ==================== 交互模式测试 ====================

    /// 创建测试用的 KeyEvent
    fn make_key_event(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn test_handle_key_quit_lowercase() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Char('q'), KeyModifiers::NONE);
        assert!(runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_quit_uppercase() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Char('Q'), KeyModifiers::NONE);
        assert!(runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_ctrl_c() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_escape() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Esc, KeyModifiers::NONE);
        assert!(runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_other_char() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Char('a'), KeyModifiers::NONE);
        assert!(!runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_enter() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Enter, KeyModifiers::NONE);
        assert!(!runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_arrow_up() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Up, KeyModifiers::NONE);
        assert!(!runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_arrow_down() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Down, KeyModifiers::NONE);
        assert!(!runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_space() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::Char(' '), KeyModifiers::NONE);
        assert!(!runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_c_without_ctrl() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        // 'c' without Ctrl should not quit
        let key_event = make_key_event(KeyCode::Char('c'), KeyModifiers::NONE);
        assert!(!runner.handle_key(key_event));
    }

    #[test]
    fn test_handle_key_function_key() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        let key_event = make_key_event(KeyCode::F(1), KeyModifiers::NONE);
        assert!(!runner.handle_key(key_event));
    }

    // ==================== Runner 交互模式配置测试 ====================

    #[test]
    fn test_runner_interactive_mode() {
        let config = Config::interactive();
        let runner = Runner::new(config);
        assert_eq!(runner.config.mode, RunMode::Interactive);
    }

    #[test]
    fn test_runner_interactive_with_delay() {
        let config = Config::interactive().with_delay(1.5);
        let runner = Runner::new(config);
        assert_eq!(runner.config.mode, RunMode::Interactive);
        assert_eq!(runner.config.delay, 1.5);
    }

    #[test]
    fn test_runner_interactive_with_sort_key() {
        let config = Config::interactive().with_sort_key(SortKey::CacheSize);
        let runner = Runner::new(config);
        assert_eq!(runner.config.mode, RunMode::Interactive);
        assert_eq!(runner.config.sort_key, SortKey::CacheSize);
    }
}
