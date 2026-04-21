//! 命令行参数解析模块
//!
//! 本模块负责解析 top 命令的所有命令行参数，完全对齐 procps-ng 的行为。

use pico_args::Arguments;
use std::ffi::OsString;

/// display Linux processes
#[derive(Debug, Clone, Default)]
pub struct Cli {
    /// 批处理模式
    pub batch: bool,

    /// 切换命令行显示
    pub cmdline_toggle: bool,

    /// 刷新间隔（秒）
    pub delay: Option<f64>,

    /// 摘要区内存单位 (k,m,g,t,p,e)
    pub scale_summary_mem: Option<char>,

    /// 任务区内存单位 (k,m,g,t,p)
    pub scale_task_mem: Option<char>,

    /// 显示线程
    pub threads: bool,

    /// 切换空闲进程显示
    pub idle_toggle: bool,

    /// 迭代次数
    pub iterations: Option<u64>,

    /// 列出所有字段名
    pub list_fields: bool,

    /// 指定排序字段
    pub sort_field: Option<String>,

    /// 监控指定 PID（逗号分隔）
    pub pid: Option<String>,

    /// 切换累计时间模式
    pub accum_time_toggle: bool,

    /// 安全模式
    pub secure_mode: bool,

    /// 按任意 UID 过滤用户
    pub filter_any_user: Option<String>,

    /// 按有效 UID 过滤用户
    pub filter_euser: Option<String>,

    /// 输出宽度
    pub width: Option<u16>,

    /// 切换单/多 CPU 显示
    pub single_cpu_toggle: bool,

    /// 按内存排序
    pub sort_by_mem: bool,

    /// 显示帮助信息
    pub help: bool,

    // ==================== AI-Ready结构化输出选项 ====================
    /// 输出JSON格式 (--json)
    pub json: bool,

    /// 输出YAML格式 (--yaml)
    pub yaml: bool,

    /// 美化JSON输出 (--pretty, 仅与--json一起使用)
    pub pretty: bool,

    /// 显示Schema版本和定义 (--schema-version)
    pub schema_version: bool,

    // ==================== 容器感知选项 ====================
    /// 显示容器 ID 列 (--show-container-id)
    pub show_container_id: bool,

    /// 显示 Pod 名称列 (--show-pod-name)
    pub show_pod_name: bool,

    /// 显示 Namespace 列 (--show-namespace)
    pub show_namespace: bool,

    /// 显式禁用容器感知功能 (--no-container)
    pub no_container: bool,
}

impl Cli {
    /// 从参数列表解析 Cli
    pub fn try_parse_from<I, T>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let mut args_vec: Vec<OsString> = args.into_iter().map(|a| a.into()).collect();
        // pico-args 不会自动跳过第一个参数（程序名），所以我们需要手动跳过它
        if !args_vec.is_empty() {
            args_vec.remove(0);
        }
        let mut args = Arguments::from_vec(args_vec);
        let mut cli = Cli::default();

        // 处理帮助和版本 (这些通常是最高优先级的)
        if args.contains(["-h", "--help"]) {
            cli.help = true;
            return Ok(cli);
        }

        if args.contains(["-V", "--version"]) {
            print_version();
            std::process::exit(0);
        }

        // 解析布尔标志
        cli.batch = args.contains(["-b", "--batch-mode"]);
        cli.cmdline_toggle = args.contains(["-c", "--cmdline-toggle"]);
        cli.threads = args.contains(["-H", "--threads-show"]);
        cli.idle_toggle = args.contains(["-i", "--idle-toggle"]);
        cli.list_fields = args.contains(["-O", "--list-fields"]);
        cli.accum_time_toggle = args.contains(["-S", "--accum-time-toggle"]);
        cli.secure_mode = args.contains(["-s", "--secure-mode"]);
        cli.single_cpu_toggle = args.contains(["-1", "--single-cpu-toggle"]);
        cli.sort_by_mem = args.contains(["-M", "--sort-by-mem"]);
        cli.json = args.contains("--json");
        cli.yaml = args.contains("--yaml");
        cli.pretty = args.contains("--pretty");
        cli.schema_version = args.contains("--schema-version");
        cli.show_container_id = args.contains("--show-container-id");
        cli.show_pod_name = args.contains("--show-pod-name");
        cli.show_namespace = args.contains("--show-namespace");
        cli.no_container = args.contains("--no-container");

        // 解析带值的选项
        cli.delay = parse_opt_value(&mut args, ["-d", "--delay"], "delay interval")?;
        cli.scale_summary_mem = parse_opt_value(&mut args, ["-E", "--scale-summary-mem"], "memory scaling arg")?;
        cli.scale_task_mem = parse_opt_value(&mut args, ["-e", "--scale-task-mem"], "memory scaling arg")?;
        cli.iterations = parse_opt_value(&mut args, ["-n", "--iterations"], "iterations argument")?;
        cli.sort_field = args.opt_value_from_str(["-o", "--sort-override"]).map_err(|_| "option requires an argument -- 'o'".to_string())?;
        cli.pid = args.opt_value_from_str(["-p", "--pid"]).map_err(|_| "option requires an argument -- 'p'".to_string())?;
        cli.filter_any_user = args.opt_value_from_str(["-U", "--filter-any-user"]).map_err(|_| "option requires an argument -- 'U'".to_string())?;
        cli.filter_euser = args.opt_value_from_str(["-u", "--filter-only-euser"]).map_err(|_| "option requires an argument -- 'u'".to_string())?;
        cli.width = parse_opt_value(&mut args, ["-w", "--width"], "width arg")?;

        // 检查冲突
        if cli.json && cli.yaml {
            return Err("top: --json and --yaml are mutually exclusive".to_string());
        }

        // 检查依赖
        if cli.pretty && !cli.json {
            return Err("top: --pretty requires --json".to_string());
        }

        // 检查未知选项
        let remaining = args.finish();
        if !remaining.is_empty() {
            let unknown = remaining[0].to_string_lossy();
            if unknown.starts_with("--") {
                return Err(format!("top: unrecognized option '{}'", unknown));
            } else {
                let short = unknown.trim_start_matches('-').chars().next().unwrap_or(' ');
                return Err(format!("top: invalid option -- '{}'", short));
            }
        }

        Ok(cli)
    }
}

/// 辅助函数：解析带值的选项并处理错误消息格式
fn parse_opt_value<T>(args: &mut Arguments, keys: [&'static str; 2], arg_name: &str) -> Result<Option<T>, String>
where
    T: std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    // 尝试先获取原始值以备解析失败时使用
    let mut args_clone = args.clone();
    let raw_val: Option<String> = args_clone.opt_value_from_str(keys).ok().flatten();

    match args.opt_value_from_str(keys) {
        Ok(val) => Ok(val),
        Err(pico_args::Error::OptionWithoutAValue(key)) => {
            let short = key.strip_prefix("-").unwrap_or(key).chars().next().unwrap_or(' ');
            Err(format!("option requires an argument -- '{}'", short))
        }
        Err(_) => {
            let val = raw_val.unwrap_or_else(|| "invalid".to_string());
            Err(format!("top: bad {} '{}'", arg_name, val))
        }
    }
}

/// 解析命令行参数
pub fn parse() -> Cli {
    let args: Vec<String> = std::env::args().collect();
    match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    }
}

/// 打印版本信息
pub fn print_version() {
    println!("top from Rprocps-ng {}", env!("CARGO_PKG_VERSION"));
}

/// 打印帮助信息到标准输出
///
/// 格式完全对齐 procps-ng top 的输出
pub fn print_help() {
    let lines = [
        "",
        "Usage:",
        " top [options]",
        "",
        "Options:",
        " -b, --batch-mode                run in non-interactive batch mode",
        " -c, --cmdline-toggle            reverse last remembered 'c' state",
        " -d, --delay =SECS [.TENTHS]     iterative delay as SECS [.TENTHS]",
        " -E, --scale-summary-mem =SCALE  set mem as: k,m,g,t,p,e for SCALE",
        " -e, --scale-task-mem =SCALE     set mem with: k,m,g,t,p for SCALE",
        " -H, --threads-show              show tasks plus all their threads",
        " -i, --idle-toggle               reverse last remembered 'i' state",
        " -n, --iterations =NUMBER        exit on maximum iterations NUMBER",
        " -O, --list-fields               output all field names, then exit",
        " -o, --sort-override =FIELD      force sorting on this named FIELD",
        " -p, --pid =PIDLIST              monitor only the tasks in PIDLIST",
        " -S, --accum-time-toggle         reverse last remembered 'S' state",
        " -s, --secure-mode               run with secure mode restrictions",
        " -U, --filter-any-user =USER     show only processes owned by USER",
        " -u, --filter-only-euser =USER   show only processes owned by USER",
        " -w, --width [=COLUMNS]          change print width [,use COLUMNS]",
        " -1, --single-cpu-toggle         reverse last remembered '1' state",
        " -M, --sort-by-mem               show tasks by memory usage",
        "",
        " -h, --help                      display this help text, then exit",
        " -V, --version                   output version information & exit",
        "",
        "AI-Ready structured output:",
        "     --json                      output in JSON format",
        "     --yaml                      output in YAML format",
        "     --pretty                    pretty-print JSON output (requires --json)",
        "     --schema-version            show schema definition, then exit",
        "",
        "Container awareness:",
        "     --show-container-id         display container ID column",
        "     --show-pod-name             display Pod name column",
        "     --show-namespace            display Namespace column",
        "     --no-container              disable container awareness (reduce overhead)",
        "",
        "Container awareness control:",
        "  The container awareness feature can be enabled via:",
        "    - Environment variable: RPROCPS_CONTAINER_AWARE=1",
        "    - Configuration file: container_aware = true",
        "  Use --no-container to explicitly disable container awareness.",
        "",
        "Note: Container metadata may require elevated privileges.",
        "      Run with sudo for complete information.",
        "",
        "For more details see top(1).",
    ];
    for line in lines {
        println!("{line}");
    }
}

/// 打印所有可用字段名
///
/// 格式完全对齐 procps-ng top -O 的输出
pub fn print_field_names() {
    // 与原生 top -O 输出一致的字段列表
    let fields = [
        "PID", "PPID", "UID", "USER", "RUID", "RUSER", "SUID", "SUSER", "GID", "GROUP", "PGRP",
        "TTY", "TPGID", "SID", "PR", "NI", "nTH", "P", "%CPU", "TIME", "TIME+", "%MEM", "VIRT",
        "SWAP", "RES", "CODE", "DATA", "SHR", "nMaj", "nMin", "nDRT", "S", "COMMAND", "WCHAN",
        "Flags", "CGROUPS", "SUPGIDS", "SUPGRPS", "TGID", "OOMa", "OOMs", "ENVIRON", "vMj", "vMn",
        "USED", "nsIPC", "nsMNT", "nsNET", "nsPID", "nsUSER", "nsUTS", "LXC", "RSan", "RSfd",
        "RSlk", "RSsh", "CGNAME", "NU", "LOGID", "EXE", "RSS", "PSS", "PSan", "PSfd", "PSsh",
        "USS", "ioR", "ioRop", "ioW", "ioWop", "AGID", "AGNI", "STARTED", "ELAPSED", "%CUU",
        "%CUC", "nsCGROUP", "nsTIME",
    ];
    for field in fields {
        println!("{field}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, String> {
        let mut full_args = vec!["top".to_string()];
        full_args.extend(args.iter().map(|s| s.to_string()));
        Cli::try_parse_from(full_args)
    }

    // ========== Cli 结构定义测试 ==========

    #[test]
    fn test_cli_default_values() {
        let cli = parse_args(&[]).unwrap();
        assert!(!cli.batch);
        assert!(!cli.cmdline_toggle);
        assert!(cli.delay.is_none());
        assert!(cli.scale_summary_mem.is_none());
        assert!(cli.scale_task_mem.is_none());
        assert!(!cli.threads);
        assert!(!cli.idle_toggle);
        assert!(cli.iterations.is_none());
        assert!(!cli.list_fields);
        assert!(cli.sort_field.is_none());
        assert!(cli.pid.is_none());
        assert!(!cli.accum_time_toggle);
        assert!(!cli.secure_mode);
        assert!(cli.filter_any_user.is_none());
        assert!(cli.filter_euser.is_none());
        assert!(cli.width.is_none());
        assert!(!cli.single_cpu_toggle);
        assert!(!cli.sort_by_mem);
        assert!(!cli.help);
    }

    // ========== 命令行选项测试 ==========

    #[test]
    fn test_batch_mode_short() {
        let cli = parse_args(&["-b"]).unwrap();
        assert!(cli.batch);
    }

    #[test]
    fn test_batch_mode_long() {
        let cli = parse_args(&["--batch-mode"]).unwrap();
        assert!(cli.batch);
    }

    #[test]
    fn test_cmdline_toggle_short() {
        let cli = parse_args(&["-c"]).unwrap();
        assert!(cli.cmdline_toggle);
    }

    #[test]
    fn test_cmdline_toggle_long() {
        let cli = parse_args(&["--cmdline-toggle"]).unwrap();
        assert!(cli.cmdline_toggle);
    }

    #[test]
    fn test_delay_short() {
        let cli = parse_args(&["-d", "1.5"]).unwrap();
        assert_eq!(cli.delay, Some(1.5));
    }

    #[test]
    fn test_delay_long() {
        let cli = parse_args(&["--delay", "2.0"]).unwrap();
        assert_eq!(cli.delay, Some(2.0));
    }

    #[test]
    fn test_delay_integer() {
        let cli = parse_args(&["-d", "5"]).unwrap();
        assert_eq!(cli.delay, Some(5.0));
    }

    #[test]
    fn test_scale_summary_mem_short() {
        let cli = parse_args(&["-E", "m"]).unwrap();
        assert_eq!(cli.scale_summary_mem, Some('m'));
    }

    #[test]
    fn test_scale_summary_mem_long() {
        let cli = parse_args(&["--scale-summary-mem", "g"]).unwrap();
        assert_eq!(cli.scale_summary_mem, Some('g'));
    }

    #[test]
    fn test_scale_task_mem_short() {
        let cli = parse_args(&["-e", "k"]).unwrap();
        assert_eq!(cli.scale_task_mem, Some('k'));
    }

    #[test]
    fn test_scale_task_mem_long() {
        let cli = parse_args(&["--scale-task-mem", "t"]).unwrap();
        assert_eq!(cli.scale_task_mem, Some('t'));
    }

    #[test]
    fn test_threads_show_short() {
        let cli = parse_args(&["-H"]).unwrap();
        assert!(cli.threads);
    }

    #[test]
    fn test_threads_show_long() {
        let cli = parse_args(&["--threads-show"]).unwrap();
        assert!(cli.threads);
    }

    #[test]
    fn test_idle_toggle_short() {
        let cli = parse_args(&["-i"]).unwrap();
        assert!(cli.idle_toggle);
    }

    #[test]
    fn test_idle_toggle_long() {
        let cli = parse_args(&["--idle-toggle"]).unwrap();
        assert!(cli.idle_toggle);
    }

    #[test]
    fn test_iterations_short() {
        let cli = parse_args(&["-n", "10"]).unwrap();
        assert_eq!(cli.iterations, Some(10));
    }

    #[test]
    fn test_iterations_long() {
        let cli = parse_args(&["--iterations", "5"]).unwrap();
        assert_eq!(cli.iterations, Some(5));
    }

    #[test]
    fn test_list_fields_short() {
        let cli = parse_args(&["-O"]).unwrap();
        assert!(cli.list_fields);
    }

    #[test]
    fn test_list_fields_long() {
        let cli = parse_args(&["--list-fields"]).unwrap();
        assert!(cli.list_fields);
    }

    #[test]
    fn test_sort_override_short() {
        let cli = parse_args(&["-o", "%CPU"]).unwrap();
        assert_eq!(cli.sort_field, Some("%CPU".to_string()));
    }

    #[test]
    fn test_sort_override_long() {
        let cli = parse_args(&["--sort-override", "%MEM"]).unwrap();
        assert_eq!(cli.sort_field, Some("%MEM".to_string()));
    }

    #[test]
    fn test_pid_short() {
        let cli = parse_args(&["-p", "1234"]).unwrap();
        assert_eq!(cli.pid, Some("1234".to_string()));
    }

    #[test]
    fn test_pid_long() {
        let cli = parse_args(&["--pid", "1,2,3"]).unwrap();
        assert_eq!(cli.pid, Some("1,2,3".to_string()));
    }

    #[test]
    fn test_accum_time_toggle_short() {
        let cli = parse_args(&["-S"]).unwrap();
        assert!(cli.accum_time_toggle);
    }

    #[test]
    fn test_accum_time_toggle_long() {
        let cli = parse_args(&["--accum-time-toggle"]).unwrap();
        assert!(cli.accum_time_toggle);
    }

    #[test]
    fn test_secure_mode_short() {
        let cli = parse_args(&["-s"]).unwrap();
        assert!(cli.secure_mode);
    }

    #[test]
    fn test_secure_mode_long() {
        let cli = parse_args(&["--secure-mode"]).unwrap();
        assert!(cli.secure_mode);
    }

    #[test]
    fn test_filter_any_user_short() {
        let cli = parse_args(&["-U", "root"]).unwrap();
        assert_eq!(cli.filter_any_user, Some("root".to_string()));
    }

    #[test]
    fn test_filter_any_user_long() {
        let cli = parse_args(&["--filter-any-user", "nobody"]).unwrap();
        assert_eq!(cli.filter_any_user, Some("nobody".to_string()));
    }

    #[test]
    fn test_filter_euser_short() {
        let cli = parse_args(&["-u", "root"]).unwrap();
        assert_eq!(cli.filter_euser, Some("root".to_string()));
    }

    #[test]
    fn test_filter_euser_long() {
        let cli = parse_args(&["--filter-only-euser", "www-data"]).unwrap();
        assert_eq!(cli.filter_euser, Some("www-data".to_string()));
    }

    #[test]
    fn test_width_short() {
        let cli = parse_args(&["-w", "120"]).unwrap();
        assert_eq!(cli.width, Some(120));
    }

    #[test]
    fn test_width_long() {
        let cli = parse_args(&["--width", "200"]).unwrap();
        assert_eq!(cli.width, Some(200));
    }

    #[test]
    fn test_single_cpu_toggle_short() {
        let cli = parse_args(&["-1"]).unwrap();
        assert!(cli.single_cpu_toggle);
    }

    #[test]
    fn test_single_cpu_toggle_long() {
        let cli = parse_args(&["--single-cpu-toggle"]).unwrap();
        assert!(cli.single_cpu_toggle);
    }

    #[test]
    fn test_sort_by_mem_short() {
        let cli = parse_args(&["-M"]).unwrap();
        assert!(cli.sort_by_mem);
    }

    #[test]
    fn test_sort_by_mem_long() {
        let cli = parse_args(&["--sort-by-mem"]).unwrap();
        assert!(cli.sort_by_mem);
    }

    #[test]
    fn test_help_short() {
        let cli = parse_args(&["-h"]).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn test_help_long() {
        let cli = parse_args(&["--help"]).unwrap();
        assert!(cli.help);
    }

    // ========== AI-Ready结构化输出选项测试 ==========

    #[test]
    fn test_json_flag() {
        let cli = parse_args(&["--json"]).unwrap();
        assert!(cli.json);
        assert!(!cli.yaml);
    }

    #[test]
    fn test_yaml_flag() {
        let cli = parse_args(&["--yaml"]).unwrap();
        assert!(cli.yaml);
        assert!(!cli.json);
    }

    #[test]
    fn test_pretty_flag() {
        let cli = parse_args(&["--json", "--pretty"]).unwrap();
        assert!(cli.json);
        assert!(cli.pretty);
    }

    #[test]
    fn test_schema_version_flag() {
        let cli = parse_args(&["--schema-version"]).unwrap();
        assert!(cli.schema_version);
    }

    #[test]
    fn test_json_yaml_conflict() {
        // --json和--yaml互斥
        let result = parse_args(&["--json", "--yaml"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "top: --json and --yaml are mutually exclusive");
    }

    #[test]
    fn test_pretty_requires_json() {
        // --pretty需要--json
        let result = parse_args(&["--pretty"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "top: --pretty requires --json");
    }

    #[test]
    fn test_json_with_batch() {
        let cli = parse_args(&["-b", "--json", "-n", "1"]).unwrap();
        assert!(cli.batch);
        assert!(cli.json);
        assert_eq!(cli.iterations, Some(1));
    }

    #[test]
    fn test_yaml_with_batch() {
        let cli = parse_args(&["-b", "--yaml", "-n", "1"]).unwrap();
        assert!(cli.batch);
        assert!(cli.yaml);
        assert_eq!(cli.iterations, Some(1));
    }

    // ========== 组合选项测试 ==========

    #[test]
    fn test_batch_with_iterations() {
        let cli = parse_args(&["-b", "-n", "3"]).unwrap();
        assert!(cli.batch);
        assert_eq!(cli.iterations, Some(3));
    }

    #[test]
    fn test_batch_with_delay_and_iterations() {
        let cli = parse_args(&["-b", "-d", "1.0", "-n", "5"]).unwrap();
        assert!(cli.batch);
        assert_eq!(cli.delay, Some(1.0));
        assert_eq!(cli.iterations, Some(5));
    }

    #[test]
    fn test_multiple_toggles() {
        let cli = parse_args(&["-c", "-i", "-S", "-1"]).unwrap();
        assert!(cli.cmdline_toggle);
        assert!(cli.idle_toggle);
        assert!(cli.accum_time_toggle);
        assert!(cli.single_cpu_toggle);
    }

    #[test]
    fn test_user_filter_with_batch() {
        let cli = parse_args(&["-b", "-u", "root", "-n", "1"]).unwrap();
        assert!(cli.batch);
        assert_eq!(cli.filter_euser, Some("root".to_string()));
        assert_eq!(cli.iterations, Some(1));
    }

    #[test]
    fn test_pid_filter_with_batch() {
        let cli = parse_args(&["-b", "-p", "1,2,3", "-n", "1"]).unwrap();
        assert!(cli.batch);
        assert_eq!(cli.pid, Some("1,2,3".to_string()));
        assert_eq!(cli.iterations, Some(1));
    }

    #[test]
    fn test_memory_scales() {
        let cli = parse_args(&["-E", "g", "-e", "m"]).unwrap();
        assert_eq!(cli.scale_summary_mem, Some('g'));
        assert_eq!(cli.scale_task_mem, Some('m'));
    }

    #[test]
    fn test_sort_options() {
        let cli = parse_args(&["-o", "PID"]).unwrap();
        assert_eq!(cli.sort_field, Some("PID".to_string()));
        assert!(!cli.sort_by_mem);
    }

    #[test]
    fn test_sort_by_mem_option() {
        let cli = parse_args(&["-M"]).unwrap();
        assert!(cli.sort_by_mem);
    }

    // ========== parse() 函数测试 ==========

    #[test]
    fn test_print_help_no_panic() {
        // 确保 print_help 不会 panic
        print_help();
    }

    #[test]
    fn test_print_field_names_no_panic() {
        // 确保 print_field_names 不会 panic
        print_field_names();
    }

    // ========== 错误处理测试 ==========

    #[test]
    fn test_invalid_delay() {
        let result = parse_args(&["-d", "abc"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "top: bad delay interval 'abc'");
    }

    #[test]
    fn test_invalid_iterations() {
        let result = parse_args(&["-n", "abc"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "top: bad iterations argument 'abc'");
    }

    #[test]
    fn test_invalid_width() {
        let result = parse_args(&["-w", "abc"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "top: bad width arg 'abc'");
    }

    #[test]
    fn test_unknown_option() {
        let result = parse_args(&["--unknown-option"]);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unrecognized option"));
    }

    #[test]
    fn test_missing_delay_value() {
        let result = parse_args(&["-d"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "option requires an argument -- 'd'");
    }

    #[test]
    fn test_missing_iterations_value() {
        let result = parse_args(&["-n"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "option requires an argument -- 'n'");
    }

    #[test]
    fn test_missing_pid_value() {
        let result = parse_args(&["-p"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "option requires an argument -- 'p'");
    }

    #[test]
    fn test_missing_user_value() {
        let result = parse_args(&["-u"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "option requires an argument -- 'u'");
    }

    #[test]
    fn test_missing_sort_field_value() {
        let result = parse_args(&["-o"]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "option requires an argument -- 'o'");
    }
}
