//! sysctl - 读取和写入内核参数
//!
//! 这是 sysctl 命令的 Rust 实现，用于查看和修改 Linux 内核参数。
//!
//! # 用法
//!
//! ```text
//! sysctl [options] [variable[=value] ...]
//! ```
//!
//! # 示例
//!
//! ```text
//! # 读取单个参数
//! sysctl kernel.hostname
//!
//! # 显示所有参数
//! sysctl -a
//!
//! # 写入参数（需要 root 权限）
//! sysctl -w kernel.hostname=myhost
//!
//! # 从配置文件加载
//! sysctl -p /etc/sysctl.conf
//! ```

use sysctl::cli;
use sysctl::runner::Runner;

fn main() {
    // 解析命令行参数并构建配置
    // 注意：-h/--help 和 -V/--version 选项会在 cli::parse() 中直接处理并退出
    let config = match cli::parse() {
        Ok(config) => config,
        Err(e) => {
            // 只在错误消息非空时输出错误消息到 stderr
            // 空消息表示错误已经在解析过程中输出过了
            if let sysctl::error::Error::Parse { message } = &e {
                if !message.is_empty() {
                    eprintln!("{}", e);
                    eprintln!("Try `sysctl --help' for more information.");
                }
            } else {
                eprintln!("{}", e);
            }
            std::process::exit(e.exit_code());
        }
    };

    // 创建运行器并执行
    let runner = Runner::new(config);
    let exit_code = runner.run();

    // 返回退出码
    std::process::exit(exit_code);
}
