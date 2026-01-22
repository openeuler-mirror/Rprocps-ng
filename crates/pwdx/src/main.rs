//! pwdx：重构版 pwdx，显示指定进程的工作目录（CWD）
//!
//! 采用模块化架构，充分利用 libproc API 的类型安全、懒加载和缓存特性。

mod cli;
mod config;
mod error;
mod formatter;
mod runner;
mod types;

fn main() {
    // 1. 解析命令行参数
    let cli_args = cli::parse();

    // 2. 处理帮助和版本选项
    if cli_args.help {
        cli::print_help();
        std::process::exit(0);
    }

    if cli_args.version {
        cli::print_version();
        std::process::exit(0);
    }

    // 3. 创建配置（临时使用 Config 结构，将在任务 5 中完善）
    let config = config::Config {
        pids: cli_args.pids.clone(),
        help: false,
        version: false,
    };

    // 4. 验证至少有一个 PID
    if config.pids.is_empty() {
        eprintln!("pwdx: no process id specified");
        std::process::exit(2);
    }

    // 5. 创建 ProcInfo 实例
    let info = libproc::ProcInfo::new();

    // 6. 执行命令
    let exit_code = runner::run(&info, &config);

    // 7. 退出
    std::process::exit(exit_code);
}
