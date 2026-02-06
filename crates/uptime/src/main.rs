// 新架构的模块声明
mod cli;
mod collector;
mod config;
mod error;
mod formatter;
mod runner;
mod types;

// 旧模块（保留用于测试对比）
#[cfg(test)]
mod app;
#[cfg(test)]
mod data;
#[cfg(test)]
mod output;
#[cfg(test)]
mod time;

fn main() {
    // 解析命令行参数
    let cli_args = cli::parse();

    // 处理帮助选项
    if cli_args.help {
        cli::print_help();
        return;
    }

    // 处理版本选项
    if cli_args.version {
        cli::print_version();
        return;
    }

    // 创建配置并执行
    let config = config::Config::from_cli(&cli_args);

    // 执行主逻辑并处理错误
    if let Err(e) = runner::run(&config) {
        eprintln!("uptime: {}", e);
        std::process::exit(1);
    }
}
