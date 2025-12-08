//! sysctl - 读取和写入内核参数
//!
//! 这是 sysctl 命令的 Rust 实现，用于查看和修改 Linux 内核参数。

use sysctl::cli::{print_help, print_version, Cli};

fn main() {
    let cli = Cli::parse_args();

    // 处理帮助和版本选项
    if cli.help {
        print_help();
        return;
    }

    if cli.version {
        print_version();
        return;
    }

    // 占位实现，后续任务会完善
    eprintln!("sysctl: not yet implemented");
    std::process::exit(1);
}
