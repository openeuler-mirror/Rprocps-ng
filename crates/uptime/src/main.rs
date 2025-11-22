// 新架构的模块声明
mod error;
mod collector;
mod formatter;
mod config;

// 旧模块（待重构）
mod app;
mod cli;
mod data;
mod output;
mod time;

fn main() {
    let cli = cli::parse();
    
    if cli.help {
        cli::print_help();
        return;
    }
    
    if cli.version {
        cli::print_version();
        return;
    }
    
    app::run(&cli);
}
