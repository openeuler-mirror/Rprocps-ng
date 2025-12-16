//! 命令行参数解析
//!
//! 使用 clap 解析命令行参数，完全对齐原生 pkill。
//! 将在任务 7 中完善实现。

use crate::config::Config;
use crate::error::{PkillError, Result};

/// 解析命令行参数
///
/// 返回运行时配置或错误。
pub fn parse() -> Result<Config> {
    // 临时实现，将在任务 7 中完善
    Err(PkillError::InvalidArgument("not implemented yet".to_string()))
}

/// 打印帮助信息
///
/// 输出格式与原生 pkill --help 完全一致。
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" pkill [options] <pattern>");
    println!();
    println!("Options:");
    println!(" -<sig>                    signal to send (either number or name)");
    println!(" -H, --require-handler     match only if signal handler is present");
    println!(" -q, --queue <value>       integer value to be sent with the signal");
    println!(" -e, --echo                display what is killed");
    println!(" -c, --count               count of matching processes");
    println!(" -f, --full                use full process name to match");
    println!(" -g, --pgroup <PGID,...>   match listed process group IDs");
    println!(" -G, --group <GID,...>     match real group IDs");
    println!(" -i, --ignore-case         match case insensitively");
    println!(" -n, --newest              select most recently started");
    println!(" -o, --oldest              select least recently started");
    println!(" -O, --older <seconds>     select where older than seconds");
    println!(" -P, --parent <PPID,...>   match only child processes of the given parent");
    println!(" -s, --session <SID,...>   match session IDs");
    println!("     --signal <sig>        signal to send (either number or name)");
    println!(" -t, --terminal <tty,...>  match by controlling terminal");
    println!(" -u, --euid <ID,...>       match by effective IDs");
    println!(" -U, --uid <ID,...>        match by real IDs");
    println!(" -x, --exact               match exactly with the command name");
    println!(" -F, --pidfile <file>      read PIDs from file");
    println!(" -L, --logpidfile          fail if PID file is not locked");
    println!(" -r, --runstates <state>   match runstates [D,S,Z,...]");
    println!(" -A, --ignore-ancestors    exclude our ancestors from results");
    println!(" --cgroup <grp,...>        match by cgroup v2 names");
    println!(" --ns <PID>                match the processes that belong to the same");
    println!("                           namespace as <pid>");
    println!(" --nslist <ns,...>         list which namespaces will be considered for");
    println!("                           the --ns option.");
    println!("                           Available namespaces: ipc, mnt, net, pid, user, uts");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see pgrep(1).");
}

/// 打印版本信息
pub fn print_version() {
    println!("pkill from procps-ng {}", env!("CARGO_PKG_VERSION"));
}
