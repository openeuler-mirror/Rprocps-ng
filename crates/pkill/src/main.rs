//! pkill - 根据名称和其他属性向进程发送信号
//!
//! 使用 Rust 类型系统保证进程匹配的安全性，完全对齐 procps-ng 的 pkill 行为。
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
//! - `0`: 成功发送信号（需求 5.1）
//! - `1`: 未找到匹配进程（需求 5.2）
//! - `2`: 语法错误或无效参数（需求 5.3）
//! - `3`: 致命错误（需求 5.4）

use pkill::cli;
use pkill::runner::Runner;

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
/// - `0`: 成功发送信号（需求 5.1）
/// - `1`: 未找到匹配进程（需求 5.2）
/// - `2`: 语法错误或无效参数（需求 5.3）
/// - `3`: 致命错误（需求 5.4）
///
/// # 需求
///
/// - 需求 5.1-5.4: 退出码
/// - 需求 7.1: 帮助信息（在 cli::parse 中处理）
/// - 需求 7.2: 版本信息（由 clap 自动处理）
fn main() {
    // 解析命令行参数
    // 注意：--help 在 cli::parse() 中处理并直接退出
    // 注意：--version 由 clap 自动处理并直接退出
    let config = match cli::parse() {
        Ok(config) => config,
        Err(e) => {
            // 输出错误信息到标准错误（需求 6.1-6.3）
            eprintln!("{e}");
            // 返回适当的退出码（需求 5.3）
            std::process::exit(e.exit_code());
        }
    };

    // 创建运行器
    let runner = match Runner::new(config) {
        Ok(runner) => runner,
        Err(e) => {
            // 输出错误信息到标准错误
            eprintln!("{e}");
            // 返回适当的退出码
            std::process::exit(e.exit_code());
        }
    };

    // 执行主逻辑并获取退出码
    // Runner::run() 内部处理：
    // - 进程匹配
    // - 信号发送
    // - echo 模式输出（需求 1.4）
    // - 计数模式输出（需求 1.5）
    // - 权限错误输出（需求 6.4）
    let code = runner.run();

    // 退出程序，返回适当的退出码
    // - 0: 成功发送信号（需求 5.1）
    // - 1: 未找到匹配进程（需求 5.2）
    // - 2: 语法错误（需求 5.3）
    // - 3: 致命错误（需求 5.4）
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use pkill::error::exit_code;

    /// 测试退出码常量值
    #[test]
    fn test_exit_code_values() {
        assert_eq!(exit_code::SUCCESS, 0);
        assert_eq!(exit_code::NO_MATCH, 1);
        assert_eq!(exit_code::SYNTAX_ERROR, 2);
        assert_eq!(exit_code::FATAL_ERROR, 3);
    }
}
