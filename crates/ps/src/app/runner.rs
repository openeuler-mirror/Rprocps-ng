//! 应用运行器

use super::PsError;
use crate::config::PsConfig;
use crate::collector::{ProcessCollector, DataMapper};
use crate::domain::formatter::{create_formatter, ProcessFormatter};
use crate::domain::selector::create_selector;
use crate::domain::sorter::create_sorter;
use crate::renderer::TableRenderer;

/// PS 应用
pub struct PsApp {
    config: PsConfig,
}

impl PsApp {
    pub fn new(config: PsConfig) -> Self {
        Self { config }
    }
    
    /// 运行应用
    pub fn run(&self) -> Result<(), PsError> {
        // 1. 收集进程数据
        let mut collector = ProcessCollector::new();
        let raw_data = match &self.config.selection.mode {
            crate::config::SelectionMode::Quick(pids) => {
                collector.collect_pids(pids)?
            }
            _ => collector.collect_all()?
        };
        
        // 2. 映射到领域模型
        let mapper = DataMapper::new();
        let mut processes = mapper.map_all(raw_data)?;
        
        // 3. 选择进程
        let selector = create_selector(&self.config.selection);
        let selected: Vec<_> = processes.into_iter()
            .filter(|p| selector.should_select(p))
            .collect();
        
        // 4. 排序进程
        let sorter = create_sorter(&self.config.sort);
        let mut sorted = selected;
        sorted.sort_by(|a, b| sorter.compare(a, b));
        
        // 5. 格式化输出
        let formatter = create_formatter(&self.config.format);
        
        let formatted: Vec<_> = sorted.iter()
            .map(|p| formatter.format(p))
            .collect();
        
        // 6. 渲染输出
        let renderer = TableRenderer::new(
            self.config.output.show_header,
            self.config.output.terminal_width,
        );
        
        renderer.render(&formatter.headers(), &formatted)?;
        
        Ok(())
    }
}