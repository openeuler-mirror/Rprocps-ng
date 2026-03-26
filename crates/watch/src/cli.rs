//! 命令行参数解析
//!
//! 本模块负责解析命令行参数并构建配置对象。
//! 支持所有 watch 命令的选项，包括：
//! - 时间间隔控制（-n, --interval, -p, --precise）
//! - 显示选项（-t, --no-title, -w, --no-wrap）
//! - 差异检测（-d, --differences）
//! - 退出条件（-e, --errexit, -g, --chgexit, -q, --equexit）
//! - 其他选项（-b, --beep, -c, --color, -x, --exec 等）

use crate::types::Config;
use clap::{Arg, ArgAction, Command};

/// 构建 clap 命令行解析器
///
/// 创建并配置 Command 实例，定义所有支持的选项和参数。
///
/// # 返回值
///
/// 返回配置好的 Command 实例
pub fn build_cli() -> Command {
    Command::new("watch")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Execute a program periodically, showing output fullscreen")
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("interval")
                .short('n')
                .long("interval")
                .value_name("secs")
                .help("seconds to wait between updates")
                .value_parser(clap::value_parser!(f64)),
        )
        .arg(
            Arg::new("precise")
                .short('p')
                .long("precise")
                .help("attempt run command in precise intervals")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-title")
                .short('t')
                .long("no-title")
                .help("turn off header")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-wrap")
                .short('w')
                .long("no-wrap")
                .help("turn off line wrapping")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("exec")
                .short('x')
                .long("exec")
                .help("pass command to exec instead of \"sh -c\"")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("color")
                .short('c')
                .long("color")
                .help("interpret ANSI color and style sequences")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-color")
                .short('C')
                .long("no-color")
                .help("do not interpret ANSI color and style sequences")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("differences")
                .short('d')
                .long("differences")
                .value_name("permanent")
                .help("highlight changes between updates")
                .num_args(0..=1)
                .require_equals(true)
                .default_missing_value("permanent"),
        )
        .arg(
            Arg::new("errexit")
                .short('e')
                .long("errexit")
                .help("exit if command has a non-zero exit")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("chgexit")
                .short('g')
                .long("chgexit")
                .help("exit when output from command changes")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("equexit")
                .short('q')
                .long("equexit")
                .value_name("cycles")
                .help("exit when output from command does not change")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("beep")
                .short('b')
                .long("beep")
                .help("beep if command has a non-zero exit")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-rerun")
                .short('r')
                .long("no-rerun")
                .help("do not rerun program on window resize")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .help("display this help and exit")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("version")
                .short('v')
                .visible_short_alias('V')
                .long("version")
                .help("output version information and exit")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("command")
                .required_unless_present_any(["help", "version"])
                .num_args(1..)
                .help("command to execute")
                .trailing_var_arg(true),
        )
}

/// 解析命令行参数并构建配置
///
/// # 参数
///
/// - `args`: 命令行参数迭代器
///
/// # 返回值
///
/// - `Ok(Config)`: 成功解析的配置
/// - `Err(String)`: 解析错误或特殊情况（help/version）
pub fn parse_args<I, T>(args: I) -> Result<Config, String>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let cli = build_cli();

    let matches = match cli.try_get_matches_from(args) {
        Ok(m) => m,
        Err(e) => {
            return Err(e.to_string());
        }
    };

    // 检查帮助和版本标志
    if matches.get_flag("help") {
        return Err("help".to_string());
    }

    if matches.get_flag("version") {
        return Err("version".to_string());
    }

    // 从 matches 构建配置
    Config::from_matches(&matches)
}

/// 打印帮助信息
///
/// 输出 watch 命令的使用说明、选项列表和示例。
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" watch [options] command");
    println!();
    println!("Options:");
    println!("  -b, --beep             beep if command has a non-zero exit");
    println!("  -c, --color            interpret ANSI color and style sequences");
    println!("  -C, --no-color         do not interpret ANSI color and style sequences");
    println!("  -d, --differences[=<permanent>]");
    println!("                         highlight changes between updates");
    println!("  -e, --errexit          exit if command has a non-zero exit");
    println!("  -g, --chgexit          exit when output from command changes");
    println!("  -q, --equexit <cycles>");
    println!("                         exit when output from command does not change");
    println!("  -n, --interval <secs>  seconds to wait between updates");
    println!("  -p, --precise          attempt run command in precise intervals");
    println!("  -r, --no-rerun         do not rerun program on window resize");
    println!("  -t, --no-title         turn off header");
    println!("  -w, --no-wrap          turn off line wrapping");
    println!("  -x, --exec             pass command to exec instead of \"sh -c\"");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -v, --version  output version information and exit");
    println!();
    println!("For more details see watch(1).");
}

/// 打印版本信息
///
/// 输出 watch 命令的版本号。
pub fn print_version() {
    println!("watch from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ColorMode, DiffMode, ExitCondition};

    #[test]
    fn test_build_cli_creates_command() {
        let cli = build_cli();
        assert_eq!(cli.get_name(), "watch");
    }

    #[test]
    fn test_parse_args_simple() {
        let args = vec!["watch", "date"];
        let config = parse_args(args).unwrap();
        assert_eq!(config.command, vec!["date".to_string()]);
        assert_eq!(config.interval, 2.0);
    }

    #[test]
    fn test_parse_args_with_interval() {
        let args = vec!["watch", "-n", "1.5", "date"];
        let config = parse_args(args).unwrap();
        assert_eq!(config.interval, 1.5);
        assert_eq!(config.command, vec!["date".to_string()]);
    }

    #[test]
    fn test_parse_args_with_precise() {
        let args = vec!["watch", "-p", "date"];
        let config = parse_args(args).unwrap();
        assert!(config.precise);
    }

    #[test]
    fn test_parse_args_with_no_title() {
        let args = vec!["watch", "-t", "date"];
        let config = parse_args(args).unwrap();
        assert!(!config.show_title);
    }

    #[test]
    fn test_parse_args_with_no_wrap() {
        let args = vec!["watch", "-w", "date"];
        let config = parse_args(args).unwrap();
        assert!(!config.wrap);
    }

    #[test]
    fn test_parse_args_with_exec() {
        let args = vec!["watch", "-x", "date"];
        let config = parse_args(args).unwrap();
        assert!(config.use_exec);
    }

    #[test]
    fn test_parse_args_with_color() {
        let args = vec!["watch", "-c", "date"];
        let config = parse_args(args).unwrap();
        assert_eq!(config.color_mode, ColorMode::Always);
    }

    #[test]
    fn test_parse_args_with_no_color() {
        let args = vec!["watch", "-C", "date"];
        let config = parse_args(args).unwrap();
        assert_eq!(config.color_mode, ColorMode::Never);
    }

    #[test]
    fn test_parse_args_with_differences() {
        let args = vec!["watch", "-d", "date"];
        let config = parse_args(args).unwrap();
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
    }

    #[test]
    fn test_parse_args_with_errexit() {
        let args = vec!["watch", "-e", "date"];
        let config = parse_args(args).unwrap();
        assert_eq!(config.exit_condition, ExitCondition::OnError);
    }

    #[test]
    fn test_parse_args_with_chgexit() {
        let args = vec!["watch", "-g", "date"];
        let config = parse_args(args).unwrap();
        assert_eq!(config.exit_condition, ExitCondition::OnChange);
    }

    #[test]
    fn test_parse_args_with_equexit() {
        let args = vec!["watch", "-q", "5", "date"];
        let config = parse_args(args).unwrap();
        assert_eq!(config.exit_condition, ExitCondition::OnNoChange(5));
    }

    #[test]
    fn test_parse_args_with_beep() {
        let args = vec!["watch", "-b", "date"];
        let config = parse_args(args).unwrap();
        assert!(config.beep_on_error);
    }

    #[test]
    fn test_parse_args_with_no_rerun() {
        let args = vec!["watch", "-r", "date"];
        let config = parse_args(args).unwrap();
        assert!(!config.rerun_on_resize);
    }

    #[test]
    fn test_parse_args_help() {
        let args = vec!["watch", "-h"];
        let result = parse_args(args);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "help");
    }

    #[test]
    fn test_parse_args_version() {
        let args = vec!["watch", "-v"];
        let result = parse_args(args);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "version");
    }

    #[test]
    fn test_parse_args_long_options() {
        let args = vec![
            "watch",
            "--interval",
            "1.5",
            "--no-title",
            "--precise",
            "date",
        ];
        let config = parse_args(args).unwrap();
        assert_eq!(config.interval, 1.5);
        assert!(!config.show_title);
        assert!(config.precise);
    }

    #[test]
    fn test_parse_args_multiple_command_args() {
        let args = vec!["watch", "echo", "hello", "world"];
        let config = parse_args(args).unwrap();
        assert_eq!(
            config.command,
            vec!["echo".to_string(), "hello".to_string(), "world".to_string()]
        );
    }

    #[test]
    fn test_parse_args_no_command() {
        let args = vec!["watch"];
        let result = parse_args(args);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_args_invalid_interval() {
        let args = vec!["watch", "-n", "0", "date"];
        let result = parse_args(args);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_args_complex() {
        let args = vec![
            "watch", "-n", "0.5", "-p", "-t", "-d", "-c", "-e", "ls", "-la",
        ];
        let config = parse_args(args).unwrap();
        assert_eq!(config.interval, 0.5);
        assert!(config.precise);
        assert!(!config.show_title);
        assert_eq!(config.diff_mode, Some(DiffMode::Permanent));
        assert_eq!(config.color_mode, ColorMode::Always);
        assert_eq!(config.exit_condition, ExitCondition::OnError);
        assert_eq!(config.command, vec!["ls".to_string(), "-la".to_string()]);
    }
}
