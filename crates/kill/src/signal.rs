//! 信号处理模块
//!
//! 本模块提供以下功能：
//! - 从多种格式解析信号规范（数字、名称、实时信号）
//! - 通过编号或名称查找信号
//! - 以不同格式列出可用信号
//! - 在信号表示之间转换
//!
//! # 示例
//!
//! ```no_run
//! use kill::signal::SignalParser;
//! use kill::types::Signal;
//!
//! let parser = SignalParser::new();
//!
//! // 通过数字解析信号
//! let sig = parser.parse("9").unwrap();
//! assert_eq!(sig, Signal::Standard(kill::types::StandardSignal::SIGKILL));
//!
//! // 通过名称解析信号
//! let sig = parser.parse("SIGTERM").unwrap();
//! assert_eq!(sig, Signal::Standard(kill::types::StandardSignal::SIGTERM));
//!
//! // 通过短名称解析信号
//! let sig = parser.parse("TERM").unwrap();
//! assert_eq!(sig, Signal::Standard(kill::types::StandardSignal::SIGTERM));
//! ```

use crate::types::{ListFormat, SendError, Signal, StandardSignal};
use std::collections::HashMap;

/// 信号解析器，用于将字符串规范转换为 Signal 类型
///
/// 解析器支持多种输入格式：
/// - 数字格式: "9", "15", "34"
/// - 完整名称: "SIGTERM", "SIGKILL", "SIGRTMIN+4"
/// - 短名称: "TERM", "KILL"
/// - 负数: "-9" (为了兼容性)
///
/// # 示例
///
/// ```no_run
/// use kill::signal::SignalParser;
///
/// let parser = SignalParser::new();
///
/// // 以下都会解析为 SIGTERM
/// assert!(parser.parse("15").is_ok());
/// assert!(parser.parse("SIGTERM").is_ok());
/// assert!(parser.parse("TERM").is_ok());
/// ```
#[derive(Debug, Clone)]
pub struct SignalParser {
    /// 从信号名称（完整名称和短名称）到 StandardSignal 的映射
    name_map: HashMap<String, StandardSignal>,
    /// 从信号编号到 StandardSignal 的映射
    number_map: HashMap<i32, StandardSignal>,
}

impl SignalParser {
    /// 创建一个新的信号解析器，并预填充查找表
    ///
    /// # 示例
    ///
    /// ```
    /// use kill::signal::SignalParser;
    ///
    /// let parser = SignalParser::new();
    /// ```
    pub fn new() -> Self {
        let name_map = HashMap::new();
        let number_map = HashMap::new();

        // 填充所有标准信号的映射
        // 这将在 Task 2.2 中实现
        
        Self {
            name_map,
            number_map,
        }
    }

    /// 将信号规范字符串解析为 Signal
    ///
    /// 支持多种格式：
    /// - 数字: "9", "15"
    /// - 完整名称: "SIGTERM", "SIGKILL"
    /// - 短名称: "TERM", "KILL"
    /// - 实时信号: "SIGRTMIN", "SIGRTMIN+4", "SIGRTMAX-2"
    /// - 负数: "-9" (转换为正数)
    ///
    /// # 参数
    ///
    /// * `spec` - 信号规范字符串
    ///
    /// # 返回值
    ///
    /// * `Ok(Signal)` - 成功解析的信号
    /// * `Err(SendError)` - 无效的信号规范
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::signal::SignalParser;
    ///
    /// let parser = SignalParser::new();
    ///
    /// // 通过数字解析
    /// let sig = parser.parse("9").unwrap();
    ///
    /// // 通过名称解析
    /// let sig = parser.parse("SIGTERM").unwrap();
    ///
    /// // 解析实时信号
    /// let sig = parser.parse("SIGRTMIN+4").unwrap();
    /// ```
    pub fn parse(&self, _spec: &str) -> Result<Signal, SendError> {
        // 实现将在 Tasks 2.4-2.6 中添加
        todo!("信号解析将在 Tasks 2.4-2.6 中实现")
    }

    /// 解析数字格式的信号规范
    ///
    /// 处理正数和负数。
    /// 负数会被转换为正数（为了兼容性）。
    ///
    /// # 参数
    ///
    /// * `spec` - 数字字符串（例如 "9", "-15"）
    ///
    /// # 返回值
    ///
    /// * `Ok(Signal)` - 有效的信号编号
    /// * `Err(SendError)` - 无效的数字或超出范围
    fn parse_number(&self, _spec: &str) -> Result<Signal, SendError> {
        // 实现在 Task 2.4
        todo!("数字解析将在 Task 2.4 中实现")
    }

    /// 解析命名格式的信号规范
    ///
    /// 支持完整名称（SIGTERM）和短名称（TERM）。
    /// 不区分大小写匹配。
    ///
    /// # 参数
    ///
    /// * `spec` - 信号名称（例如 "SIGTERM", "TERM"）
    ///
    /// # 返回值
    ///
    /// * `Ok(Signal)` - 有效的信号名称
    /// * `Err(SendError)` - 未知的信号名称
    fn parse_name(&self, _spec: &str) -> Result<Signal, SendError> {
        // 实现在 Task 2.5
        todo!("名称解析将在 Task 2.5 中实现")
    }

    /// 解析实时信号规范
    ///
    /// 支持的格式：
    /// - "SIGRTMIN" 或 "RTMIN" - 第一个实时信号
    /// - "SIGRTMAX" 或 "RTMAX" - 最后一个实时信号
    /// - "SIGRTMIN+N" 或 "RTMIN+N" - 从最小值偏移
    /// - "SIGRTMAX-N" 或 "RTMAX-N" - 从最大值偏移
    ///
    /// # 参数
    ///
    /// * `spec` - 实时信号规范
    ///
    /// # 返回值
    ///
    /// * `Ok(Signal)` - 有效的实时信号
    /// * `Err(SendError)` - 无效的规范或超出范围
    fn parse_realtime(&self, _spec: &str) -> Result<Signal, SendError> {
        // 实现在 Task 2.6
        todo!("实时信号解析将在 Task 2.6 中实现")
    }

    /// 以指定格式列出所有可用信号
    ///
    /// # 参数
    ///
    /// * `format` - 输出格式（Table、OneLine 或 Query）
    ///
    /// # 返回值
    ///
    /// 包含信号列表的格式化字符串
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use kill::signal::SignalParser;
    /// use kill::types::ListFormat;
    ///
    /// let parser = SignalParser::new();
    ///
    /// // 表格格式（默认）
    /// let table = parser.list_signals(ListFormat::Table);
    ///
    /// // 单行格式
    /// let oneline = parser.list_signals(ListFormat::OneLine);
    /// ```
    pub fn list_signals(&self, _format: ListFormat) -> String {
        // 实现在 Task 2.7
        todo!("信号列表将在 Task 2.7 中实现")
    }

    /// 以表格格式格式化信号
    ///
    /// 输出格式：
    /// ```text
    ///  1) SIGHUP       2) SIGINT       3) SIGQUIT      4) SIGILL
    ///  5) SIGTRAP      6) SIGABRT      7) SIGBUS       8) SIGFPE
    /// ...
    /// ```
    fn format_table(&self) -> String {
        // 实现在 Task 2.7
        todo!()
    }

    /// 以单行格式格式化信号
    ///
    /// 输出格式：
    /// ```text
    /// HUP INT QUIT ILL TRAP ABRT BUS FPE KILL USR1 SEGV USR2 PIPE ALRM TERM
    /// ```
    fn format_oneline(&self) -> String {
        // 实现在 Task 2.7
        todo!()
    }

    /// 查询特定信号并返回其信息
    ///
    /// # 参数
    ///
    /// * `spec` - 要查询的信号规范
    ///
    /// # 返回值
    ///
    /// 包含信号信息的格式化字符串
    fn format_query(&self, _spec: &str) -> Result<String, SendError> {
        // 实现在 Task 2.7
        todo!()
    }
}

impl Default for SignalParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_creation() {
        let parser = SignalParser::new();
        // 基本冒烟测试 - 解析器应该成功创建
        assert_eq!(parser.name_map.len(), 0); // 将在 Task 2.2 中填充
        assert_eq!(parser.number_map.len(), 0); // 将在 Task 2.2 中填充
    }

    #[test]
    fn test_parser_default() {
        let parser = SignalParser::default();
        // Default 应该与 new() 工作方式相同
        assert_eq!(parser.name_map.len(), 0);
        assert_eq!(parser.number_map.len(), 0);
    }

    // 更多测试将在 Task 2.8 中添加
}
