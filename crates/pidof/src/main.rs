//! pidof - 查找正在运行的程序的进程ID
//! 
//! 使用 libproc V2 API 实现高性能进程查找
//! 完全对齐 procps-ng 4.0.5 的 pidof 行为

mod cli;
mod finder;
mod matcher;
mod filter;
mod output;
mod types;

use libproc::v2::ProcInfo;

fn main() {
    // 解析命令行参数
    let config = cli::parse();
    
    // 处理帮助和版本选项
    if config.help {
        cli::print_help();
        std::process::exit(0);
    }
    
    if config.version {
        cli::print_version();
        std::process::exit(0);
    }
    
    // 创建 ProcInfo 实例（V2 API 入口）
    let info = ProcInfo::new();
    
    // 执行查找
    let exit_code = finder::run(&info, &config);
    
    // 退出
    std::process::exit(exit_code);
}