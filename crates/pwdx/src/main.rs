//! pwdx：重构版 pwdx，显示指定进程的工作目录（CWD）
//!
//! 采用模块化架构，充分利用 libproc API 的类型安全、懒加载和缓存特性。
//! 支持多种输出格式、监控模式、过滤和排序等高级功能。

mod types;
mod cli;
mod query;
mod formatter;
mod runner;

fn main() {
    // 1. 解析命令行参数
    let config = match cli::parse() {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(2);
        }
    };
    
    // 2. 处理帮助和版本选项
    if config.help {
        cli::print_help();
        std::process::exit(0);
    }
    
    if config.version {
        cli::print_version();
        std::process::exit(0);
    }
    
    // 3. 创建 ProcInfo 实例
    let info = libproc::ProcInfo::new();
    
    // 4. 执行命令
    let exit_code = runner::run(&info, &config);
    
    // 5. 退出
    std::process::exit(exit_code);
}
