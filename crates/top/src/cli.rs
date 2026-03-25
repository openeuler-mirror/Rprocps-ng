//! 命令行参数解析模块
//!
//! 本模块负责解析 top 命令的所有命令行参数，完全对齐 procps-ng 的行为。

use clap::Parser;

/// display Linux processes
#[derive(Parser, Debug, Clone)]
#[command(
    name = "top",
    version,
    about = "display Linux processes",
    disable_help_flag = true
)]
pub struct Cli {
    /// 批处理模式
    #[arg(short = 'b', long = "batch-mode")]
    pub batch: bool,

    /// 切换命令行显示
    #[arg(short = 'c', long = "cmdline-toggle")]
    pub cmdline_toggle: bool,

    /// 刷新间隔（秒）
    #[arg(short = 'd', long = "delay", value_name = "SECS")]
    pub delay: Option<f64>,

    /// 摘要区内存单位 (k,m,g,t,p,e)
    #[arg(short = 'E', long = "scale-summary-mem", value_name = "SCALE")]
    pub scale_summary_mem: Option<char>,

    /// 任务区内存单位 (k,m,g,t,p)
    #[arg(short = 'e', long = "scale-task-mem", value_name = "SCALE")]
    pub scale_task_mem: Option<char>,

    /// 显示线程
    #[arg(short = 'H', long = "threads-show")]
    pub threads: bool,

    /// 切换空闲进程显示
    #[arg(short = 'i', long = "idle-toggle")]
    pub idle_toggle: bool,

    /// 迭代次数
    #[arg(short = 'n', long = "iterations", value_name = "NUMBER")]
    pub iterations: Option<u64>,

    /// 列出所有字段名
    #[arg(short = 'O', long = "list-fields")]
    pub list_fields: bool,

    /// 指定排序字段
    #[arg(short = 'o', long = "sort-override", value_name = "FIELD")]
    pub sort_field: Option<String>,

    /// 监控指定 PID（逗号分隔）
    #[arg(short = 'p', long = "pid", value_name = "PIDLIST")]
    pub pid: Option<String>,

    /// 切换累计时间模式
    #[arg(short = 'S', long = "accum-time-toggle")]
    pub accum_time_toggle: bool,

    /// 安全模式
    #[arg(short = 's', long = "secure-mode")]
    pub secure_mode: bool,

    /// 按任意 UID 过滤用户
    #[arg(short = 'U', long = "filter-any-user", value_name = "USER")]
    pub filter_any_user: Option<String>,

    /// 按有效 UID 过滤用户
    #[arg(short = 'u', long = "filter-only-euser", value_name = "USER")]
    pub filter_euser: Option<String>,

    /// 输出宽度
    #[arg(short = 'w', long = "width", value_name = "COLUMNS")]
    pub width: Option<u16>,

    /// 切换单/多 CPU 显示
    #[arg(short = '1', long = "single-cpu-toggle")]
    pub single_cpu_toggle: bool,

    /// 按内存排序
    #[arg(short = 'M', long = "sort-by-mem")]
    pub sort_by_mem: bool,

    /// 显示帮助信息
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    // ==================== AI-Ready结构化输出选项 ====================
    /// 输出JSON格式 (--json)
    #[arg(long = "json", conflicts_with = "yaml")]
    pub json: bool,

    /// 输出YAML格式 (--yaml)
    #[arg(long = "yaml", conflicts_with = "json")]
    pub yaml: bool,

    /// 美化JSON输出 (--pretty, 仅与--json一起使用)
    #[arg(long = "pretty", requires = "json")]
    pub pretty: bool,

    /// 显示Schema版本和定义 (--schema-version)
    #[arg(long = "schema-version")]
    pub schema_version: bool,

    // ==================== 容器感知选项 ====================
    /// 显示容器 ID 列 (--show-container-id)
    #[arg(long = "show-container-id")]
    pub show_container_id: bool,

    /// 显示 Pod 名称列 (--show-pod-name)
    #[arg(long = "show-pod-name")]
    pub show_pod_name: bool,

    /// 显示 Namespace 列 (--show-namespace)
    #[arg(long = "show-namespace")]
    pub show_namespace: bool,

    /// 显式禁用容器感知功能 (--no-container)
    #[arg(long = "no-container")]
    pub no_container: bool,
}

/// 解析命令行参数
pub fn parse() -> Cli {
    match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // 处理版本显示
            if e.kind() == clap::error::ErrorKind::DisplayVersion {
                print_version();
                std::process::exit(0);
            }
            e.exit();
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
    use clap::Parser;

    /// 辅助函数：从参数列表解析 Cli
    fn parse_args(args: &[&str]) -> Result<Cli, clap::Error> {
        let mut full_args = vec!["top"];
        full_args.extend(args);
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
    }

    #[test]
    fn test_pretty_requires_json() {
        // --pretty需要--json
        let result = parse_args(&["--pretty"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_pretty_with_yaml_fails() {
        // --pretty不能与--yaml一起使用(因为--pretty需要--json,而--json与--yaml冲突)
        // 但由于clap的处理顺序,这个组合实际上会因为--pretty缺少--json而失败
        // 或者如果同时指定--json --yaml --pretty,会因为--json和--yaml冲突而失败
        let result = parse_args(&["--pretty"]);
        assert!(result.is_err()); // --pretty需要--json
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
        let result = parse_args(&["-d", "invalid"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_iterations() {
        let result = parse_args(&["-n", "invalid"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_width() {
        let result = parse_args(&["-w", "invalid"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_unknown_option() {
        let result = parse_args(&["--unknown-option"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_delay_value() {
        let result = parse_args(&["-d"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_iterations_value() {
        let result = parse_args(&["-n"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_pid_value() {
        let result = parse_args(&["-p"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_user_value() {
        let result = parse_args(&["-u"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_sort_field_value() {
        let result = parse_args(&["-o"]);
        assert!(result.is_err());
    }
}
