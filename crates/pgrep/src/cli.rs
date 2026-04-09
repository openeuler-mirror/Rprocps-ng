//! 命令行参数解析
//!
//! 使用 clap 解析 pgrep 命令行参数，与 procps-ng 版本完全兼容。

use crate::config::Config;
use crate::error::PgrepError;

/// pgrep 命令行参数
#[derive(Debug, Default, Clone)]
pub struct Cli {
    pub list_name: bool,
    pub list_full: bool,
    pub delimiter: Option<String>,
    pub full: bool,
    pub exact: bool,
    pub ignore_case: bool,
    pub newest: bool,
    pub oldest: bool,
    pub older: Option<u64>,
    pub count: bool,
    pub inverse: bool,
    pub lightweight: bool,
    pub euid: Option<String>,
    pub uid: Option<String>,
    pub pgroup: Option<String>,
    pub group: Option<String>,
    pub terminal: Option<String>,
    pub parent: Option<String>,
    pub session: Option<String>,
    pub runstates: Option<String>,
    pub ignore_ancestors: bool,
    pub pidfile: Option<String>,
    pub logpidfile: bool,
    pub cgroup: Option<String>,
    pub ns: Option<i32>,
    pub nslist: Option<String>,
    pub signal: Option<String>,
    pub help: bool,
    pub pattern: Option<String>,
}

impl Cli {
    pub fn try_parse() -> Result<Self, String> {
        Self::try_parse_from(std::env::args_os())
    }

    pub fn try_parse_from<I, T>(iter: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        let mut iter = iter.into_iter();
        let _program_name = iter.next();

        let mut raw_args: Vec<std::ffi::OsString> = iter.map(Into::into).collect();
        let mut cli = Cli::default();

        let pos_args = if let Some(idx) = raw_args.iter().position(|a| a == "--") {
            let pos = raw_args.split_off(idx);
            pos.into_iter().skip(1).collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        let mut pico = pico_args::Arguments::from_vec(raw_args);

        if pico.contains(["-V", "--version"]) {
            return Err("DisplayVersion".to_string());
        }

        cli.list_name = pico.contains(["-l", "--list-name"]);
        cli.list_full = pico.contains(["-a", "--list-full"]);
        cli.full = pico.contains(["-f", "--full"]);
        cli.exact = pico.contains(["-x", "--exact"]);
        cli.ignore_case = pico.contains(["-i", "--ignore-case"]);
        cli.newest = pico.contains(["-n", "--newest"]);
        cli.oldest = pico.contains(["-o", "--oldest"]);
        cli.count = pico.contains(["-c", "--count"]);
        cli.inverse = pico.contains(["-v", "--inverse"]);
        cli.lightweight = pico.contains(["-w", "--lightweight"]);
        cli.ignore_ancestors = pico.contains(["-A", "--ignore-ancestors"]);
        cli.logpidfile = pico.contains(["-L", "--logpidfile"]);
        cli.help = pico.contains(["-h", "--help"]);

        macro_rules! extract_opt {
            ($pico:ident, $keys:expr) => {
                match $pico.opt_value_from_str($keys) {
                    Ok(val) => val,
                    Err(pico_args::Error::OptionWithoutAValue(opt)) => return Err(format!("option requires an argument -- '{}'", opt.trim_start_matches('-'))),
                    Err(e) => return Err(e.to_string()),
                }
            }
        }

        cli.delimiter = extract_opt!(pico, ["-d", "--delimiter"]);
        cli.euid = extract_opt!(pico, ["-u", "--euid"]);
        cli.uid = extract_opt!(pico, ["-U", "--uid"]);
        cli.pgroup = extract_opt!(pico, ["-g", "--pgroup"]);
        cli.group = extract_opt!(pico, ["-G", "--group"]);
        cli.terminal = extract_opt!(pico, ["-t", "--terminal"]);
        cli.parent = extract_opt!(pico, ["-P", "--parent"]);
        cli.session = extract_opt!(pico, ["-s", "--session"]);
        cli.runstates = extract_opt!(pico, ["-r", "--runstates"]);
        cli.pidfile = extract_opt!(pico, ["-F", "--pidfile"]);
        cli.cgroup = extract_opt!(pico, "--cgroup");
        cli.nslist = extract_opt!(pico, "--nslist");
        cli.signal = extract_opt!(pico, "--signal");
        
        let older_str: Option<String> = extract_opt!(pico, ["-O", "--older"]);
        if let Some(s) = older_str {
            cli.older = Some(s.parse::<u64>().map_err(|_| format!("invalid argument: '{}'", s))?);
        }
        
        let ns_str: Option<String> = extract_opt!(pico, "--ns");
        if let Some(s) = ns_str {
            cli.ns = Some(s.parse::<i32>().map_err(|_| format!("invalid argument: '{}'", s))?);
        }

        let mut remaining = pico.finish();
        remaining.extend(pos_args);

        let mut args = Vec::new();
        for arg in remaining {
            let arg_str = arg.into_string().map_err(|_| "invalid argument".to_string())?;
            if arg_str.starts_with("--") && arg_str.len() > 2 {
                return Err(format!("unrecognized option '{}'", arg_str));
            } else if arg_str.starts_with("-") && arg_str.len() == 2 {
                return Err(format!("invalid option -- '{}'", arg_str.chars().nth(1).unwrap()));
            }
            args.push(arg_str);
        }

        if args.len() > 1 {
            return Err(format!("invalid option -- '{}'", args[1]));
        }

        if !args.is_empty() {
            cli.pattern = Some(args[0].clone());
        }

        Ok(cli)
    }
}




/// 解析结果
#[derive(Debug)]
pub enum ParseResult {
    /// 正常配置
    Config(Box<Config>),
    /// 显示帮助信息
    Help,
}

/// 解析命令行参数
pub fn parse() -> Result<ParseResult, PgrepError> {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            if e == "DisplayVersion" {
                print_version();
                std::process::exit(0);
            }
            
            let err = if e.starts_with("unrecognized option") {
                PgrepError::UnrecognizedOption(e.replace("unrecognized option ", "").replace("'", ""))
            } else if e.starts_with("invalid option --") {
                PgrepError::InvalidOption(e.replace("invalid option -- ", "").replace("'", ""))
            } else if e.starts_with("option requires an argument") {
                PgrepError::OptionRequiresArgument(e.replace("option requires an argument -- ", "").replace("'", ""))
            } else {
                PgrepError::InvalidArgument(e)
            };

            let msg = err.to_string();
            if !msg.is_empty() {
                eprintln!("{}", msg);
            }
            eprintln!();
            print_help_to_stderr();
            return Err(err);
        }
    };

    if cli.help {
        return Ok(ParseResult::Help);
    }

    validate_pattern_required(&cli)?;

    Config::from_cli(&cli).map(|c| ParseResult::Config(Box::new(c)))
}

/// 验证必须有模式参数
fn validate_pattern_required(cli: &Cli) -> Result<(), PgrepError> {
    if cli.pattern.is_none() {
        let has_filter = cli.euid.is_some()
            || cli.uid.is_some()
            || cli.pgroup.is_some()
            || cli.group.is_some()
            || cli.terminal.is_some()
            || cli.parent.is_some()
            || cli.session.is_some()
            || cli.runstates.is_some()
            || cli.pidfile.is_some()
            || cli.ns.is_some()
            || cli.cgroup.is_some();

        if !has_filter {
            return Err(PgrepError::NoMatchingCriteria);
        }
    }
    Ok(())
}

/// 从参数迭代器解析命令行参数（用于测试）
pub fn parse_from<I, T>(args: I) -> Result<ParseResult, PgrepError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let cli = Cli::try_parse_from(args).map_err(|e| PgrepError::InvalidArgument(e.to_string()))?;
    if cli.help {
        return Ok(ParseResult::Help);
    }
    Config::from_cli(&cli).map(|c| ParseResult::Config(Box::new(c)))
}


pub fn print_help() {
    print!(
        "
Usage:
 pgrep [options] <pattern>

Options:
 -d, --delimiter <string>  specify output delimiter
 -l, --list-name           list PID and process name
 -a, --list-full           list PID and full command line
 -v, --inverse             negates the matching
 -w, --lightweight         list all TID
 -c, --count               count of matching processes
 -f, --full                use full process name to match
 -g, --pgroup <PGID,...>   match listed process group IDs
 -G, --group <GID,...>     match real group IDs
 -i, --ignore-case         match case insensitively
 -n, --newest              select most recently started
 -o, --oldest              select least recently started
 -O, --older <seconds>     select where older than seconds
 -P, --parent <PPID,...>   match only child processes of the given parent
 -s, --session <SID,...>   match session IDs
     --signal <sig>        signal to send (either number or name)
 -t, --terminal <tty,...>  match by controlling terminal
 -u, --euid <ID,...>       match by effective IDs
 -U, --uid <ID,...>        match by real IDs
 -x, --exact               match exactly with the command name
 -F, --pidfile <file>      read PIDs from file
 -L, --logpidfile          fail if PID file is not locked
 -r, --runstates <state>   match runstates [D,S,Z,...]
 -A, --ignore-ancestors    exclude our ancestors from results
 --cgroup <grp,...>        match by cgroup v2 names
 --ns <PID>                match the processes that belong to the same
                           namespace as <pid>
 --nslist <ns,...>         list which namespaces will be considered for
                           the --ns option.
                           Available namespaces: ipc, mnt, net, pid, user, uts

 -h, --help     display this help and exit
 -V, --version  output version information and exit

For more details see pgrep(1).
"
    );
}

/// 打印帮助信息到标准错误（用于错误处理时输出帮助）
pub fn print_help_to_stderr() {
    eprint!(
        "Usage:
 pgrep [options] <pattern>

Options:
 -d, --delimiter <string>  specify output delimiter
 -l, --list-name           list PID and process name
 -a, --list-full           list PID and full command line
 -v, --inverse             negates the matching
 -w, --lightweight         list all TID
 -c, --count               count of matching processes
 -f, --full                use full process name to match
 -g, --pgroup <PGID,...>   match listed process group IDs
 -G, --group <GID,...>     match real group IDs
 -i, --ignore-case         match case insensitively
 -n, --newest              select most recently started
 -o, --oldest              select least recently started
 -O, --older <seconds>     select where older than seconds
 -P, --parent <PPID,...>   match only child processes of the given parent
 -s, --session <SID,...>   match session IDs
     --signal <sig>        signal to send (either number or name)
 -t, --terminal <tty,...>  match by controlling terminal
 -u, --euid <ID,...>       match by effective IDs
 -U, --uid <ID,...>        match by real IDs
 -x, --exact               match exactly with the command name
 -F, --pidfile <file>      read PIDs from file
 -L, --logpidfile          fail if PID file is not locked
 -r, --runstates <state>   match runstates [D,S,Z,...]
 -A, --ignore-ancestors    exclude our ancestors from results
 --cgroup <grp,...>        match by cgroup v2 names
 --ns <PID>                match the processes that belong to the same
                           namespace as <pid>
 --nslist <ns,...>         list which namespaces will be considered for
                           the --ns option.
                           Available namespaces: ipc, mnt, net, pid, user, uts

 -h, --help     display this help and exit
 -V, --version  output version information and exit

For more details see pgrep(1).
"
    );
}

/// 打印版本信息
pub fn print_version() {
    println!("pgrep from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{MatchMode, OutputFormat, SelectMode};

    /// 辅助函数：从 ParseResult 中提取 Config
    fn unwrap_config(result: Result<ParseResult, PgrepError>) -> Config {
        match result {
            Ok(ParseResult::Config(config)) => *config,
            Ok(ParseResult::Help) => panic!("Expected Config, got Help"),
            Err(e) => panic!("Expected Config, got error: {}", e),
        }
    }

    // ==================== Cli 结构解析测试 ====================

    #[test]
    fn test_cli_default() {
        let cli = Cli::default();
        assert!(!cli.list_name);
        assert!(!cli.list_full);
        assert!(cli.delimiter.is_none());
        assert!(!cli.full);
        assert!(!cli.exact);
        assert!(!cli.ignore_case);
        assert!(!cli.newest);
        assert!(!cli.oldest);
        assert!(cli.older.is_none());
        assert!(!cli.count);
        assert!(!cli.inverse);
        assert!(!cli.lightweight);
        assert!(cli.euid.is_none());
        assert!(cli.uid.is_none());
        assert!(cli.pgroup.is_none());
        assert!(cli.group.is_none());
        assert!(cli.terminal.is_none());
        assert!(cli.parent.is_none());
        assert!(cli.session.is_none());
        assert!(cli.runstates.is_none());
        assert!(!cli.ignore_ancestors);
        assert!(cli.pidfile.is_none());
        assert!(!cli.logpidfile);
        assert!(cli.signal.is_none());
        assert!(cli.pattern.is_none());
        assert!(!cli.help);
    }

    #[test]
    fn test_parse_pattern_only() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert_eq!(config.pattern, "bash");
    }

    #[test]
    fn test_parse_list_name_short() {
        let config = unwrap_config(parse_from(["pgrep", "-l", "bash"]));
        assert_eq!(config.output_format, OutputFormat::PidAndName);
    }

    #[test]
    fn test_parse_list_name_long() {
        let config = unwrap_config(parse_from(["pgrep", "--list-name", "bash"]));
        assert_eq!(config.output_format, OutputFormat::PidAndName);
    }

    #[test]
    fn test_parse_list_full_short() {
        let config = unwrap_config(parse_from(["pgrep", "-a", "bash"]));
        assert_eq!(config.output_format, OutputFormat::PidAndCommand);
    }

    #[test]
    fn test_parse_list_full_long() {
        let config = unwrap_config(parse_from(["pgrep", "--list-full", "bash"]));
        assert_eq!(config.output_format, OutputFormat::PidAndCommand);
    }

    #[test]
    fn test_parse_delimiter_short() {
        let config = unwrap_config(parse_from(["pgrep", "-d", ",", "bash"]));
        assert_eq!(config.delimiter, ",");
    }

    #[test]
    fn test_parse_delimiter_long() {
        let config = unwrap_config(parse_from(["pgrep", "--delimiter", "|", "bash"]));
        assert_eq!(config.delimiter, "|");
    }

    #[test]
    fn test_parse_full_short() {
        let config = unwrap_config(parse_from(["pgrep", "-f", "bash"]));
        assert_eq!(config.match_mode, MatchMode::FullCommand);
    }

    #[test]
    fn test_parse_full_long() {
        let config = unwrap_config(parse_from(["pgrep", "--full", "bash"]));
        assert_eq!(config.match_mode, MatchMode::FullCommand);
    }

    #[test]
    fn test_parse_exact_short() {
        let config = unwrap_config(parse_from(["pgrep", "-x", "bash"]));
        assert!(config.exact);
    }

    #[test]
    fn test_parse_exact_long() {
        let config = unwrap_config(parse_from(["pgrep", "--exact", "bash"]));
        assert!(config.exact);
    }

    #[test]
    fn test_parse_newest_short() {
        let config = unwrap_config(parse_from(["pgrep", "-n", "bash"]));
        assert_eq!(config.select_mode, SelectMode::Newest);
    }

    #[test]
    fn test_parse_newest_long() {
        let config = unwrap_config(parse_from(["pgrep", "--newest", "bash"]));
        assert_eq!(config.select_mode, SelectMode::Newest);
    }

    #[test]
    fn test_parse_oldest_short() {
        let config = unwrap_config(parse_from(["pgrep", "-o", "bash"]));
        assert_eq!(config.select_mode, SelectMode::Oldest);
    }

    #[test]
    fn test_parse_oldest_long() {
        let config = unwrap_config(parse_from(["pgrep", "--oldest", "bash"]));
        assert_eq!(config.select_mode, SelectMode::Oldest);
    }

    #[test]
    fn test_parse_count_short() {
        let config = unwrap_config(parse_from(["pgrep", "-c", "bash"]));
        assert_eq!(config.output_format, OutputFormat::Count);
    }

    #[test]
    fn test_parse_count_long() {
        let config = unwrap_config(parse_from(["pgrep", "--count", "bash"]));
        assert_eq!(config.output_format, OutputFormat::Count);
    }

    #[test]
    fn test_parse_inverse_short() {
        let config = unwrap_config(parse_from(["pgrep", "-v", "bash"]));
        assert!(config.invert);
    }

    #[test]
    fn test_parse_inverse_long() {
        let config = unwrap_config(parse_from(["pgrep", "--inverse", "bash"]));
        assert!(config.invert);
    }

    // ==================== 过滤选项测试 ====================

    #[test]
    fn test_parse_euid_short() {
        let config = unwrap_config(parse_from(["pgrep", "-u", "1000", "bash"]));
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_euid_long() {
        let config = unwrap_config(parse_from(["pgrep", "--euid", "1000", "bash"]));
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_uid_short() {
        let config = unwrap_config(parse_from(["pgrep", "-U", "0", "bash"]));
        assert_eq!(config.filter.uids, vec![0]);
    }

    #[test]
    fn test_parse_uid_long() {
        let config = unwrap_config(parse_from(["pgrep", "--uid", "0", "bash"]));
        assert_eq!(config.filter.uids, vec![0]);
    }

    #[test]
    fn test_parse_pgroup_short() {
        let config = unwrap_config(parse_from(["pgrep", "-g", "100", "bash"]));
        assert_eq!(config.filter.pgroups, vec![100]);
    }

    #[test]
    fn test_parse_pgroup_long() {
        let config = unwrap_config(parse_from(["pgrep", "--pgroup", "100", "bash"]));
        assert_eq!(config.filter.pgroups, vec![100]);
    }

    #[test]
    fn test_parse_group_short() {
        let config = unwrap_config(parse_from(["pgrep", "-G", "100", "bash"]));
        assert_eq!(config.filter.gids, vec![100]);
    }

    #[test]
    fn test_parse_group_long() {
        let config = unwrap_config(parse_from(["pgrep", "--group", "100", "bash"]));
        assert_eq!(config.filter.gids, vec![100]);
    }

    #[test]
    fn test_parse_group_multiple() {
        let config = unwrap_config(parse_from(["pgrep", "-G", "100,200,300", "bash"]));
        assert_eq!(config.filter.gids, vec![100, 200, 300]);
    }

    #[test]
    fn test_parse_group_by_name() {
        // 测试使用组名 "root"（GID 0）
        let config = unwrap_config(parse_from(["pgrep", "-G", "root", "bash"]));
        assert_eq!(config.filter.gids, vec![0]);
    }

    #[test]
    fn test_parse_group_invalid() {
        let result = parse_from(["pgrep", "-G", "nonexistent_group_xyz", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_terminal_short() {
        let config = unwrap_config(parse_from(["pgrep", "-t", "pts/0", "bash"]));
        assert_eq!(config.filter.ttys, vec!["pts/0".to_string()]);
    }

    #[test]
    fn test_parse_terminal_long() {
        let config = unwrap_config(parse_from(["pgrep", "--terminal", "tty1", "bash"]));
        assert_eq!(config.filter.ttys, vec!["tty1".to_string()]);
    }

    #[test]
    fn test_parse_parent_short() {
        let config = unwrap_config(parse_from(["pgrep", "-P", "1", "bash"]));
        assert_eq!(config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_parse_parent_long() {
        let config = unwrap_config(parse_from(["pgrep", "--parent", "1", "bash"]));
        assert_eq!(config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_parse_session_short() {
        let config = unwrap_config(parse_from(["pgrep", "-s", "1000", "bash"]));
        assert_eq!(config.filter.sids, vec![1000]);
    }

    #[test]
    fn test_parse_session_long() {
        let config = unwrap_config(parse_from(["pgrep", "--session", "1000", "bash"]));
        assert_eq!(config.filter.sids, vec![1000]);
    }

    // ==================== 组合选项测试 ====================

    #[test]
    fn test_parse_multiple_options() {
        let config = unwrap_config(parse_from(["pgrep", "-l", "-f", "-x", "bash"]));
        assert_eq!(config.output_format, OutputFormat::PidAndName);
        assert_eq!(config.match_mode, MatchMode::FullCommand);
        assert!(config.exact);
    }

    #[test]
    fn test_parse_multiple_filters() {
        let config = unwrap_config(parse_from(["pgrep", "-u", "1000", "-P", "1", "bash"]));
        assert_eq!(config.filter.euids, vec![1000]);
        assert_eq!(config.filter.ppids, vec![1]);
    }

    #[test]
    fn test_parse_comma_separated_uids() {
        let config = unwrap_config(parse_from(["pgrep", "-u", "1000,1001", "bash"]));
        assert_eq!(config.filter.euids, vec![1000, 1001]);
    }

    #[test]
    fn test_parse_comma_separated_ppids() {
        let config = unwrap_config(parse_from(["pgrep", "-P", "1,2,3", "bash"]));
        assert_eq!(config.filter.ppids, vec![1, 2, 3]);
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_parse_invalid_uid() {
        let result = parse_from(["pgrep", "-u", "nonexistent_user_xyz", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_pgroup() {
        let result = parse_from(["pgrep", "-g", "abc", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_ppid() {
        let result = parse_from(["pgrep", "-P", "not_a_number", "bash"]);
        assert!(result.is_err());
    }

    // ==================== 默认值测试 ====================

    #[test]
    fn test_parse_default_delimiter() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert_eq!(config.delimiter, "\n");
    }

    #[test]
    fn test_parse_default_match_mode() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert_eq!(config.match_mode, MatchMode::ProcessName);
    }

    #[test]
    fn test_parse_default_select_mode() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert_eq!(config.select_mode, SelectMode::All);
    }

    #[test]
    fn test_parse_default_output_format() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert_eq!(config.output_format, OutputFormat::PidOnly);
    }

    // ==================== 帮助和版本选项测试 ====================

    #[test]
    fn test_parse_help_short() {
        let result = parse_from(["pgrep", "-h"]);
        assert!(matches!(result, Ok(ParseResult::Help)));
    }

    #[test]
    fn test_parse_help_long() {
        let result = parse_from(["pgrep", "--help"]);
        assert!(matches!(result, Ok(ParseResult::Help)));
    }

    // ==================== 忽略大小写选项测试 ====================

    #[test]
    fn test_parse_ignore_case_short() {
        let config = unwrap_config(parse_from(["pgrep", "-i", "bash"]));
        assert!(config.ignore_case);
    }

    #[test]
    fn test_parse_ignore_case_long() {
        let config = unwrap_config(parse_from(["pgrep", "--ignore-case", "bash"]));
        assert!(config.ignore_case);
    }

    #[test]
    fn test_parse_ignore_case_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert!(!config.ignore_case);
    }

    #[test]
    fn test_parse_ignore_case_with_exact() {
        let config = unwrap_config(parse_from(["pgrep", "-i", "-x", "BASH"]));
        assert!(config.ignore_case);
        assert!(config.exact);
    }

    #[test]
    fn test_parse_ignore_case_with_full() {
        let config = unwrap_config(parse_from(["pgrep", "-i", "-f", "BASH"]));
        assert!(config.ignore_case);
        assert_eq!(config.match_mode, MatchMode::FullCommand);
    }

    // ==================== lightweight 选项测试 ====================

    #[test]
    fn test_parse_lightweight_short() {
        let config = unwrap_config(parse_from(["pgrep", "-w", "bash"]));
        assert!(config.lightweight);
    }

    #[test]
    fn test_parse_lightweight_long() {
        let config = unwrap_config(parse_from(["pgrep", "--lightweight", "bash"]));
        assert!(config.lightweight);
    }

    #[test]
    fn test_parse_lightweight_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert!(!config.lightweight);
    }

    #[test]
    fn test_parse_lightweight_with_list_name() {
        let config = unwrap_config(parse_from(["pgrep", "-w", "-l", "bash"]));
        assert!(config.lightweight);
        assert_eq!(config.output_format, OutputFormat::PidAndName);
    }

    // ==================== older 选项测试 ====================

    #[test]
    fn test_parse_older_short() {
        let config = unwrap_config(parse_from(["pgrep", "-O", "60", "bash"]));
        assert_eq!(config.filter.older_than, Some(60));
    }

    #[test]
    fn test_parse_older_long() {
        let config = unwrap_config(parse_from(["pgrep", "--older", "120", "bash"]));
        assert_eq!(config.filter.older_than, Some(120));
    }

    #[test]
    fn test_parse_older_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert_eq!(config.filter.older_than, None);
    }

    #[test]
    fn test_parse_older_with_other_filters() {
        let config = unwrap_config(parse_from(["pgrep", "-O", "30", "-u", "1000", "bash"]));
        assert_eq!(config.filter.older_than, Some(30));
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_older_zero() {
        let config = unwrap_config(parse_from(["pgrep", "-O", "0", "bash"]));
        assert_eq!(config.filter.older_than, Some(0));
    }

    // ==================== runstates 选项测试 ====================

    #[test]
    fn test_parse_runstates_short() {
        let config = unwrap_config(parse_from(["pgrep", "-r", "R", "bash"]));
        assert_eq!(config.filter.runstates, vec!['R']);
    }

    #[test]
    fn test_parse_runstates_long() {
        let config = unwrap_config(parse_from(["pgrep", "--runstates", "S", "bash"]));
        assert_eq!(config.filter.runstates, vec!['S']);
    }

    #[test]
    fn test_parse_runstates_multiple() {
        let config = unwrap_config(parse_from(["pgrep", "-r", "RS", "bash"]));
        assert_eq!(config.filter.runstates, vec!['R', 'S']);
    }

    #[test]
    fn test_parse_runstates_with_comma() {
        let config = unwrap_config(parse_from(["pgrep", "-r", "R,S,D", "bash"]));
        assert_eq!(config.filter.runstates, vec!['R', 'S', 'D']);
    }

    #[test]
    fn test_parse_runstates_all_valid() {
        let config = unwrap_config(parse_from(["pgrep", "-r", "DIRSTtWXZ", "bash"]));
        assert_eq!(
            config.filter.runstates,
            vec!['D', 'I', 'R', 'S', 'T', 't', 'W', 'X', 'Z']
        );
    }

    #[test]
    fn test_parse_runstates_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert!(config.filter.runstates.is_empty());
    }

    #[test]
    fn test_parse_runstates_invalid() {
        let result = parse_from(["pgrep", "-r", "Q", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_runstates_with_other_filters() {
        let config = unwrap_config(parse_from(["pgrep", "-r", "RS", "-u", "1000", "bash"]));
        assert_eq!(config.filter.runstates, vec!['R', 'S']);
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_runstates_duplicate() {
        // 重复的状态应该只保留一个
        let config = unwrap_config(parse_from(["pgrep", "-r", "RRR", "bash"]));
        assert_eq!(config.filter.runstates, vec!['R']);
    }

    // ==================== ignore-ancestors 选项测试 ====================

    #[test]
    fn test_parse_ignore_ancestors_short() {
        let config = unwrap_config(parse_from(["pgrep", "-A", "bash"]));
        assert!(config.filter.ignore_ancestors);
    }

    #[test]
    fn test_parse_ignore_ancestors_long() {
        let config = unwrap_config(parse_from(["pgrep", "--ignore-ancestors", "bash"]));
        assert!(config.filter.ignore_ancestors);
    }

    #[test]
    fn test_parse_ignore_ancestors_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert!(!config.filter.ignore_ancestors);
    }

    #[test]
    fn test_parse_ignore_ancestors_with_other_filters() {
        let config = unwrap_config(parse_from(["pgrep", "-A", "-u", "1000", "bash"]));
        assert!(config.filter.ignore_ancestors);
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_ignore_ancestors_with_runstates() {
        let config = unwrap_config(parse_from(["pgrep", "-A", "-r", "RS", "bash"]));
        assert!(config.filter.ignore_ancestors);
        assert_eq!(config.filter.runstates, vec!['R', 'S']);
    }

    // ==================== PID 文件选项测试 ====================

    #[test]
    fn test_parse_pidfile_short() {
        let config = unwrap_config(parse_from(["pgrep", "-F", "/var/run/test.pid", "bash"]));
        assert_eq!(
            config.pidfile_options.pidfile,
            Some("/var/run/test.pid".to_string())
        );
        assert!(!config.pidfile_options.check_lock);
    }

    #[test]
    fn test_parse_pidfile_long() {
        let config = unwrap_config(parse_from([
            "pgrep",
            "--pidfile",
            "/var/run/daemon.pid",
            "bash",
        ]));
        assert_eq!(
            config.pidfile_options.pidfile,
            Some("/var/run/daemon.pid".to_string())
        );
    }

    #[test]
    fn test_parse_logpidfile_short() {
        let config = unwrap_config(parse_from([
            "pgrep",
            "-F",
            "/var/run/test.pid",
            "-L",
            "bash",
        ]));
        assert_eq!(
            config.pidfile_options.pidfile,
            Some("/var/run/test.pid".to_string())
        );
        assert!(config.pidfile_options.check_lock);
    }

    #[test]
    fn test_parse_logpidfile_long() {
        let config = unwrap_config(parse_from([
            "pgrep",
            "--pidfile",
            "/var/run/test.pid",
            "--logpidfile",
            "bash",
        ]));
        assert!(config.pidfile_options.check_lock);
    }

    #[test]
    fn test_parse_pidfile_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert!(config.pidfile_options.pidfile.is_none());
        assert!(!config.pidfile_options.check_lock);
    }

    #[test]
    fn test_parse_pidfile_with_other_options() {
        let config = unwrap_config(parse_from([
            "pgrep",
            "-F",
            "/var/run/test.pid",
            "-l",
            "-u",
            "1000",
            "bash",
        ]));
        assert_eq!(
            config.pidfile_options.pidfile,
            Some("/var/run/test.pid".to_string())
        );
        assert_eq!(config.output_format, OutputFormat::PidAndName);
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_logpidfile_without_pidfile() {
        // -L 选项没有 -F 时应该返回错误，与 procps-ng 保持一致
        let result = parse_from(["pgrep", "-L", "bash"]);
        assert!(result.is_err());
    }

    // ==================== 命名空间选项测试 ====================

    #[test]
    fn test_parse_ns() {
        let config = unwrap_config(parse_from(["pgrep", "--ns", "1", "bash"]));
        assert_eq!(config.ns_filter.ns_pid, Some(1));
        // 默认使用所有命名空间类型
        assert_eq!(config.ns_filter.ns_list.len(), 6);
    }

    #[test]
    fn test_parse_ns_with_nslist() {
        let config = unwrap_config(parse_from([
            "pgrep", "--ns", "1", "--nslist", "net,pid", "bash",
        ]));
        assert_eq!(config.ns_filter.ns_pid, Some(1));
        assert_eq!(config.ns_filter.ns_list, vec!["net", "pid"]);
    }

    #[test]
    fn test_parse_nslist_all_valid() {
        let config = unwrap_config(parse_from([
            "pgrep",
            "--ns",
            "1",
            "--nslist",
            "ipc,mnt,net,pid,user,uts",
            "bash",
        ]));
        assert_eq!(
            config.ns_filter.ns_list,
            vec!["ipc", "mnt", "net", "pid", "user", "uts"]
        );
    }

    #[test]
    fn test_parse_nslist_invalid() {
        let result = parse_from(["pgrep", "--ns", "1", "--nslist", "invalid", "bash"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_nslist_without_ns() {
        // --nslist 可以单独使用，但没有 --ns 时不会有效果
        let config = unwrap_config(parse_from(["pgrep", "--nslist", "net,pid", "bash"]));
        assert!(config.ns_filter.ns_pid.is_none());
        assert_eq!(config.ns_filter.ns_list, vec!["net", "pid"]);
    }

    #[test]
    fn test_parse_ns_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert!(config.ns_filter.ns_pid.is_none());
        assert!(config.ns_filter.ns_list.is_empty());
    }

    #[test]
    fn test_parse_cgroup() {
        let config = unwrap_config(parse_from(["pgrep", "--cgroup", "/user.slice", "bash"]));
        assert_eq!(config.ns_filter.cgroups, vec!["/user.slice"]);
    }

    #[test]
    fn test_parse_cgroup_multiple() {
        let config = unwrap_config(parse_from([
            "pgrep",
            "--cgroup",
            "/user.slice,/system.slice",
            "bash",
        ]));
        assert_eq!(
            config.ns_filter.cgroups,
            vec!["/user.slice", "/system.slice"]
        );
    }

    #[test]
    fn test_parse_cgroup_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert!(config.ns_filter.cgroups.is_empty());
    }

    #[test]
    fn test_parse_ns_with_cgroup() {
        let config = unwrap_config(parse_from([
            "pgrep",
            "--ns",
            "1",
            "--cgroup",
            "/user.slice",
            "bash",
        ]));
        assert_eq!(config.ns_filter.ns_pid, Some(1));
        assert_eq!(config.ns_filter.cgroups, vec!["/user.slice"]);
    }

    #[test]
    fn test_parse_ns_with_other_filters() {
        let config = unwrap_config(parse_from(["pgrep", "--ns", "1", "-u", "1000", "bash"]));
        assert_eq!(config.ns_filter.ns_pid, Some(1));
        assert_eq!(config.filter.euids, vec![1000]);
    }

    // ==================== signal 选项测试 ====================

    #[test]
    fn test_parse_signal_by_name() {
        let config = unwrap_config(parse_from(["pgrep", "--signal", "TERM", "bash"]));
        assert_eq!(config.signal, Some("TERM".to_string()));
    }

    #[test]
    fn test_parse_signal_by_number() {
        let config = unwrap_config(parse_from(["pgrep", "--signal", "15", "bash"]));
        assert_eq!(config.signal, Some("15".to_string()));
    }

    #[test]
    fn test_parse_signal_default() {
        let config = unwrap_config(parse_from(["pgrep", "bash"]));
        assert!(config.signal.is_none());
    }

    #[test]
    fn test_parse_signal_with_other_options() {
        let config = unwrap_config(parse_from([
            "pgrep", "--signal", "HUP", "-u", "1000", "bash",
        ]));
        assert_eq!(config.signal, Some("HUP".to_string()));
        assert_eq!(config.filter.euids, vec![1000]);
    }

    #[test]
    fn test_parse_signal_kill() {
        let config = unwrap_config(parse_from(["pgrep", "--signal", "KILL", "bash"]));
        assert_eq!(config.signal, Some("KILL".to_string()));
    }

    #[test]
    fn test_parse_signal_with_sig_prefix() {
        let config = unwrap_config(parse_from(["pgrep", "--signal", "SIGTERM", "bash"]));
        assert_eq!(config.signal, Some("SIGTERM".to_string()));
    }
}
