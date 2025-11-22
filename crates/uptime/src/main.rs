// 新架构的模块声明
mod error;
mod collector;
mod formatter;
mod config;
mod runner;
mod cli;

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
    runner::run(&config);
}
