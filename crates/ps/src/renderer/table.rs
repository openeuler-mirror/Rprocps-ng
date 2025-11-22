//! 表格渲染器

use super::RenderError;
use crate::domain::formatter::FormattedRow;

/// 表格渲染器
pub struct TableRenderer {
    show_header: bool,
    terminal_width: Option<usize>,
}

impl TableRenderer {
    pub fn new(show_header: bool, terminal_width: Option<usize>) -> Self {
        Self {
            show_header,
            terminal_width,
        }
    }
    
    /// 渲染表头
    pub fn render_header(&self, headers: &[String]) -> Result<(), RenderError> {
        if self.show_header {
            println!("{}", headers.join("  "));
        }
        Ok(())
    }
    
    /// 渲染数据行
    pub fn render_rows(&self, rows: &[FormattedRow]) -> Result<(), RenderError> {
        for row in rows {
            let line = if row.full_command.is_empty() {
                row.fields.join("  ")
            } else {
                format!("{}  {}", row.fields.join("  "), row.full_command)
            };
            
            // 如果设置了终端宽度，进行截断
            if let Some(width) = self.terminal_width {
                if line.len() > width {
                    println!("{}", &line[..width]);
                    continue;
                }
            }
            
            println!("{}", line);
        }
        Ok(())
    }
    
    /// 完整渲染
    pub fn render(&self, headers: &[String], rows: &[FormattedRow]) -> Result<(), RenderError> {
        self.render_header(headers)?;
        self.render_rows(rows)?;
        Ok(())
    }
}

impl Default for TableRenderer {
    fn default() -> Self {
        Self::new(true, None)
    }
}