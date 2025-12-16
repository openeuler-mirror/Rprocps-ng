//! 命令行参数解析

use clap::Parser;

/// display Linux processes
#[derive(Parser, Debug)]
#[command(name = "top", version, about)]
pub struct Cli {
    /// 批处理模式
    #[arg(short = 'b', long = "batch-mode")]
    pub batch: bool,

    /// 切换命令行显示
    #[arg(short = 'c', long = "cmdline-toggle")]
    pub cmdline_toggle: bool,

    /// 刷新间隔（秒）
    #[arg(short = 'd', long = "delay")]
    pub delay: Option<f64>,

    /// 摘要区内存单位 (k,m,g,t,p,e)
    #[arg(short = 'E', long = "scale-summary-mem")]
    pub scale_summary_mem: Option<char>,

    /// 任务区内存单位 (k,m,g,t,p)
    #[arg(short = 'e', long = "scale-task-mem")]
    pub scale_task_mem: Option<char>,

    /// 显示线程
    #[arg(short = 'H', long = "threads-show")]
    pub threads: bool,

    /// 切换空闲进程显示
    #[arg(short = 'i', long = "idle-toggle")]
    pub idle_toggle: bool,

    /// 迭代次数
    #[arg(short = 'n', long = "iterations")]
    pub iterations: Option<u64>,

    /// 列出所有字段名
    #[arg(short = 'O', long = "list-fields")]
    pub list_fields: bool,

    /// 指定排序字段
    #[arg(short = 'o', long = "sort-override")]
    pub sort_field: Option<String>,

    /// 监控指定 PID（逗号分隔）
    #[arg(short = 'p', long = "pid")]
    pub pid: Option<String>,

    /// 切换累计时间模式
    #[arg(short = 'S', long = "accum-time-toggle")]
    pub accum_time_toggle: bool,

    /// 安全模式
    #[arg(short = 's', long = "secure-mode")]
    pub secure_mode: bool,

    /// 按任意 UID 过滤用户
    #[arg(short = 'U', long = "filter-any-user")]
    pub filter_any_user: Option<String>,

    /// 按有效 UID 过滤用户
    #[arg(short = 'u', long = "filter-only-euser")]
    pub filter_euser: Option<String>,

    /// 输出宽度
    #[arg(short = 'w', long = "width")]
    pub width: Option<u16>,

    /// 切换单/多 CPU 显示
    #[arg(short = '1', long = "single-cpu-toggle")]
    pub single_cpu_toggle: bool,

    /// 按内存排序
    #[arg(short = 'M', long = "sort-by-mem")]
    pub sort_by_mem: bool,
}

/// 解析命令行参数
pub fn parse() -> Cli {
    Cli::parse()
}
