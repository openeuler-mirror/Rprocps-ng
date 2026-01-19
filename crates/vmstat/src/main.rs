//! vmstat - 虚拟内存统计
//!
//! vmstat 命令的主入口点

use std::process;
use vmstat::{cli::Cli, config::Config, Runner};

fn main() {
    // 解析命令行参数
    let cli = Cli::parse_args();

    // 创建配置
    let config = match Config::from_cli(&cli) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("vmstat: {}", e);
            process::exit(e.exit_code());
        }
    };

    // 创建并运行 runner
    let mut runner = Runner::new(config);
    let exit_code = runner.run();

    process::exit(exit_code);
}
