//! pwdx-rs：重构版 pwdx，显示指定进程的工作目录（CWD）
//!
//! 对齐上游行为：读取 `/proc/<pid>/cwd`，在无法读取时返回错误提示（如权限不足）。
//! 模块化目标：入口仅负责参数解析与调度，底层解析与兼容性由 `libproc` 与 `local` 提供。

use clap::Parser;

/// 命令行参数
#[derive(Parser, Debug)]
#[command(name = "pwdx", version, about = "report current working directory of a process")]
struct Cli {
    /// 目标 PID 列表
    #[arg(value_name = "pid", num_args = 1..)]
    pids: Vec<i32>,
}

fn main() {
    libproc::init();
    let cli = Cli::parse();
    for pid in cli.pids {
        let link = format!("/proc/{}/cwd", pid);
        match std::fs::read_link(&link) {
            Ok(p) => {
                println!("{}: {}", pid, p.to_string_lossy());
            }
            Err(e) => {
                println!("{}: {}", pid, e);
            }
        }
    }
}

