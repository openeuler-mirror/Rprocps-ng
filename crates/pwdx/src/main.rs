//! pwdx：重构版 pwdx，显示指定进程的工作目录（CWD）
//!
//! 对齐上游行为：读取 `/proc/<pid>/cwd`，在无法读取时返回错误提示（如权限不足）。
//! 模块化目标：入口仅负责参数解析与调度，底层解析与兼容性由 `libproc` 与 `local` 提供。

mod cli;
mod query;

fn main() {
    libproc::init();
    let pid_entries = cli::parse();
    let exit_code = query::run(&pid_entries);
    std::process::exit(exit_code);
}
