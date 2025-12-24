//! pidof - 查找正在运行的程序的进程 ID
//!
//! 使用 libproc V2 API 实现高性能进程查找
//! 完全对齐 procps-ng 4.0.5 的 pidof 行为
//!
//! # 退出码
//!
//! - 0: 找到至少一个匹配进程
//! - 1: 未找到匹配进程
//! - 2: 参数错误或使用错误

use pidof::{cli, config::Config, runner::Runner};

fn main() {
    std::process::exit(run());
}

/// 主运行逻辑
///
/// 解析命令行参数，处理特殊选项（帮助、版本），
/// 验证参数，构建配置并执行进程查找。
///
/// # 返回值
///
/// 返回退出码：
/// - 0: 找到匹配进程
/// - 1: 未找到匹配进程或参数错误（与原生 pidof 兼容）
fn run() -> i32 {
    // 1. 解析命令行参数
    let cli_args = match cli::try_parse() {
        Ok(args) => args,
        Err(e) => {
            // 将 clap 错误转换为 procps-ng 兼容的错误消息
            handle_parse_error(&e);
            // 原生 pidof 在参数错误时返回 1，而不是 2
            return 1;
        }
    };

    // 2. 处理 -h/--help 选项
    if cli_args.help {
        cli::print_help();
        return 0;
    }

    // 3. 处理 -V/--version 选项
    if cli_args.version {
        cli::print_version();
        return 0;
    }

    // 4. 验证程序名参数
    // 与原生 pidof 兼容：没有程序名时静默返回 1
    if cli_args.programs.is_empty() {
        return 1;
    }

    // 5. 构建配置
    let config = match Config::from_cli(&cli_args) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("pidof: {}", e);
            // 原生 pidof 在配置错误时返回 1
            return 1;
        }
    };

    // 6. 创建 Runner 并执行查找
    let runner = Runner::new(config);
    runner.run()
}

/// 获取当前可执行文件的路径
///
/// 返回当前可执行文件的完整路径，用于错误消息输出。
/// 如果无法获取路径，则返回 "pidof"。
fn get_program_path() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.to_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "pidof".to_string())
}

/// 处理命令行解析错误
///
/// 将 clap 的错误消息转换为与 procps-ng pidof 兼容的格式。
///
/// # 参数
///
/// - `e`: clap 解析错误
fn handle_parse_error(e: &clap::Error) {
    let msg = e.to_string();
    let program_path = get_program_path();

    // 处理无效选项错误
    if msg.contains("unexpected argument") || msg.contains("invalid value") {
        if let Some(opt) = extract_invalid_option(&msg) {
            if opt.starts_with("--") {
                eprintln!("{}: unrecognized option '{}'", program_path, opt);
            } else {
                eprintln!(
                    "{}: invalid option -- '{}'",
                    program_path,
                    opt.trim_start_matches('-')
                );
            }
        } else {
            eprintln!("{}: {}", program_path, msg);
        }
    } else if msg.contains("a value is required") {
        // 处理缺少参数值错误
        if let Some(opt) = extract_option_for_missing_value(&msg) {
            eprintln!("{}: option requires an argument -- '{}'", program_path, opt);
        } else {
            eprintln!("{}: {}", program_path, msg);
        }
    } else {
        eprintln!("{}: {}", program_path, msg);
    }

    // 原生 pidof 在错误时输出完整帮助信息
    cli::print_help_to_stderr();
}

/// 从 clap 错误消息中提取无效选项名称
///
/// # 参数
///
/// - `msg`: clap 错误消息
///
/// # 返回值
///
/// 如果能提取到无效选项名称，返回 `Some(选项名)`；否则返回 `None`。
fn extract_invalid_option(msg: &str) -> Option<String> {
    // 匹配 "unexpected argument 'xxx'" 或 "unexpected argument '--xxx'"
    if let Some(start) = msg.find("unexpected argument '") {
        let rest = &msg[start + 21..];
        if let Some(end) = rest.find('\'') {
            return Some(rest[..end].to_string());
        }
    }
    None
}

/// 从 clap 错误消息中提取缺少参数值的选项名称
///
/// # 参数
///
/// - `msg`: clap 错误消息
///
/// # 返回值
///
/// 如果能提取到选项名称，返回 `Some(选项字符)`；否则返回 `None`。
fn extract_option_for_missing_value(msg: &str) -> Option<String> {
    // 匹配 "a value is required for '--xxx <YYY>'" 或 "a value is required for '-x <YYY>'"
    if let Some(start) = msg.find("a value is required for '") {
        let rest = &msg[start + 25..];
        if let Some(end) = rest.find('\'') {
            let opt = &rest[..end];
            // 提取短选项字符
            if opt.starts_with("--omit-pid") || opt.starts_with("-o") {
                return Some("o".to_string());
            } else if opt.starts_with("--separator") || opt.starts_with("-S") {
                return Some("S".to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== 辅助函数测试 ====================

    #[test]
    fn test_extract_invalid_option_short() {
        let msg = "error: unexpected argument '-z' found";
        let result = extract_invalid_option(msg);
        assert_eq!(result, Some("-z".to_string()));
    }

    #[test]
    fn test_extract_invalid_option_long() {
        let msg = "error: unexpected argument '--unknown' found";
        let result = extract_invalid_option(msg);
        assert_eq!(result, Some("--unknown".to_string()));
    }

    #[test]
    fn test_extract_invalid_option_none() {
        let msg = "some other error message";
        let result = extract_invalid_option(msg);
        assert!(result.is_none());
    }

    #[test]
    fn test_extract_option_for_missing_value_omit_pid() {
        let msg = "error: a value is required for '--omit-pid <PID,...>' but none was supplied";
        let result = extract_option_for_missing_value(msg);
        assert_eq!(result, Some("o".to_string()));
    }

    #[test]
    fn test_extract_option_for_missing_value_separator() {
        let msg = "error: a value is required for '--separator <SEP>' but none was supplied";
        let result = extract_option_for_missing_value(msg);
        assert_eq!(result, Some("S".to_string()));
    }

    #[test]
    fn test_extract_option_for_missing_value_short_o() {
        let msg = "error: a value is required for '-o <PID,...>' but none was supplied";
        let result = extract_option_for_missing_value(msg);
        assert_eq!(result, Some("o".to_string()));
    }

    #[test]
    fn test_extract_option_for_missing_value_short_s() {
        let msg = "error: a value is required for '-S <SEP>' but none was supplied";
        let result = extract_option_for_missing_value(msg);
        assert_eq!(result, Some("S".to_string()));
    }

    #[test]
    fn test_extract_option_for_missing_value_none() {
        let msg = "some other error message";
        let result = extract_option_for_missing_value(msg);
        assert!(result.is_none());
    }
}
