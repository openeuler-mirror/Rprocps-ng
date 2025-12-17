//! free 命令入口点
//!
//! 解析命令行参数，处理帮助和版本选项，创建 Runner 并执行。

use clap::Parser;
use free::cli::{self, Cli};
use free::config::Config;
use free::runner::Runner;

fn main() {
    let cli = Cli::parse();

    // 处理 --help 选项
    if cli.help {
        cli::print_upstream_help();
        return;
    }

    // 处理 --version 选项
    if cli.version {
        cli::print_upstream_version();
        return;
    }

    // 从命令行参数构建配置
    let config = match Config::from_cli(&cli) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("free: {e}");
            std::process::exit(e.exit_code());
        }
    };

    // 创建 Runner 并执行
    let mut runner = Runner::new(config);
    let exit_code = runner.run();
    std::process::exit(exit_code);
}
