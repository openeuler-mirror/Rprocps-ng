//! 输出迭代解析器
//!
//! 解析动态命令的输出，识别迭代边界并重建屏幕状态

use std::fmt;

/// 迭代边界类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IterationBoundary {
    /// 清屏序列（ESC[2J, ESC[H等）
    ClearScreen,
    /// 光标移动到home位置（ESC[H, ESC[1;1H）
    CursorHome,
    /// 超时（一段时间没有新输出）
    Timeout,
}

/// 输出迭代解析器
pub struct IterationParser {
    /// 当前屏幕缓冲区（每行一个字符串）
    screen_buffer: Vec<String>,
    /// 光标位置 (row, col) - 0-indexed
    cursor_pos: (usize, usize),
    /// 累积的原始输出
    raw_buffer: Vec<u8>,
    /// 当前是否在转义序列中
    in_escape_sequence: bool,
    /// 转义序列缓冲区
    escape_buffer: Vec<u8>,
}

impl IterationParser {
    /// 创建新的解析器
    pub fn new() -> Self {
        Self::with_capacity(1024)
    }
    
    /// 创建新的解析器，指定初始容量
    pub fn with_capacity(capacity: usize) -> Self {
        let mut raw_buffer = Vec::new();
        raw_buffer.reserve(capacity);
        
        Self {
            screen_buffer: vec![String::new()],
            cursor_pos: (0, 0),
            raw_buffer,
            in_escape_sequence: false,
            escape_buffer: Vec::with_capacity(32), // Most escape sequences are < 32 bytes
        }
    }

    /// 处理新的输出数据，返回完成的迭代
    ///
    /// 当检测到迭代边界时，返回完成的迭代内容（原始输出和解析后的屏幕状态）
    pub fn process_output(&mut self, data: &[u8]) -> Vec<(Vec<u8>, String)> {
        let mut completed_iterations = Vec::new();
        
        // Reserve space if needed
        if self.raw_buffer.capacity() - self.raw_buffer.len() < data.len() {
            self.raw_buffer.reserve(data.len());
        }

        for &byte in data {
            self.raw_buffer.push(byte);

            // 检测转义序列开始
            if byte == 0x1b {
                // ESC
                self.in_escape_sequence = true;
                self.escape_buffer.clear();
                self.escape_buffer.push(byte);
                continue;
            }

            if self.in_escape_sequence {
                self.escape_buffer.push(byte);

                // 检查是否是完整的转义序列
                if self.is_complete_escape_sequence() {
                    // 检测迭代边界 - check before parsing
                    let boundary = self.detect_boundary_fast(&self.escape_buffer);
                    
                    if let Some(boundary) = boundary {
                        // 保存当前迭代
                        let raw_output = std::mem::take(&mut self.raw_buffer);
                        let screen_state = self.get_screen_state();
                        completed_iterations.push((raw_output, screen_state));

                        // Reserve capacity for next iteration
                        self.raw_buffer.reserve(1024);
                        
                        match boundary {
                            IterationBoundary::ClearScreen => {
                                self.screen_buffer.clear();
                                self.screen_buffer.push(String::new());
                                self.cursor_pos = (0, 0);
                            }
                            IterationBoundary::CursorHome => {
                                // 光标回到home，但不清屏
                                self.cursor_pos = (0, 0);
                            }
                            IterationBoundary::Timeout => {
                                // 超时边界不在这里处理
                            }
                        }
                    } else {
                        // 处理其他ANSI序列 - clone to avoid borrow issues
                        let escape_seq = self.escape_buffer.clone();
                        self.parse_ansi_sequence(&escape_seq);
                    }

                    self.in_escape_sequence = false;
                    self.escape_buffer.clear();
                }
                continue;
            }

            // 处理普通字符
            self.process_char(byte);
        }

        completed_iterations
    }
    
    /// 快速检测迭代边界（优化版本）
    #[inline]
    fn detect_boundary_fast(&self, escape_seq: &[u8]) -> Option<IterationBoundary> {
        if escape_seq.len() < 2 {
            return None;
        }

        // Fast path for common sequences
        match escape_seq.len() {
            4 if escape_seq == b"\x1b[2J" => Some(IterationBoundary::ClearScreen),
            3 if escape_seq == b"\x1b[H" => Some(IterationBoundary::CursorHome),
            6 if escape_seq == b"\x1b[1;1H" => Some(IterationBoundary::CursorHome),
            4 if escape_seq == b"\x1b[;H" => Some(IterationBoundary::CursorHome),
            _ => None,
        }
    }

    /// 检查转义序列是否完整
    fn is_complete_escape_sequence(&self) -> bool {
        if self.escape_buffer.len() < 2 {
            return false;
        }

        let last = *self.escape_buffer.last().unwrap();

        // CSI序列: ESC [ ... 字母
        if self.escape_buffer.len() >= 2 && self.escape_buffer[1] == b'[' {
            // CSI序列以字母结束
            return last.is_ascii_alphabetic();
        }

        // 其他转义序列通常很短
        if self.escape_buffer.len() >= 2 {
            return true;
        }

        false
    }

    /// 解析ANSI转义序列
    fn parse_ansi_sequence(&mut self, escape_seq: &[u8]) {
        if escape_seq.len() < 3 || escape_seq[1] != b'[' {
            return;
        }

        let command = *escape_seq.last().unwrap();
        let params = &escape_seq[2..escape_seq.len() - 1];

        match command {
            b'H' | b'f' => {
                // 光标定位 ESC[row;colH
                self.parse_cursor_position(params);
            }
            b'A' => {
                // 光标上移 ESC[nA
                let n = self.parse_number(params).unwrap_or(1);
                self.cursor_pos.0 = self.cursor_pos.0.saturating_sub(n);
            }
            b'B' => {
                // 光标下移 ESC[nB
                let n = self.parse_number(params).unwrap_or(1);
                self.cursor_pos.0 += n;
                self.ensure_line_exists(self.cursor_pos.0);
            }
            b'C' => {
                // 光标右移 ESC[nC
                let n = self.parse_number(params).unwrap_or(1);
                self.cursor_pos.1 += n;
            }
            b'D' => {
                // 光标左移 ESC[nD
                let n = self.parse_number(params).unwrap_or(1);
                self.cursor_pos.1 = self.cursor_pos.1.saturating_sub(n);
            }
            b'K' => {
                // 清除行 ESC[K (从光标到行尾)
                self.clear_line(params);
            }
            b'J' => {
                // 清除屏幕 ESC[nJ
                self.clear_screen(params);
            }
            _ => {
                // 忽略其他序列（颜色、样式等）
            }
        }
    }

    /// 解析光标位置参数
    fn parse_cursor_position(&mut self, params: &[u8]) {
        let params_str = String::from_utf8_lossy(params);
        let parts: Vec<&str> = params_str.split(';').collect();

        let row = if parts.is_empty() || parts[0].is_empty() {
            1
        } else {
            parts[0].parse::<usize>().unwrap_or(1)
        };

        let col = if parts.len() < 2 || parts[1].is_empty() {
            1
        } else {
            parts[1].parse::<usize>().unwrap_or(1)
        };

        // 转换为0-indexed
        self.cursor_pos = (row.saturating_sub(1), col.saturating_sub(1));
        self.ensure_line_exists(self.cursor_pos.0);
    }

    /// 解析数字参数
    fn parse_number(&self, params: &[u8]) -> Option<usize> {
        if params.is_empty() {
            return None;
        }
        let params_str = String::from_utf8_lossy(params);
        params_str.parse::<usize>().ok()
    }

    /// 清除行
    fn clear_line(&mut self, params: &[u8]) {
        let mode = self.parse_number(params).unwrap_or(0);
        let (row, col) = self.cursor_pos;

        self.ensure_line_exists(row);

        match mode {
            0 => {
                // 从光标到行尾
                if col < self.screen_buffer[row].len() {
                    self.screen_buffer[row].truncate(col);
                }
            }
            1 => {
                // 从行首到光标
                let remaining = if col < self.screen_buffer[row].len() {
                    self.screen_buffer[row][col..].to_string()
                } else {
                    String::new()
                };
                self.screen_buffer[row] = " ".repeat(col) + &remaining;
            }
            2 => {
                // 整行
                self.screen_buffer[row].clear();
            }
            _ => {}
        }
    }

    /// 清除屏幕
    fn clear_screen(&mut self, params: &[u8]) {
        let mode = self.parse_number(params).unwrap_or(0);

        match mode {
            0 => {
                // 从光标到屏幕尾
                let (row, col) = self.cursor_pos;
                if row < self.screen_buffer.len() {
                    if col < self.screen_buffer[row].len() {
                        self.screen_buffer[row].truncate(col);
                    }
                    self.screen_buffer.truncate(row + 1);
                }
            }
            1 => {
                // 从屏幕首到光标
                let (row, col) = self.cursor_pos;
                for i in 0..row {
                    if i < self.screen_buffer.len() {
                        self.screen_buffer[i].clear();
                    }
                }
                if row < self.screen_buffer.len() && col > 0 {
                    let remaining = if col < self.screen_buffer[row].len() {
                        self.screen_buffer[row][col..].to_string()
                    } else {
                        String::new()
                    };
                    self.screen_buffer[row] = " ".repeat(col) + &remaining;
                }
            }
            2 => {
                // 整个屏幕
                self.screen_buffer.clear();
                self.screen_buffer.push(String::new());
                self.cursor_pos = (0, 0);
            }
            _ => {}
        }
    }

    /// 处理普通字符
    fn process_char(&mut self, byte: u8) {
        match byte {
            b'\n' => {
                // 换行
                self.cursor_pos.0 += 1;
                self.cursor_pos.1 = 0;
                self.ensure_line_exists(self.cursor_pos.0);
            }
            b'\r' => {
                // 回车
                self.cursor_pos.1 = 0;
            }
            b'\t' => {
                // 制表符 - 移动到下一个8的倍数位置
                let next_tab = ((self.cursor_pos.1 / 8) + 1) * 8;
                self.cursor_pos.1 = next_tab;
            }
            b'\x08' => {
                // 退格
                if self.cursor_pos.1 > 0 {
                    self.cursor_pos.1 -= 1;
                }
            }
            _ if (0x20..0x7f).contains(&byte) => {
                // 可打印ASCII字符
                let (row, col) = self.cursor_pos;
                self.ensure_line_exists(row);

                let line = &mut self.screen_buffer[row];

                // 扩展行以容纳新字符 - optimized
                if col >= line.len() {
                    let spaces_needed = col - line.len() + 1;
                    line.reserve(spaces_needed);
                    for _ in 0..spaces_needed {
                        line.push(' ');
                    }
                }

                // 替换字符 - use unsafe for better performance
                unsafe {
                    let bytes = line.as_bytes_mut();
                    bytes[col] = byte;
                }

                self.cursor_pos.1 += 1;
            }
            _ => {
                // 忽略其他控制字符
            }
        }
    }

    /// 确保指定行存在
    fn ensure_line_exists(&mut self, row: usize) {
        while self.screen_buffer.len() <= row {
            self.screen_buffer.push(String::new());
        }
    }

    /// 获取当前屏幕状态
    pub fn get_screen_state(&self) -> String {
        // Pre-calculate approximate size to reduce allocations
        let approx_size: usize = self.screen_buffer.iter()
            .map(|line| line.len() + 1) // +1 for newline
            .sum();
        
        let mut result = String::with_capacity(approx_size);
        
        for (i, line) in self.screen_buffer.iter().enumerate() {
            if i > 0 {
                result.push('\n');
            }
            result.push_str(line.trim_end());
        }
        
        result
    }

    /// 重置解析器状态
    pub fn reset(&mut self) {
        self.screen_buffer.clear();
        self.screen_buffer.push(String::new());
        self.cursor_pos = (0, 0);
        self.raw_buffer.clear();
        self.in_escape_sequence = false;
        self.escape_buffer.clear();
    }

    /// 完成当前迭代（用于超时等情况）
    pub fn finish_current_iteration(&mut self) -> Option<(Vec<u8>, String)> {
        if self.raw_buffer.is_empty() {
            return None;
        }

        let raw_output = std::mem::take(&mut self.raw_buffer);
        let screen_state = self.get_screen_state();
        
        // Reserve capacity for next iteration
        self.raw_buffer.reserve(1024);

        Some((raw_output, screen_state))
    }

    /// 清理内存缓冲区，释放资源
    pub fn cleanup(&mut self) {
        self.screen_buffer.clear();
        self.screen_buffer.shrink_to_fit();
        self.raw_buffer.clear();
        self.raw_buffer.shrink_to_fit();
        self.escape_buffer.clear();
        self.escape_buffer.shrink_to_fit();
    }
}

impl Drop for IterationParser {
    fn drop(&mut self) {
        // 确保内存被释放
        self.cleanup();
    }
}

impl Default for IterationParser {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for IterationParser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IterationParser")
            .field("cursor_pos", &self.cursor_pos)
            .field("screen_lines", &self.screen_buffer.len())
            .field("raw_buffer_size", &self.raw_buffer.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iteration_parser_new() {
        let parser = IterationParser::new();
        assert_eq!(parser.cursor_pos, (0, 0));
        assert_eq!(parser.screen_buffer.len(), 1);
        assert!(parser.raw_buffer.is_empty());
    }

    #[test]
    fn test_detect_clear_screen_sequence() {
        let parser = IterationParser::new();
        let boundary = parser.detect_boundary_fast(b"\x1b[2J");
        assert_eq!(boundary, Some(IterationBoundary::ClearScreen));
    }

    #[test]
    fn test_detect_cursor_home_sequence() {
        let parser = IterationParser::new();
        
        let boundary = parser.detect_boundary_fast(b"\x1b[H");
        assert_eq!(boundary, Some(IterationBoundary::CursorHome));
        
        let boundary = parser.detect_boundary_fast(b"\x1b[1;1H");
        assert_eq!(boundary, Some(IterationBoundary::CursorHome));
        
        let boundary = parser.detect_boundary_fast(b"\x1b[;H");
        assert_eq!(boundary, Some(IterationBoundary::CursorHome));
    }

    #[test]
    fn test_process_simple_text() {
        let mut parser = IterationParser::new();
        let iterations = parser.process_output(b"Hello");
        assert_eq!(iterations.len(), 0); // No boundary detected
        assert_eq!(parser.get_screen_state(), "Hello");
    }

    #[test]
    fn test_process_text_with_newline() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Line1\nLine2");
        assert_eq!(parser.get_screen_state(), "Line1\nLine2");
    }

    #[test]
    fn test_process_clear_screen_boundary() {
        let mut parser = IterationParser::new();
        parser.process_output(b"First");
        let iterations = parser.process_output(b"\x1b[2J");
        
        assert_eq!(iterations.len(), 1);
        let (raw, parsed) = &iterations[0];
        assert_eq!(String::from_utf8_lossy(raw), "First\x1b[2J");
        assert_eq!(parsed, "First");
        
        // After clear screen, buffer should be reset
        assert_eq!(parser.get_screen_state(), "");
    }

    #[test]
    fn test_process_cursor_home_boundary() {
        let mut parser = IterationParser::new();
        parser.process_output(b"First");
        let iterations = parser.process_output(b"\x1b[H");
        
        assert_eq!(iterations.len(), 1);
        assert_eq!(parser.cursor_pos, (0, 0));
    }

    #[test]
    fn test_cursor_positioning() {
        let mut parser = IterationParser::new();
        parser.process_output(b"\x1b[5;10H");
        assert_eq!(parser.cursor_pos, (4, 9)); // 0-indexed
    }

    #[test]
    fn test_cursor_movement_up() {
        let mut parser = IterationParser::new();
        parser.cursor_pos = (5, 5);
        parser.process_output(b"\x1b[3A");
        assert_eq!(parser.cursor_pos, (2, 5));
    }

    #[test]
    fn test_cursor_movement_down() {
        let mut parser = IterationParser::new();
        parser.process_output(b"\x1b[3B");
        assert_eq!(parser.cursor_pos, (3, 0));
    }

    #[test]
    fn test_cursor_movement_right() {
        let mut parser = IterationParser::new();
        parser.process_output(b"\x1b[5C");
        assert_eq!(parser.cursor_pos, (0, 5));
    }

    #[test]
    fn test_cursor_movement_left() {
        let mut parser = IterationParser::new();
        parser.cursor_pos = (0, 10);
        parser.process_output(b"\x1b[3D");
        assert_eq!(parser.cursor_pos, (0, 7));
    }

    #[test]
    fn test_clear_line_to_end() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Hello World");
        parser.cursor_pos = (0, 5);
        parser.process_output(b"\x1b[K");
        assert_eq!(parser.get_screen_state(), "Hello");
    }

    #[test]
    fn test_clear_entire_line() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Hello World");
        parser.cursor_pos = (0, 5);
        parser.process_output(b"\x1b[2K");
        assert_eq!(parser.get_screen_state(), "");
    }

    #[test]
    fn test_screen_state_reconstruction() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Line1\nLine2\nLine3");
        assert_eq!(parser.get_screen_state(), "Line1\nLine2\nLine3");
    }

    #[test]
    fn test_partial_update_with_cursor_positioning() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Hello\n");
        let iterations = parser.process_output(b"\x1b[1;1H"); // Move to (1,1) - triggers boundary
        
        assert_eq!(iterations.len(), 1); // Cursor home triggers boundary
        
        // After cursor home boundary, screen buffer is NOT cleared, only cursor resets
        // But raw_buffer is cleared, so we start accumulating new raw output
        parser.process_output(b"X");
        // The 'X' overwrites the first character at position (0,0)
        assert_eq!(parser.get_screen_state(), "Xello\n");
    }

    #[test]
    fn test_reset() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Some text");
        parser.reset();
        
        assert_eq!(parser.cursor_pos, (0, 0));
        assert_eq!(parser.screen_buffer.len(), 1);
        assert!(parser.raw_buffer.is_empty());
        assert_eq!(parser.get_screen_state(), "");
    }

    #[test]
    fn test_finish_current_iteration() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Test");
        
        let result = parser.finish_current_iteration();
        assert!(result.is_some());
        
        let (raw, parsed) = result.unwrap();
        assert_eq!(String::from_utf8_lossy(&raw), "Test");
        assert_eq!(parsed, "Test");
        
        // Buffer should be cleared
        assert!(parser.raw_buffer.is_empty());
    }

    #[test]
    fn test_finish_current_iteration_empty() {
        let mut parser = IterationParser::new();
        let result = parser.finish_current_iteration();
        assert!(result.is_none());
    }

    #[test]
    fn test_multiple_iterations() {
        let mut parser = IterationParser::new();
        
        parser.process_output(b"Iteration 1");
        let iter1 = parser.process_output(b"\x1b[2J");
        assert_eq!(iter1.len(), 1);
        
        parser.process_output(b"Iteration 2");
        let iter2 = parser.process_output(b"\x1b[H");
        assert_eq!(iter2.len(), 1);
        
        let (_, parsed1) = &iter1[0];
        let (_, parsed2) = &iter2[0];
        assert_eq!(parsed1, "Iteration 1");
        assert_eq!(parsed2, "Iteration 2");
    }

    #[test]
    fn test_carriage_return() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Hello\rWorld");
        // Carriage return moves cursor to start of line, then "World" overwrites
        assert_eq!(parser.get_screen_state(), "World");
    }

    #[test]
    fn test_tab_character() {
        let mut parser = IterationParser::new();
        parser.process_output(b"A\tB");
        // Tab moves to next 8-column boundary
        assert_eq!(parser.cursor_pos.1, 9); // After 'B' at position 8
    }

    #[test]
    fn test_backspace() {
        let mut parser = IterationParser::new();
        parser.process_output(b"Hello");
        parser.process_output(b"\x08\x08");
        assert_eq!(parser.cursor_pos, (0, 3));
    }

    #[test]
    fn test_cleanup() {
        let mut parser = IterationParser::new();
        
        // 添加大量数据
        for _ in 0..1000 {
            parser.process_output(b"Test data\n");
        }
        
        // 清理
        parser.cleanup();
        
        // 验证缓冲区已清空且容量已收缩
        assert_eq!(parser.screen_buffer.len(), 0);
        assert_eq!(parser.screen_buffer.capacity(), 0);
        assert_eq!(parser.raw_buffer.len(), 0);
        assert_eq!(parser.raw_buffer.capacity(), 0);
        assert_eq!(parser.escape_buffer.len(), 0);
        assert_eq!(parser.escape_buffer.capacity(), 0);
    }

    #[test]
    fn test_drop_calls_cleanup() {
        let mut parser = IterationParser::new();
        
        // 添加数据
        for _ in 0..100 {
            parser.process_output(b"Test\n");
        }
        
        // Drop会自动调用cleanup
        drop(parser);
        
        // 测试通过表示没有panic或内存泄漏
    }
}
