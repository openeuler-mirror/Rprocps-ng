//! 命令行参数解析器

use super::{ParsedArgs, ParseError, RawArgs, SelectionArgs, FormatArgs, SortArgs, OutputArgs, SpecialCommand, BsdFlags, ThreadsFormat, SortKey};

/// 解析命令行参数
pub fn parse(raw: RawArgs) -> Result<ParsedArgs, ParseError> {
    let args = &raw.args;
    
    // 跳过程序名
    if args.is_empty() {
        return Ok(ParsedArgs::default());
    }
    
    let mut parsed = ParsedArgs::default();
    let mut i = 1; // 跳过程序名 args[0]
    
    // 第一遍：解析 GNU 风格参数（以 - 或 -- 开头）
    let mut extras = Vec::new();
    while i < args.len() {
        let arg = &args[i];
        
        if arg.starts_with("--") {
            i = parse_long_option(&mut parsed, args, i)?;
        } else if arg.starts_with('-') && arg.len() > 1 {
            i = parse_short_option(&mut parsed, args, i)?;
        } else {
            // 不是选项，保存到 extras 中用于 BSD 风格解析
            extras.push(arg.clone());
            i += 1;
        }
    }
    
    // 第二遍：解析 BSD 风格参数（不带 - 的参数）
    parse_bsd_style(&mut parsed, &extras)?;
    
    Ok(parsed)
}

/// 解析长选项（--xxx）
fn parse_long_option(parsed: &mut ParsedArgs, args: &[String], pos: usize) -> Result<usize, ParseError> {
    let arg = &args[pos];
    
    match arg.as_str() {
        "--help" => {
            // --help 可以带可选参数
            if pos + 1 < args.len() && !args[pos + 1].starts_with('-') {
                parsed.special = Some(SpecialCommand::Help(Some(args[pos + 1].clone())));
                return Ok(pos + 2);
            } else {
                parsed.special = Some(SpecialCommand::Help(None));
                return Ok(pos + 1);
            }
        }
        "--version" => {
            parsed.special = Some(SpecialCommand::Version);
            return Ok(pos + 1);
        }
        "--deselect" => {
            parsed.selection.deselect = true;
            return Ok(pos + 1);
        }
        "--pid" => {
            return parse_int_list(&mut parsed.selection.pids, args, pos);
        }
        "--ppid" => {
            return parse_int_list(&mut parsed.selection.ppids, args, pos);
        }
        "--quick-pid" => {
            return parse_int_list(&mut parsed.selection.quick_pids, args, pos);
        }
        "--sid" => {
            return parse_int_list(&mut parsed.selection.sids, args, pos);
        }
        "--tty" => {
            return parse_string_list(&mut parsed.selection.ttys, args, pos);
        }
        "--user" => {
            return parse_string_list(&mut parsed.selection.users, args, pos);
        }
        "--User" => {
            return parse_string_list(&mut parsed.selection.real_users, args, pos);
        }
        "--Group" => {
            return parse_string_list(&mut parsed.selection.real_groups, args, pos);
        }
        "--group" => {
            return parse_string_list(&mut parsed.selection.groups, args, pos);
        }
        "--sort" => {
            return parse_sort_keys(&mut parsed.sort.keys, args, pos);
        }
        "--cumulative" => {
            parsed.output.cumulative = true;
            return Ok(pos + 1);
        }
        "--no-headers" => {
            parsed.output.no_header = true;
            return Ok(pos + 1);
        }
        "--width" | "--cols" | "--columns" => {
            if pos + 1 >= args.len() {
                return Err(ParseError::MissingValue(arg.clone()));
            }
            let width = args[pos + 1].parse::<usize>()
                .map_err(|_| ParseError::InvalidArgument(format!("Invalid width: {}", args[pos + 1])))?;
            parsed.output.width = Some(width);
            return Ok(pos + 2);
        }
        _ => {
            return Err(ParseError::UnknownOption(arg.clone()));
        }
    }
}

/// 解析短选项（-x）
fn parse_short_option(parsed: &mut ParsedArgs, args: &[String], pos: usize) -> Result<usize, ParseError> {
    let arg = &args[pos];
    let chars: Vec<char> = arg.chars().skip(1).collect();
    
    if chars.is_empty() {
        return Ok(pos + 1);
    }
    
    // 处理单字符选项
    let ch = chars[0];
    match ch {
        'A' => {
            parsed.selection.all = true;
            Ok(pos + 1)
        }
        'e' => {
            parsed.selection.all = true;
            Ok(pos + 1)
        }
        'a' => {
            parsed.selection.all_with_tty = true;
            Ok(pos + 1)
        }
        'd' => {
            parsed.selection.all_no_leaders = true;
            Ok(pos + 1)
        }
        'N' => {
            parsed.selection.deselect = true;
            Ok(pos + 1)
        }
        'C' => {
            parse_string_list(&mut parsed.selection.commands, args, pos)
        }
        'G' => {
            parse_string_list(&mut parsed.selection.real_groups, args, pos)
        }
        'g' => {
            parse_string_list(&mut parsed.selection.groups, args, pos)
        }
        'p' => {
            parse_int_list(&mut parsed.selection.pids, args, pos)
        }
        'q' => {
            parse_int_list(&mut parsed.selection.quick_pids, args, pos)
        }
        's' => {
            parse_int_list(&mut parsed.selection.sids, args, pos)
        }
        't' => {
            parse_string_list(&mut parsed.selection.ttys, args, pos)
        }
        'u' => {
            parse_string_list(&mut parsed.selection.users, args, pos)
        }
        'U' => {
            parse_string_list(&mut parsed.selection.real_users, args, pos)
        }
        'k' => {
            parse_sort_keys(&mut parsed.sort.keys, args, pos)
        }
        'l' => {
            parsed.format.long = true;
            Ok(pos + 1)
        }
        'f' => {
            parsed.format.full = true;
            Ok(pos + 1)
        }
        'F' => {
            parsed.format.extra_full = true;
            Ok(pos + 1)
        }
        'j' => {
            parsed.format.jobs = true;
            Ok(pos + 1)
        }
        'L' => {
            parsed.format.threads = ThreadsFormat::ShowLwp;
            Ok(pos + 1)
        }
        'm' => {
            parsed.format.threads = ThreadsFormat::ShowThreads;
            Ok(pos + 1)
        }
        'T' => {
            parsed.format.threads = ThreadsFormat::ShowSpid;
            Ok(pos + 1)
        }
        'c' => {
            parsed.format.show_command_name = true;
            Ok(pos + 1)
        }
        'S' => {
            parsed.output.cumulative = true;
            Ok(pos + 1)
        }
        'V' => {
            parsed.special = Some(SpecialCommand::Version);
            Ok(pos + 1)
        }
        'h' => {
            // -h 可以带可选参数
            if pos + 1 < args.len() && !args[pos + 1].starts_with('-') {
                parsed.special = Some(SpecialCommand::Help(Some(args[pos + 1].clone())));
                Ok(pos + 2)
            } else {
                parsed.special = Some(SpecialCommand::Help(None));
                Ok(pos + 1)
            }
        }
        _ => {
            Err(ParseError::UnknownOption(format!("-{}", ch)))
        }
    }
}

/// 解析 BSD 风格参数（不带 - 的参数）
fn parse_bsd_style(parsed: &mut ParsedArgs, extras: &[String]) -> Result<(), ParseError> {
    let mut i = 0;
    while i < extras.len() {
        let arg = &extras[i];
        
        // 检查是否是纯字母标志组合
        if arg.chars().all(|c| c.is_ascii_alphabetic()) {
            // 尝试解析为 BSD 标志
            let mut all_handled = true;
            for ch in arg.chars() {
                match ch {
                    'a' => {
                        parsed.selection.bsd_flags.a = true;
                    }
                    'x' => {
                        parsed.selection.bsd_flags.x = true;
                    }
                    'r' => {
                        parsed.selection.bsd_flags.r = true;
                    }
                    't' => {
                        parsed.selection.bsd_flags.t = true;
                    }
                    'c' => {
                        parsed.format.show_command_name = true;
                    }
                    'e' => {
                        parsed.format.show_environment = true;
                    }
                    'u' => {
                        // BSD 风格的 u 表示用户导向格式
                        parsed.format.user_oriented = true;
                    }
                    'l' => {
                        parsed.format.long = true;
                        parsed.format.bsd_personality = true;
                    }
                    'H' => {
                        parsed.format.threads = ThreadsFormat::ShowLwp;
                    }
                    'L' => {
                        // BSD 风格的 L 表示显示格式说明符
                        parsed.special = Some(SpecialCommand::ShowFormatSpecifiers);
                    }
                    'm' => {
                        parsed.format.threads = ThreadsFormat::ShowThreads;
                    }
                    'S' => {
                        parsed.output.cumulative = true;
                    }
                    'n' => {
                        // 显示数字 UID 和 WCHAN
                        // 这里可以添加相应的标志
                    }
                    _ => {
                        // 未知的 BSD 标志，但不中断处理
                        all_handled = false;
                    }
                }
            }
            
            if all_handled || arg.len() > 1 {
                // 如果所有字符都被处理，或者是多字符组合，继续下一个
                i += 1;
                continue;
            }
        }
        
        // 处理特殊的 BSD 风格参数（如 p, q, t, U 后跟值）
        if arg == "p" {
            // p 后面跟 PID 列表
            i += 1;
            while i < extras.len() && !extras[i].chars().all(|c| c.is_ascii_alphabetic()) {
                for pid_str in extras[i].split(',') {
                    if let Ok(pid) = pid_str.parse::<i32>() {
                        parsed.selection.pids.push(pid);
                    }
                }
                i += 1;
            }
            continue;
        }
        
        if arg == "q" {
            // q 后面跟 PID 列表（quick mode）
            i += 1;
            while i < extras.len() && !extras[i].chars().all(|c| c.is_ascii_alphabetic()) {
                for pid_str in extras[i].split(',') {
                    if let Ok(pid) = pid_str.parse::<i32>() {
                        parsed.selection.quick_pids.push(pid);
                    }
                }
                i += 1;
            }
            continue;
        }
        
        if arg == "U" {
            // U 后面跟用户列表
            i += 1;
            while i < extras.len() && !extras[i].chars().all(|c| c.is_ascii_alphabetic()) {
                for user in extras[i].split(',') {
                    parsed.selection.users.push(user.to_string());
                }
                i += 1;
            }
            continue;
        }
        
        if arg == "k" {
            // k 后面跟排序键
            i += 1;
            while i < extras.len() && !extras[i].chars().all(|c| c.is_ascii_alphabetic()) {
                for key in extras[i].split(',') {
                    let descending = key.starts_with('-');
                    let field = if descending || key.starts_with('+') {
                        key[1..].to_string()
                    } else {
                        key.to_string()
                    };
                    parsed.sort.keys.push(SortKey::new(field, descending));
                }
                i += 1;
            }
            continue;
        }
        
        i += 1;
    }
    
    Ok(())
}

/// 解析整数列表
fn parse_int_list(target: &mut Vec<i32>, args: &[String], pos: usize) -> Result<usize, ParseError> {
    if pos + 1 >= args.len() {
        return Err(ParseError::MissingValue(args[pos].clone()));
    }
    
    let mut i = pos + 1;
    while i < args.len() && !args[i].starts_with('-') {
        for part in args[i].split(',') {
            if let Ok(n) = part.parse::<i32>() {
                target.push(n);
            }
        }
        i += 1;
    }
    
    Ok(i)
}

/// 解析字符串列表
fn parse_string_list(target: &mut Vec<String>, args: &[String], pos: usize) -> Result<usize, ParseError> {
    if pos + 1 >= args.len() {
        return Err(ParseError::MissingValue(args[pos].clone()));
    }
    
    let mut i = pos + 1;
    while i < args.len() && !args[i].starts_with('-') {
        for part in args[i].split(',') {
            if !part.is_empty() {
                target.push(part.to_string());
            }
        }
        i += 1;
    }
    
    Ok(i)
}

/// 解析排序键
fn parse_sort_keys(target: &mut Vec<SortKey>, args: &[String], pos: usize) -> Result<usize, ParseError> {
    if pos + 1 >= args.len() {
        return Err(ParseError::MissingValue(args[pos].clone()));
    }
    
    let mut i = pos + 1;
    while i < args.len() && !args[i].starts_with('-') {
        for key in args[i].split(',') {
            let descending = key.starts_with('-');
            let field = if descending || key.starts_with('+') {
                key[1..].to_string()
            } else {
                key.to_string()
            };
            target.push(SortKey::new(field, descending));
        }
        i += 1;
    }
    
    Ok(i)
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

    #[test]
    fn test_parse_help() {
        let raw = RawArgs::from_vec(vec!["ps".to_string(), "--help".to_string()]);
        let result = parse(raw).unwrap();
        assert!(matches!(result.special, Some(SpecialCommand::Help(None))));
    }

    #[test]
    fn test_parse_version() {
        let raw = RawArgs::from_vec(vec!["ps".to_string(), "--version".to_string()]);
        let result = parse(raw).unwrap();
        assert!(matches!(result.special, Some(SpecialCommand::Version)));
    }

    #[test]
    fn test_parse_all() {
        let raw = RawArgs::from_vec(vec!["ps".to_string(), "-A".to_string()]);
        let result = parse(raw).unwrap();
        assert!(result.selection.all);
    }

    #[test]
    fn test_parse_pid_list() {
        let raw = RawArgs::from_vec(vec!["ps".to_string(), "-p".to_string(), "1,2,3".to_string()]);
        let result = parse(raw).unwrap();
        assert_eq!(result.selection.pids, vec![1, 2, 3]);
    }

    #[test]
    fn test_parse_bsd_style() {
        let raw = RawArgs::from_vec(vec!["ps".to_string(), "aux".to_string()]);
        let result = parse(raw).unwrap();
        assert!(result.selection.bsd_flags.a);
        assert!(result.selection.bsd_flags.x);
    }
}