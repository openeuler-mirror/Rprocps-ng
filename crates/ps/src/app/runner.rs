//! 应用运行器

use super::PsError;
use crate::config::PsConfig;
use crate::collector::{ProcessCollector, DataMapper};
use crate::domain::formatter::{DefaultFormatter, BsdFormatter, ProcessFormatter};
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
        let collector = ProcessCollector::new();
        let raw_data = match &self.config.selection.mode {
            crate::config::SelectionMode::Quick(pids) => {
                collector.collect_pids(pids)?
            }
            _ => collector.collect_all()?
        };
        
        // 2. 映射到领域模型
        let mapper = DataMapper::new();
        let processes = mapper.map_all(raw_data)?;
        
        // 3. 选择进程（TODO: 实现选择逻辑）
        let selected = processes;
        
        // 4. 排序进程（TODO: 实现排序逻辑）
        let sorted = selected;
        
        // 5. 格式化输出
        let formatter: Box<dyn ProcessFormatter> = match self.config.format.style {
            crate::config::FormatStyle::BsdShort | crate::config::FormatStyle::BsdLong => {
                Box::new(BsdFormatter)
            }
            _ => Box::new(DefaultFormatter)
        };
        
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