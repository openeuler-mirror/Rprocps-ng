//! 表格渲染器
//!
//! 负责将格式化后的进程数据渲染为表格输出。

use super::RenderError;
use crate::domain::formatter::FormattedRow;
use std::io::Write;

/// 列对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Left,
    Right,
    Center,
}

/// 列配置
#[derive(Debug, Clone)]
pub struct ColumnConfig {
    pub width: usize,
    pub alignment: Alignment,
}

/// 表格渲染器
pub struct TableRenderer {
    show_header: bool,
    terminal_width: Option<usize>,
    column_widths: Option<Vec<usize>>,
}

impl TableRenderer {
    pub fn new(show_header: bool, terminal_width: Option<usize>) -> Self {
        Self {
            show_header,
            terminal_width,
            column_widths: None,
        }
    }
    
    /// 设置列宽
    pub fn with_column_widths(mut self, widths: Vec<usize>) -> Self {
        self.column_widths = Some(widths);
        self
    }
    
    /// 计算列宽（基于数据自动计算）
    pub fn calculate_column_widths(&self, headers: &[String], rows: &[FormattedRow]) -> Vec<usize> {
        if let Some(widths) = &self.column_widths {
            return widths.clone();
        }
        
        if headers.is_empty() {
            return Vec::new();
        }
        
        // 初始化为表头宽度
        let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
        
        // 遍历所有行，更新最大宽度
        for row in rows {
            for (i, field) in row.fields.iter().enumerate() {
                if i < widths.len() {
                    widths[i] = widths[i].max(field.len());
                }
            }
        }
        
        widths
    }
    
    /// 对齐文本
    fn align_text(text: &str, width: usize, alignment: Alignment) -> String {
        let text_len = text.len();
        
        if text_len >= width {
            return text.to_string();
        }
        
        let padding = width - text_len;
        
        match alignment {
            Alignment::Left => format!("{}{}", text, " ".repeat(padding)),
            Alignment::Right => format!("{}{}", " ".repeat(padding), text),
            Alignment::Center => {
                let left_pad = padding / 2;
                let right_pad = padding - left_pad;
                format!("{}{}{}", " ".repeat(left_pad), text, " ".repeat(right_pad))
            }
        }
    }
    
    /// 渲染表头
    pub fn render_header(&self, headers: &[String]) -> Result<(), RenderError> {
        if !self.show_header || headers.is_empty() {
            return Ok(());
        }
        
        let output = headers.join("  ");
        println!("{}", output);
        Ok(())
    }
    
    /// 渲染表头（带列宽）
    pub fn render_header_aligned(&self, headers: &[String], widths: &[usize]) -> Result<(), RenderError> {
        if !self.show_header || headers.is_empty() {
            return Ok(());
        }
        
        let mut parts = Vec::new();
        for (i, header) in headers.iter().enumerate() {
            let width = widths.get(i).copied().unwrap_or(header.len());
            // 表头默认左对齐
            parts.push(Self::align_text(header, width, Alignment::Left));
        }
        
        println!("{}", parts.join("  "));
        Ok(())
    }
    
    /// 渲染数据行
    pub fn render_rows(&self, rows: &[FormattedRow]) -> Result<(), RenderError> {
        for row in rows {
            self.render_row(row)?;
        }
        Ok(())
    }
    
    /// 渲染单行
    fn render_row(&self, row: &FormattedRow) -> Result<(), RenderError> {
        let line = if row.full_command.is_empty() {
            row.fields.join("  ")
        } else {
            format!("{}  {}", row.fields.join("  "), row.full_command)
        };
        
        // 如果设置了终端宽度，进行截断
        if let Some(width) = self.terminal_width {
            if line.len() > width {
                println!("{}", &line[..width]);
                return Ok(());
            }
        }
        
        println!("{}", line);
        Ok(())
    }
    
    /// 渲染数据行（带列宽对齐）
    pub fn render_rows_aligned(&self, rows: &[FormattedRow], widths: &[usize]) -> Result<(), RenderError> {
        for row in rows {
            self.render_row_aligned(row, widths)?;
        }
        Ok(())
    }
    
    /// 渲染单行（带列宽对齐）
    fn render_row_aligned(&self, row: &FormattedRow, widths: &[usize]) -> Result<(), RenderError> {
        let mut parts = Vec::new();
        
        for (i, field) in row.fields.iter().enumerate() {
            let width = widths.get(i).copied().unwrap_or(field.len());
            // 数字列右对齐，其他左对齐
            let alignment = if Self::is_numeric(field) {
                Alignment::Right
            } else {
                Alignment::Left
            };
            parts.push(Self::align_text(field, width, alignment));
        }
        
        let mut line = parts.join("  ");
        
        // 添加完整命令（如果有）
        if !row.full_command.is_empty() {
            line.push_str("  ");
            line.push_str(&row.full_command);
        }
        
        // 如果设置了终端宽度，进行截断
        if let Some(width) = self.terminal_width {
            if line.len() > width {
                println!("{}", &line[..width]);
                return Ok(());
            }
        }
        
        println!("{}", line);
        Ok(())
    }
    
    /// 判断字符串是否为数字
    fn is_numeric(s: &str) -> bool {
        s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-')
    }
    
    /// 完整渲染（简单版本）
    pub fn render(&self, headers: &[String], rows: &[FormattedRow]) -> Result<(), RenderError> {
        self.render_header(headers)?;
        self.render_rows(rows)?;
        Ok(())
    }
    
    /// 完整渲染（带列对齐）
    pub fn render_aligned(&self, headers: &[String], rows: &[FormattedRow]) -> Result<(), RenderError> {
        let widths = self.calculate_column_widths(headers, rows);
        self.render_header_aligned(headers, &widths)?;
        self.render_rows_aligned(rows, &widths)?;
        Ok(())
    }
    
    /// 渲染到指定的 Writer
    pub fn render_to<W: Write>(&self, writer: &mut W, headers: &[String], rows: &[FormattedRow]) -> Result<(), RenderError> {
        if self.show_header && !headers.is_empty() {
            writeln!(writer, "{}", headers.join("  "))?;
        }
        
        for row in rows {
            let line = if row.full_command.is_empty() {
                row.fields.join("  ")
            } else {
                format!("{}  {}", row.fields.join("  "), row.full_command)
            };
            
            if let Some(width) = self.terminal_width {
                if line.len() > width {
                    writeln!(writer, "{}", &line[..width])?;
                    continue;
                }
            }
            
            writeln!(writer, "{}", line)?;
        }
        
        Ok(())
    }
}

impl Default for TableRenderer {
    fn default() -> Self {
        Self::new(true, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn create_test_row(fields: Vec<&str>) -> FormattedRow {
        FormattedRow {
            fields: fields.iter().map(|s| s.to_string()).collect(),
            full_command: String::new(),
        }
    }
    
    #[test]
    fn test_renderer_creation() {
        let renderer = TableRenderer::new(true, None);
        assert!(renderer.show_header);
        assert!(renderer.terminal_width.is_none());
    }
    
    #[test]
    fn test_renderer_with_column_widths() {
        let renderer = TableRenderer::new(true, None)
            .with_column_widths(vec![10, 20, 30]);
        assert_eq!(renderer.column_widths, Some(vec![10, 20, 30]));
    }
    
    #[test]
    fn test_calculate_column_widths() {
        let renderer = TableRenderer::default();
        let headers = vec!["PID".to_string(), "USER".to_string(), "CMD".to_string()];
        let rows = vec![
            create_test_row(vec!["1", "root", "init"]),
            create_test_row(vec!["12345", "username", "long_command"]),
        ];
        
        let widths = renderer.calculate_column_widths(&headers, &rows);
        assert_eq!(widths, vec![5, 8, 12]); // max(3,1,5), max(4,4,8), max(3,4,12)
    }
    
    #[test]
    fn test_align_text_left() {
        let result = TableRenderer::align_text("test", 10, Alignment::Left);
        assert_eq!(result, "test      ");
        assert_eq!(result.len(), 10);
    }
    
    #[test]
    fn test_align_text_right() {
        let result = TableRenderer::align_text("test", 10, Alignment::Right);
        assert_eq!(result, "      test");
        assert_eq!(result.len(), 10);
    }
    
    #[test]
    fn test_align_text_center() {
        let result = TableRenderer::align_text("test", 10, Alignment::Center);
        assert_eq!(result, "   test   ");
        assert_eq!(result.len(), 10);
    }
    
    #[test]
    fn test_align_text_no_padding() {
        let result = TableRenderer::align_text("test", 4, Alignment::Left);
        assert_eq!(result, "test");
    }
    
    #[test]
    fn test_is_numeric() {
        assert!(TableRenderer::is_numeric("123"));
        assert!(TableRenderer::is_numeric("12.34"));
        assert!(TableRenderer::is_numeric("-5"));
        assert!(!TableRenderer::is_numeric("abc"));
        assert!(!TableRenderer::is_numeric("12a"));
    }
    
    #[test]
    fn test_render_to_string() {
        let renderer = TableRenderer::default();
        let headers = vec!["PID".to_string(), "CMD".to_string()];
        let rows = vec![
            create_test_row(vec!["1", "init"]),
            create_test_row(vec!["2", "kthreadd"]),
        ];
        
        let mut output = Vec::new();
        renderer.render_to(&mut output, &headers, &rows).unwrap();
        
        let result = String::from_utf8(output).unwrap();
        assert!(result.contains("PID"));
        assert!(result.contains("CMD"));
        assert!(result.contains("init"));
        assert!(result.contains("kthreadd"));
    }
    
    #[test]
    fn test_render_with_terminal_width() {
        let renderer = TableRenderer::new(true, Some(20));
        let headers = vec!["PID".to_string()];
        let rows = vec![
            FormattedRow {
                fields: vec!["1".to_string()],
                full_command: "very long command that exceeds terminal width".to_string(),
            },
        ];
        
        let mut output = Vec::new();
        renderer.render_to(&mut output, &headers, &rows).unwrap();
        
        let result = String::from_utf8(output).unwrap();
        let lines: Vec<&str> = result.lines().collect();
        // 第二行应该被截断到 20 个字符
        assert!(lines[1].len() <= 20);
    }
    
    #[test]
    fn test_render_without_header() {
        let renderer = TableRenderer::new(false, None);
        let headers = vec!["PID".to_string()];
        let rows = vec![create_test_row(vec!["1"])];
        
        let mut output = Vec::new();
        renderer.render_to(&mut output, &headers, &rows).unwrap();
        
        let result = String::from_utf8(output).unwrap();
        assert!(!result.contains("PID"));
        assert!(result.contains("1"));
    }
}