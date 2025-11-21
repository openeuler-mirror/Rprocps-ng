//! pwdx：重构版 pwdx，显示指定进程的工作目录（CWD）
//!
//! 对齐上游行为：读取 `/proc/<pid>/cwd`，在无法读取时返回错误提示（如权限不足）。
//! 模块化目标：入口仅负责参数解析与调度，底层解析与兼容性由 `libproc` 与 `local` 提供。

mod cli;


fn main() {
    libproc::init();
    let pid_entries = cli::parse();
    let mut exit_code = 0;
    for entry in pid_entries {
        // 使用原始字符串构建路径，这样带前导零的 PID 会查找失败
        let link = format!("/proc/{}/cwd", entry.original);
        match std::fs::read_link(&link) {
            Ok(p) => {
                println!("{}: {}", entry.original, p.to_string_lossy());
            }
            Err(_) => {
                eprintln!("{}: No such process", entry.original);
                exit_code = 1;
            }
        }
    }
    std::process::exit(exit_code);
}
