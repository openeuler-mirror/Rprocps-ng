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
    fn parse_number(&self, spec: &str) -> Result<Signal, SendError> {
        // 去除前导空格
        let spec = spec.trim();
        
        // 处理空字符串
        if spec.is_empty() {
            return Err(SendError::InvalidSignal {
                signal: 0,
            });
        }

        // 解析数字，支持负数
        let num: i32 = spec.parse().map_err(|_| SendError::InvalidSignal {
            signal: 0,
        })?;

        // 将负数转换为正数（为了兼容性）
        let num = num.abs();

        // 检查是否为 0（无效）
        if num == 0 {
            return Err(SendError::InvalidSignal {
                signal: 0,
            });
        }

        // 标准信号范围：1-31
        if (1..=31).contains(&num) {
            // 使用 StandardSignal::from_number 进行转换
            if let Some(std_sig) = StandardSignal::from_number(num) {
                return Ok(Signal::Standard(std_sig));
            }
        }

        // 实时信号范围：34-64 (SIGRTMIN 到 SIGRTMAX)
        // Linux 系统中 SIGRTMIN 通常是 34，SIGRTMAX 通常是 64
        // 我们使用偏移量 0-31 来表示实时信号
        const SIGRTMIN: i32 = 34;
        const SIGRTMAX: i32 = 64;

        if (SIGRTMIN..=SIGRTMAX).contains(&num) {
            let offset = (num - SIGRTMIN) as u8;
            return Ok(Signal::Realtime(offset));
        }

        // 信号编号超出有效范围
        Err(SendError::InvalidSignal {
            signal: num,
        })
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

    // Task 2.4: parse_number() 方法测试
    
    #[test]
    fn test_parse_number_standard_signals() {
        let parser = SignalParser::new();
        
        // 测试所有标准信号 (1-31)
        for i in 1..=31 {
            let result = parser.parse_number(&i.to_string());
            assert!(result.is_ok(), "信号 {} 应该有效", i);
            
            if let Ok(Signal::Standard(sig)) = result {
                assert_eq!(sig.number(), i, "信号编号应该匹配");
            } else {
                panic!("信号 {} 应该是标准信号", i);
            }
        }
    }

    #[test]
    fn test_parse_number_realtime_signals() {
        let parser = SignalParser::new();
        
        // 测试实时信号范围 (34-64)
        for i in 34..=64 {
            let result = parser.parse_number(&i.to_string());
            assert!(result.is_ok(), "实时信号 {} 应该有效", i);
            
            if let Ok(Signal::Realtime(offset)) = result {
                assert_eq!(offset as i32, i - 34, "实时信号偏移量应该正确");
            } else {
                panic!("信号 {} 应该是实时信号", i);
            }
        }
    }

    #[test]
    fn test_parse_number_specific_signals() {
        let parser = SignalParser::new();
        
        // SIGTERM (15)
        let result = parser.parse_number("15").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
        
        // SIGKILL (9)
        let result = parser.parse_number("9").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));
        
        // SIGHUP (1)
        let result = parser.parse_number("1").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGHUP));
        
        // SIGRTMIN (34)
        let result = parser.parse_number("34").unwrap();
        assert_eq!(result, Signal::Realtime(0));
        
        // SIGRTMIN+5 (39)
        let result = parser.parse_number("39").unwrap();
        assert_eq!(result, Signal::Realtime(5));
        
        // SIGRTMAX (64)
        let result = parser.parse_number("64").unwrap();
        assert_eq!(result, Signal::Realtime(30));
    }

    #[test]
    fn test_parse_number_negative() {
        let parser = SignalParser::new();
        
        // 负数应该被转换为正数
        let result = parser.parse_number("-15").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
        
        let result = parser.parse_number("-9").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGKILL));
        
        let result = parser.parse_number("-34").unwrap();
        assert_eq!(result, Signal::Realtime(0));
    }

    #[test]
    fn test_parse_number_with_whitespace() {
        let parser = SignalParser::new();
        
        // 前导空格
        let result = parser.parse_number("  15").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
        
        // 尾随空格
        let result = parser.parse_number("15  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
        
        // 前后空格
        let result = parser.parse_number("  15  ").unwrap();
        assert_eq!(result, Signal::Standard(StandardSignal::SIGTERM));
    }

    #[test]
    fn test_parse_number_invalid_zero() {
        let parser = SignalParser::new();
        
        let result = parser.parse_number("0");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { signal: 0 }));
    }

    #[test]
    fn test_parse_number_invalid_empty() {
        let parser = SignalParser::new();
        
        let result = parser.parse_number("");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { .. }));
        
        let result = parser.parse_number("   ");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { .. }));
    }

    #[test]
    fn test_parse_number_invalid_non_numeric() {
        let parser = SignalParser::new();
        
        let result = parser.parse_number("abc");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { .. }));
        
        let result = parser.parse_number("15a");
        assert!(result.is_err());
        
        let result = parser.parse_number("a15");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_number_invalid_out_of_range() {
        let parser = SignalParser::new();
        
        // 32-33 之间的间隙（标准信号和实时信号之间）
        let result = parser.parse_number("32");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { signal: 32 }));
        
        let result = parser.parse_number("33");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { signal: 33 }));
        
        // 超过 SIGRTMAX
        let result = parser.parse_number("65");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { signal: 65 }));
        
        let result = parser.parse_number("100");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { signal: 100 }));
        
        let result = parser.parse_number("999");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { signal: 999 }));
    }

    #[test]
    fn test_parse_number_boundary_values() {
        let parser = SignalParser::new();
        
        // 标准信号边界
        assert!(parser.parse_number("1").is_ok());  // 最小标准信号
        assert!(parser.parse_number("31").is_ok()); // 最大标准信号
        
        // 实时信号边界
        assert!(parser.parse_number("34").is_ok()); // SIGRTMIN
        assert!(parser.parse_number("64").is_ok()); // SIGRTMAX
        
        // 无效边界
        assert!(parser.parse_number("0").is_err());  // 小于最小值
        assert!(parser.parse_number("32").is_err()); // 间隙开始
        assert!(parser.parse_number("33").is_err()); // 间隙结束
        assert!(parser.parse_number("65").is_err()); // 大于最大值
    }

    #[test]
    fn test_parse_number_edge_cases() {
        let parser = SignalParser::new();
        
        // 负零
        let result = parser.parse_number("-0");
        assert!(result.is_err());
        
        // 大负数
        let result = parser.parse_number("-999");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SendError::InvalidSignal { signal: 999 }));
    }

    // 更多测试将在后续任务中添加
}
