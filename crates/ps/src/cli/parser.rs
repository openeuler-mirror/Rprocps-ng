//! 命令行参数解析器

use super::{ParsedArgs, ParseError, RawArgs};

/// 解析命令行参数
pub fn parse(raw: RawArgs) -> Result<ParsedArgs, ParseError> {
    // TODO: 实现完整的参数解析逻辑
    // 这里先返回默认值，后续实现
    Ok(ParsedArgs::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty() {
        let raw = RawArgs::from_vec(vec!["ps".to_string()]);
        let result = parse(raw);
        assert!(result.is_ok());
    }
}