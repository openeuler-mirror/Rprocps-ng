//! slabtop 命令入口点
//!
//! 本模块实现 slabtop 命令的入口逻辑，包括：
//! - 解析命令行参数
//! - 处理特殊选项（-h、-V）
//! - 启动运行器

use std::process::ExitCode;

use libproc::slabinfo::read_slabinfo;
use slabtop::{cli, Config, Runner};

fn main() -> ExitCode {
    // 1. 解析命令行参数
    let cli_args = cli::parse();

    // 2. 处理 -h/--help 选项
    if cli_args.help {
        cli::print_help();
        return ExitCode::SUCCESS;
    }

    // 3. 处理 -V/--version 选项
    if cli_args.version {
        cli::print_version();
        return ExitCode::SUCCESS;
    }

    // 4. 提前验证参数组合（匹配原生 slabtop 行为）
    // 原生 slabtop 在访问 slabinfo 之前进行这些验证

    // 4.1 检查 -d 和 -o 选项是否同时使用
    if cli_args.delay.is_some() && cli_args.once {
        eprintln!("slabtop: Cannot combine -d and -o options");
        return ExitCode::FAILURE;
    }

    // 4.2 验证 delay 参数值
    if let Some(delay) = cli_args.delay {
        if delay <= 0.0 {
            // 格式化延迟值，确保显示小数点（与原生 slabtop 一致）
            let delay_str = if delay.fract() == 0.0 {
                format!("{:.1}", delay)
            } else {
                format!("{}", delay)
            };
            eprintln!("slabtop: illegal delay: '{}'", delay_str);
            return ExitCode::FAILURE;
        }
    }

    // 5. 尝试读取 slabinfo（匹配原生 slabtop 行为）
    // 原生 slabtop 在 sort key 验证之前就尝试访问 /proc/slabinfo
    // 这样可以确保权限错误优先于 sort key 验证错误
    if let Err(e) = read_slabinfo() {
        // 提取错误消息，移除路径信息以匹配原生格式
        let error_msg = e.to_string();
        let simplified_msg = if let Some(pos) = error_msg.find(": /proc/") {
            &error_msg[..pos]
        } else {
            &error_msg
        };
        eprintln!(
            "slabtop: Unable to create slabinfo structure: {}",
            simplified_msg
        );
        return ExitCode::FAILURE;
    }

    // 6. 构建配置
    let config = match Config::from_cli(&cli_args) {
        Ok(config) => config,
        Err(e) => {
            // 对于 InvalidArgument 错误，直接输出错误消息（不添加前缀）
            if e.is_invalid_argument() {
                // 提取错误消息（去掉 "无效参数: " 前缀）
                let msg = e.to_string();
                if let Some(stripped) = msg.strip_prefix("无效参数: ") {
                    eprintln!("slabtop: {}", stripped);
                } else {
                    eprintln!("slabtop: {}", msg);
                }
            } else {
                eprintln!("slabtop: {}", e);
            }
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 7. 创建并运行 Runner
    let mut runner = Runner::new(config);
    let exit_code = runner.run();

    ExitCode::from(exit_code as u8)
}
