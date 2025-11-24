mod help;
mod output;
mod parser;
mod display;
mod select;
mod stacktrace;
mod sortformat;
mod global;

fn init_locale_and_textdomain() {}
fn init_timezone() {}
fn init_signal_handlers() {}

/// 处理 BSD `L` 格式说明输出；返回是否已处理（早退）
fn handle_format_specifiers(cli: &parser::Cli) -> bool {
    if cli.show_format_specifiers {
        let raw: Vec<String> = std::env::args().collect();
        let has_other = raw.iter().skip(1).any(|s| s != "L");
        if has_other {
            eprintln!("error: the option is exclusive: L");
            help::print_upstream_help_stderr();
            return true;
        }
        help::print_format_specifiers();
        return true;
    }
    false
}

/// 当检测到不支持的 BSD 选项时，打印错误与帮助；返回是否已处理（早退）
fn handle_unsupported_bsd(cli: &parser::Cli) -> bool {
    if cli.unsupported_bsd {
        eprintln!("error: unsupported option (BSD syntax)");
        help::print_upstream_help_stderr();
        return true;
    }
    false
}

/// 校验 quick 模式（q/-q/--quick-pid）的使用次数与不可组合约束
/// 失败返回 Err(()) 并打印上游一致的错误信息
fn validate_quick(cli: &parser::Cli) -> Result<(), ()> {
    if !cli.quick_pid.is_empty() || cli.q_used_count > 0 {
        if cli.q_used_count > 1 {
            eprintln!("q/-q/--quick-pid can only be used once.");
            return Err(());
        }
        let combined = cli.deselect
            || cli.all_a
            || cli.all_e
            || cli.opt_a
            || cli.opt_d
            || cli.a_positional
            || cli.x_positional
            || cli.t_positional
            || !cli.by_comm.is_empty()
            || !cli.by_rgid.is_empty()
            || !cli.by_group.is_empty()
            || !cli.by_pid.is_empty()
            || !cli.by_ppid.is_empty()
            || !cli.by_sid.is_empty()
            || !cli.by_tty.is_empty()
            || !cli.by_euid.is_empty()
            || !cli.by_ruid.is_empty();
        if combined || cli.q_blank_list {
            eprintln!("q/-q/--quick-pid cannot be combined with other selection options.");
            return Err(());
        }
    }
    Ok(())
}

/// 校验 TTY 空白列表错误路径（仅 GNU 语义生效，BSD 人格下不报错）
fn validate_tty_blank(cli: &parser::Cli) -> Result<(), ()> {
    if cli.tty_blank_list && !cli.t_bsd_personality {
        eprintln!("error: process ID list syntax error ");
        help::print_upstream_help_stderr();
        return Err(());
    }
    Ok(())
}

/// 校验选择器冲突：-a 与 BSD x，或 -d 与 BSD x 与 r 的组合
fn validate_selection_conflicts(cli: &parser::Cli) -> Result<(), ()> {
    if cli.opt_a && cli.x_positional {
        eprintln!("error: process selection options conflict");
        help::print_upstream_help_stderr();
        return Err(());
    }
    if cli.opt_d && cli.x_positional && cli.r_positional {
        eprintln!("error: process selection options conflict");
        help::print_upstream_help_stderr();
        return Err(());
    }
    Ok(())
}

/// 分发帮助页面：根据 `--help <section>` 或其短别名打印对应内容
/// 返回是否已处理（早退）
fn dispatch_help(cli: &parser::Cli) -> bool {
    if let Some(section) = cli.help.as_deref() {
        match section {
            "UPSTREAM" => help::print_upstream_help(),
            "simple" | "s" => help::print_help_simple(),
            "list" | "l" => help::print_help_list(),
            "output" | "o" => help::print_help_output(),
            "threads" | "t" => help::print_help_threads(),
            "misc" | "m" => help::print_help_misc(),
            "all" | "a" => help::print_help_all(),
            _ => help::print_upstream_help(),
        }
        return true;
    }
    false
}

/// 打印版本信息；返回是否已处理（早退）
fn handle_version(cli: &parser::Cli) -> bool {
    if cli.version {
        help::print_upstream_version();
        return true;
    }
    false
}

/// 程序入口：初始化 libproc，解析 CLI，执行早退校验与帮助/版本分发，最后进入运行器
fn main() {
    let prog_name = std::env::args().next().unwrap_or_else(|| "ps".to_string());
    libproc::init();
    let _ = libproc::hz();
    init_locale_and_textdomain();
    init_timezone();
    stacktrace::init_stack_trace(&prog_name);
    init_signal_handlers();

    let cli = parser::parse();

    if handle_format_specifiers(&cli) {
        return;
    }
    if handle_unsupported_bsd(&cli) {
        return;
    }

    if validate_quick(&cli).is_err() {
        return;
    }
    if validate_tty_blank(&cli).is_err() {
        return;
    }
    if validate_selection_conflicts(&cli).is_err() {
        return;
    }

    if dispatch_help(&cli) {
        return;
    }
    if handle_version(&cli) {
        return;
    }

    global::run(&cli);
}
