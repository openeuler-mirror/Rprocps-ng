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

    // 3. 创建配置并验证
    let config = match config::Config::from_cli(&cli_args) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(e.exit_code());
        }
    };

    // 4. 创建 ProcInfo 实例
    let info = libproc::ProcInfo::new();

    // 5. 执行命令
    let exit_code = runner::run(&info, &config);

    // 6. 退出
    std::process::exit(exit_code);
}
