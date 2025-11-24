//! pwdx：重构版 pwdx，显示指定进程的工作目录（CWD）
//!
//! 对齐上游行为：读取 `/proc/<pid>/cwd`，在无法读取时返回错误提示（如权限不足）。
//! 模块化目标：入口仅负责参数解析与调度，底层解析与兼容性由 `libproc` 与 `local` 提供。

mod cli;


fn main() {
    libproc::init();
    let cli = cli::parse();
    if cli.help { return; }
    if cli.version { return; }
    for pid in cli.pids {
        let link = format!("/proc/{}/cwd", pid);
        match std::fs::read_link(&link) {
            Ok(p) => {
                println!("{}: {}", pid, p.to_string_lossy());
            }
            Err(_) => {
                eprintln!("{}: No such process", pid);
            }
        }
    }
}
