//! Kill 命令执行器
//!
//! 提供运行 kill 命令的辅助函数

use compat_test::{CommandResult, CommandRunner};

/// 获取 kill 命令运行器
fn get_runner() -> CommandRunner {
    CommandRunner::new("kill")
}

/// 运行 kill 命令
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果
pub fn run_kill_command(args: &[&str]) -> CommandResult {
    get_runner().run_our(args)
}

/// 运行系统原生 kill 命令（用于兼容性测试）
///
/// # 参数
///
/// * `args` - 命令行参数
///
/// # 返回值
///
/// 返回命令执行结果，如果系统没有 kill 命令则返回 None
pub fn run_system_kill_command(args: &[&str]) -> Option<CommandResult> {
    get_runner().run_system(args)
}

/// 检查是否有系统 kill 命令可用
pub fn has_system_kill() -> bool {
    get_runner().has_system_command()
}
