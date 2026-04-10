//! pkill 命令入口点
//!
//! 本模块实现 pkill 命令的入口逻辑，包括：
//! - 解析命令行参数
//! - 处理特殊选项（-h、-V）
//! - 创建运行器并执行
//! - 返回正确的退出码
//!
//! # 功能
//!
//! - 根据进程名或命令行匹配进程并发送信号
//! - 支持正则表达式和精确匹配
//! - 支持多种过滤条件（用户、终端、父进程等）
//! - 支持多种信号指定方式
//!
//! # 使用示例
//!
//! ```bash
//! # 终止名为 firefox 的进程
//! pkill firefox
//!
//! # 发送 SIGKILL 信号
//! pkill -9 firefox
//! pkill -KILL firefox
//! pkill --signal KILL firefox
//!
//! # 匹配完整命令行
//! pkill -f "python script.py"
//!
//! # 按用户过滤
//! pkill -u root sshd
//!
//! # 显示被信号影响的进程
//! pkill -e firefox
//! ```
//!
//! # 退出码
//!
//! - `0`: 成功发送信号到至少一个进程
//! - `1`: 未找到匹配进程
//! - `2`: 语法错误或无效参数
//! - `3`: 致命错误

use std::process::ExitCode;

use pkill::{cli, Runner};

/// 程序入口点
///
/// 解析命令行参数，执行相应操作，并返回适当的退出码。
///
/// # 流程
///
/// 1. 解析命令行参数（处理 --help 和 --version 在 cli::parse 中完成）
/// 2. 创建运行器
/// 3. 执行主逻辑
/// 4. 返回退出码
///
/// # 退出码
///
/// - `0`: 成功发送信号到至少一个进程
/// - `1`: 未找到匹配进程
/// - `2`: 语法错误或无效参数
/// - `3`: 致命错误
fn main() -> ExitCode {
    // 1. 解析命令行参数
    // 注意：--help 在 cli::parse() 中处理并直接退出
    // 注意：--version 由 clap 自动处理并直接退出
    let config = match cli::parse() {
        Ok(config) => config,
        Err(e) => {
            let code = e.exit_code();
            // 对于互斥选项错误，帮助信息已经打印过了，不需要额外输出
            if !matches!(e, pkill::error::PkillError::MutuallyExclusiveOptions) {
                // 检查是否是选项解析错误（已在 cli.rs 中处理过输出）
                let is_opt_error = matches!(
                    e,
                    pkill::error::PkillError::InvalidOption(_)
                        | pkill::error::PkillError::UnrecognizedOption(_)
                        | pkill::error::PkillError::OptionRequiresArgument(_)
                );
                
                if !is_opt_error {
                    // 输出错误信息到标准错误
                    eprintln!("{e}");
                }
                
                // 对于无效信号错误，输出帮助信息（与原生 pkill 一致）
                if matches!(e, pkill::error::PkillError::InvalidSignal(_)) {
                    cli::print_help_stderr();
                }
                // 对于缺少匹配条件或无效参数错误，输出帮助提示（与原生 pkill 一致）
                if matches!(
                    e,
                    pkill::error::PkillError::NoMatchingCriteria
                        | pkill::error::PkillError::InvalidArgument(_)
                ) {
                    eprintln!("Try `pkill --help' for more information.");
                }
            }
            // 返回适当的退出码
            return ExitCode::from(code as u8);
        }
    };

    // 2. 创建运行器
    let runner = match Runner::new(config) {
        Ok(runner) => runner,
        Err(e) => {
            // 输出错误信息到标准错误
            eprintln!("{e}");
            // 返回适当的退出码
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 3. 执行主逻辑并获取退出码
    // Runner::run() 内部处理：
    // - 进程匹配
    // - 信号发送
    // - echo 模式输出
    // - 计数模式输出
    // - 权限错误输出
    let exit_code = runner.run();

    // 4. 返回退出码
    // - 0: 成功发送信号到至少一个进程
    // - 1: 未找到匹配进程
    // - 2: 语法错误
    // - 3: 致命错误
    ExitCode::from(exit_code as u8)
}

#[cfg(test)]
mod tests {
    use pkill::exit_code;

    /// 测试退出码常量值
    #[test]
    fn test_exit_code_values() {
        assert_eq!(exit_code::SUCCESS, 0);
        assert_eq!(exit_code::NO_MATCH, 1);
        assert_eq!(exit_code::SYNTAX_ERROR, 2);
        assert_eq!(exit_code::FATAL_ERROR, 3);
    }

    /// 测试退出码值互不相同
    #[test]
    fn test_exit_code_values_are_distinct() {
        let codes = [
            exit_code::SUCCESS,
            exit_code::NO_MATCH,
            exit_code::SYNTAX_ERROR,
            exit_code::FATAL_ERROR,
        ];
        for i in 0..codes.len() {
            for j in (i + 1)..codes.len() {
                assert_ne!(codes[i], codes[j], "退出码值应该互不相同");
            }
        }
    }
}
