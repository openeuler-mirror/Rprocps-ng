//! 命令行参数解析
//!
//! 本模块负责解析命令行参数并构建配置对象。
//! 支持所有 watch 命令的选项，包括：
//! - 时间间隔控制（-n, --interval, -p, --precise）
//! - 显示选项（-t, --no-title, -w, --no-wrap）
//! - 差异检测（-d, --differences）
//! - 退出条件（-e, --errexit, -g, --chgexit, -q, --equexit）
//! - 其他选项（-b, --beep, -c, --color, -x, --exec 等）

/// 命令行参数解析器
///
/// 负责解析命令行参数并构建配置对象。
///
/// # 示例
///
/// ```
/// use watch::cli::ArgParser;
///
/// let args = vec!["watch".to_string(), "-n".to_string(), "1".to_string(), "date".to_string()];
/// let mut parser = ArgParser::new(args);
/// // 解析参数...
/// ```
pub struct ArgParser {
    /// 命令行参数列表
    args: Vec<String>,
    
    /// 当前解析位置
    current: usize,
}

impl ArgParser {
    /// 创建新的参数解析器
    ///
    /// # 参数
    ///
    /// - `args`: 命令行参数列表（通常来自 `std::env::args()`）
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let parser = ArgParser::new(args);
    /// ```
    pub fn new(args: Vec<String>) -> Self {
        Self {
            args,
            current: 0,
        }
    }

    /// 查看当前参数但不移动位置
    ///
    /// # 返回值
    ///
    /// - `Some(&String)`: 当前参数的引用
    /// - `None`: 没有更多参数
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let parser = ArgParser::new(args);
    /// assert_eq!(parser.peek(), Some(&"watch".to_string()));
    /// ```
    pub fn peek(&self) -> Option<&String> {
        self.args.get(self.current)
    }

    /// 获取下一个参数的引用并移动位置
    ///
    /// # 返回值
    ///
    /// - `Some(&String)`: 下一个参数的引用
    /// - `None`: 没有更多参数
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// assert_eq!(parser.next_arg(), Some(&"watch".to_string()));
    /// assert_eq!(parser.next_arg(), Some(&"date".to_string()));
    /// assert_eq!(parser.next_arg(), None);
    /// ```
    pub fn next_arg(&mut self) -> Option<&String> {
        let arg = self.args.get(self.current);
        if arg.is_some() {
            self.current += 1;
        }
        arg
    }

    /// 检查是否还有更多参数
    ///
    /// # 返回值
    ///
    /// - `true`: 还有参数可以读取
    /// - `false`: 已经到达参数列表末尾
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// assert!(parser.has_more());
    /// parser.next();
    /// assert!(!parser.has_more());
    /// ```
    pub fn has_more(&self) -> bool {
        self.current < self.args.len()
    }

    /// 获取当前位置
    ///
    /// # 返回值
    ///
    /// 当前解析位置的索引
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// assert_eq!(parser.position(), 0);
    /// parser.next();
    /// assert_eq!(parser.position(), 1);
    /// ```
    pub fn position(&self) -> usize {
        self.current
    }

    /// 重置解析器到指定位置
    ///
    /// # 参数
    ///
    /// - `pos`: 要设置的位置
    ///
    /// # 示例
    ///
    /// ```
    /// use watch::cli::ArgParser;
    ///
    /// let args = vec!["watch".to_string(), "date".to_string()];
    /// let mut parser = ArgParser::new(args);
    /// parser.next();
    /// parser.next();
    /// parser.reset(0);
    /// assert_eq!(parser.position(), 0);
    /// ```
    pub fn reset(&mut self, pos: usize) {
        self.current = pos;
    }
}

impl Iterator for ArgParser {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        let arg = self.args.get(self.current).cloned();
        if arg.is_some() {
            self.current += 1;
        }
        arg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let parser = ArgParser::new(args.clone());
        assert_eq!(parser.position(), 0);
        assert!(parser.has_more());
    }

    #[test]
    fn test_peek() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let parser = ArgParser::new(args);
        
        assert_eq!(parser.peek(), Some(&"watch".to_string()));
        // peek 不应该移动位置
        assert_eq!(parser.peek(), Some(&"watch".to_string()));
        assert_eq!(parser.position(), 0);
    }

    #[test]
    fn test_peek_empty() {
        let args: Vec<String> = vec![];
        let parser = ArgParser::new(args);
        assert_eq!(parser.peek(), None);
    }

    #[test]
    fn test_next_arg() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let mut parser = ArgParser::new(args);
        
        assert_eq!(parser.next_arg(), Some(&"watch".to_string()));
        assert_eq!(parser.position(), 1);
        assert_eq!(parser.next_arg(), Some(&"date".to_string()));
        assert_eq!(parser.position(), 2);
        assert_eq!(parser.next_arg(), None);
        assert_eq!(parser.position(), 2);
    }

    #[test]
    fn test_next_arg_empty() {
        let args: Vec<String> = vec![];
        let mut parser = ArgParser::new(args);
        assert_eq!(parser.next_arg(), None);
    }

    #[test]
    fn test_has_more() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let mut parser = ArgParser::new(args);
        
        assert!(parser.has_more());
        parser.next_arg();
        assert!(parser.has_more());
        parser.next_arg();
        assert!(!parser.has_more());
    }

    #[test]
    fn test_has_more_empty() {
        let args: Vec<String> = vec![];
        let parser = ArgParser::new(args);
        assert!(!parser.has_more());
    }

    #[test]
    fn test_position() {
        let args = vec!["watch".to_string(), "-n".to_string(), "1".to_string()];
        let mut parser = ArgParser::new(args);
        
        assert_eq!(parser.position(), 0);
        parser.next_arg();
        assert_eq!(parser.position(), 1);
        parser.next_arg();
        assert_eq!(parser.position(), 2);
    }

    #[test]
    fn test_reset() {
        let args = vec!["watch".to_string(), "date".to_string()];
        let mut parser = ArgParser::new(args);
        
        parser.next_arg();
        parser.next_arg();
        assert_eq!(parser.position(), 2);
        
        parser.reset(0);
        assert_eq!(parser.position(), 0);
        assert_eq!(parser.peek(), Some(&"watch".to_string()));
    }

    #[test]
    fn test_peek_and_next_combination() {
        let args = vec!["watch".to_string(), "-n".to_string(), "1".to_string()];
        let mut parser = ArgParser::new(args);
        
        // peek 不移动位置
        assert_eq!(parser.peek(), Some(&"watch".to_string()));
        assert_eq!(parser.position(), 0);
        
        // next_arg 移动位置
        assert_eq!(parser.next_arg(), Some(&"watch".to_string()));
        assert_eq!(parser.position(), 1);
        
        // 再次 peek
        assert_eq!(parser.peek(), Some(&"-n".to_string()));
        assert_eq!(parser.position(), 1);
    }

    #[test]
    fn test_multiple_resets() {
        let args = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let mut parser = ArgParser::new(args);
        
        parser.next_arg(); // pos = 1
        parser.reset(2);
        assert_eq!(parser.position(), 2);
        assert_eq!(parser.peek(), Some(&"c".to_string()));
        
        parser.reset(0);
        assert_eq!(parser.position(), 0);
        assert_eq!(parser.peek(), Some(&"a".to_string()));
    }

    #[test]
    fn test_single_argument() {
        let args = vec!["watch".to_string()];
        let mut parser = ArgParser::new(args);
        
        assert!(parser.has_more());
        assert_eq!(parser.next_arg(), Some(&"watch".to_string()));
        assert!(!parser.has_more());
        assert_eq!(parser.next_arg(), None);
    }
}
