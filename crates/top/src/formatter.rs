//! 输出格式化模块
//!
//! 负责将系统摘要和进程信息格式化为与 procps-ng top 兼容的输出格式。
//!
//! # 输出格式
//!
//! ## 系统摘要区域
//! ```text
//! top - 15:32:52 up  2:33,  1 user,  load average: 1.27, 0.87, 0.67
//! Tasks: 127 total,   1 running, 126 sleeping,   0 stopped,   0 zombie
//! %Cpu(s):  9.1 us,  4.5 sy,  0.0 ni, 81.8 id,  4.5 wa,  0.0 hi,  0.0 si,  0.0 st
//! MiB Mem :   6787.9 total,    224.8 free,   2768.4 used,   3992.4 buff/cache
//! MiB Swap:   3036.0 total,   3035.7 free,      0.2 used.   4019.5 avail Mem
//! ```
//!
//! ## 进程列表区域
//! ```text
//!     PID USER      PR  NI    VIRT    RES    SHR S  %CPU  %MEM     TIME+ COMMAND
//!   19339 dev       20   0   11.1g 199860  67388 S   9.1   2.9   1:42.63 node
//! ```

use crate::types::{MemoryScale, ProcessInfo, SystemSummary};
use crate::config::Config;
use std::time::Duration;

/// Top 输出格式化器
///
/// 负责将系统摘要和进程信息格式化为与 procps-ng top 兼容的输出格式。
pub struct TopFormatter {
    /// 输出宽度
    pub width: u16,
    /// 摘要区内存单位
    pub summary_mem_scale: MemoryScale,
    /// 任务区内存单位
    pub task_mem_scale: MemoryScale,
    /// 是否交互模式
    pub interactive: bool,
}

impl TopFormatter {
    /// 创建新的格式化器
    ///
    /// # 参数
    /// - `width`: 输出宽度
    /// - `summary_scale`: 摘要区内存单位
    /// - `task_scale`: 任务区内存单位
    pub fn new(width: u16, summary_scale: MemoryScale, task_scale: MemoryScale, interactive: bool) -> Self {
        Self {
            width,
            summary_mem_scale: summary_scale,
            task_mem_scale: task_scale,
            interactive,
        }
    }

    /// 格式化运行时间行
    ///
    /// 格式: "top - HH:MM:SS up X days, HH:MM, N user(s), load average: X.XX, X.XX, X.XX"
    pub fn format_uptime_line(&self, summary: &SystemSummary) -> String {
        let uptime_str = format_uptime_compact(summary.uptime);
        let users_str = format_users(summary.users);
        let (load1, load5, load15) = summary.load_average;

        if self.interactive {
            format!(
                "top - {} {}, {} user{},  load average: {:.2}, {:.2}, {:.2}",
                summary.current_time,
                uptime_str,
                summary.users,
                if summary.users == 1 { "" } else { "s" },
                load1,
                load5,
                load15
            )
        } else {
            format!(
                "top - {} {}, {}, load average: {:.2}, {:.2}, {:.2}",
                summary.current_time, uptime_str, users_str, load1, load5, load15
            )
        }
    }

    /// 格式化任务统计行
    ///
    /// 格式: "Tasks: N total, N running, N sleeping, N stopped, N zombie"
    pub fn format_tasks_line(&self, summary: &SystemSummary, config: &Config) -> String {
        let tasks = &summary.tasks;
        let label = if config.show_threads {
            "Threads:"
        } else {
            "Tasks:"
        };

        if self.interactive {
            format!(
                "{} \x1b[1m{:>3}\x1b[m total, \x1b[1m{:>3}\x1b[m running, \x1b[1m{:>3}\x1b[m sleeping, \x1b[1m{:>3}\x1b[m stopped, \x1b[1m{:>3}\x1b[m zombie",
                label, tasks.total, tasks.running, tasks.sleeping, tasks.stopped, tasks.zombie
            )
        } else {
            format!(
                "{} {:>3} total, {:>3} running, {:>3} sleeping, {:>3} stopped, {:>3} zombie",
                label, tasks.total, tasks.running, tasks.sleeping, tasks.stopped, tasks.zombie
            )
        }
    }

    /// 格式化 CPU 统计行
    ///
    /// 格式: "%Cpu(s): X.X us, X.X sy, X.X ni, X.X id, X.X wa, X.X hi, X.X si, X.X st"
    pub fn format_cpu_line(&self, summary: &SystemSummary) -> String {
        let cpu = &summary.cpu;
        if self.interactive {
            format!(
                "%Cpu(s): \x1b[1m{:>4.1}\x1b[m us, \x1b[1m{:>4.1}\x1b[m sy, \x1b[1m{:>4.1}\x1b[m ni, \x1b[1m{:>4.1}\x1b[m id, \x1b[1m{:>4.1}\x1b[m wa, \x1b[1m{:>4.1}\x1b[m hi, \x1b[1m{:>4.1}\x1b[m si, \x1b[1m{:>4.1}\x1b[m st",
                cpu.us, cpu.sy, cpu.ni, cpu.id, cpu.wa, cpu.hi, cpu.si, cpu.st
            )
        } else {
            format!(
                "%Cpu(s): {:>4.1} us, {:>4.1} sy, {:>4.1} ni, {:>4.1} id, {:>4.1} wa, {:>4.1} hi, {:>4.1} si, {:>4.1} st",
                cpu.us, cpu.sy, cpu.ni, cpu.id, cpu.wa, cpu.hi, cpu.si, cpu.st
            )
        }
    }

    /// 格式化内存统计行
    ///
    /// 格式: "MiB Mem : XXXX.X total, XXXX.X free, XXXX.X used, XXXX.X buff/cache"
    pub fn format_memory_line(&self, summary: &SystemSummary) -> String {
        let mem = &summary.memory;
        let (unit_name, divisor) = get_memory_unit_info(self.summary_mem_scale);

        let total = mem.total as f64 / divisor;
        let free = mem.free as f64 / divisor;
        let used = mem.used as f64 / divisor;
        let buff_cache = mem.buff_cache as f64 / divisor;

        if self.interactive {
            format!(
                "{:>3} Mem : \x1b[1m{:>8.1}\x1b[m total, \x1b[1m{:>8.1}\x1b[m free, \x1b[1m{:>8.1}\x1b[m used, \x1b[1m{:>8.1}\x1b[m buff/cache     ",
                unit_name, total, free, used, buff_cache
            )
        } else {
            format!(
                "{:>3} Mem : {:>8.1} total, {:>8.1} free, {:>8.1} used, {:>8.1} buff/cache     ",
                unit_name, total, free, used, buff_cache
            )
        }
    }

    /// 格式化交换空间统计行
    ///
    /// 格式: "MiB Swap: XXXX.X total, XXXX.X free, XXXX.X used. XXXX.X avail Mem"
    pub fn format_swap_line(&self, summary: &SystemSummary) -> String {
        let swap = &summary.swap;
        let (unit_name, divisor) = get_memory_unit_info(self.summary_mem_scale);

        let total = swap.total as f64 / divisor;
        let free = swap.free as f64 / divisor;
        let used = swap.used as f64 / divisor;
        let avail_mem = swap.avail_mem as f64 / divisor;

        if self.interactive {
            format!(
                "{:>3} Swap: \x1b[1m{:>8.1}\x1b[m total, \x1b[1m{:>8.1}\x1b[m free, \x1b[1m{:>8.1}\x1b[m used. \x1b[1m{:>8.1}\x1b[m avail Mem ",
                unit_name, total, free, used, avail_mem
            )
        } else {
            format!(
                "{:>3} Swap: {:>8.1} total, {:>8.1} free, {:>8.1} used. {:>8.1} avail Mem ",
                unit_name, total, free, used, avail_mem
            )
        }
    }

    /// 格式化系统摘要（所有行）
    ///
    /// 返回包含所有摘要行的向量
    pub fn format_summary(&self, summary: &SystemSummary, config: &Config) -> Vec<String> {
        vec![
            self.format_uptime_line(summary),
            self.format_tasks_line(summary, config),
            self.format_cpu_line(summary),
            self.format_memory_line(summary),
            self.format_swap_line(summary),
        ]
    }

    /// 格式化进程列表标题
    ///
    /// 格式: "    PID USER      PR  NI    VIRT    RES    SHR S  %CPU  %MEM     TIME+ COMMAND"
    pub fn format_header(&self, show_container_id: bool, show_pod_name: bool, show_namespace: bool) -> String {
        let mut header = format!(
            "{:>7} {:<8} {:>3} {:>3} {:>7} {:>6} {:>6} {} {:>5} {:>5} {:>9}",
            "PID",
            "USER",
            "PR",
            "NI",
            "VIRT",
            "RES",
            "SHR",
            "S",
            "%CPU",
            "%MEM",
            "TIME+"
        );

        if show_container_id {
            header.push_str(&format!(" {:>12}", "CTID"));
        }

        if show_pod_name {
            header.push_str(&format!(" {:<20}", "POD"));
        }

        if show_namespace {
            header.push_str(&format!(" {:<15}", "NAMESPACE"));
        }

        header.push_str(&format!(" {}", "COMMAND"));
        
        // 补充空格直到充满整行宽度，以确保反白背景覆盖整行
        let visible_len = header.chars().count();
        if (self.width as usize) > visible_len {
            header.push_str(&" ".repeat(self.width as usize - visible_len));
        }

        header
    }

    /// 获取命令可用宽度并格式化命令字符串
    pub fn format_command(&self, process: &ProcessInfo, show_cmdline: bool, show_container_id: bool, show_pod_name: bool, show_namespace: bool) -> String {
        // 命令显示
        let command = if show_cmdline && !process.cmdline.is_empty() {
            process.cmdline.join(" ")
        } else {
            process.command.clone()
        };

        // 计算命令可用宽度
        let mut fixed_width =
            7 + 1 + 8 + 1 + 3 + 1 + 3 + 1 + 7 + 1 + 6 + 1 + 6 + 1 + 1 + 1 + 5 + 1 + 5 + 1 + 9 + 1;

        // 添加容器列宽度
        if show_container_id {
            fixed_width += 12 + 1; // CTID 列宽度 + 空格
        }
        if show_pod_name {
            fixed_width += 20 + 1; // POD 列宽度 + 空格
        }
        if show_namespace {
            fixed_width += 15 + 1; // NAMESPACE 列宽度 + 空格
        }

        let cmd_width = if self.width as usize > fixed_width {
            self.width as usize - fixed_width
        } else {
            20
        };

        // 截断命令
        if command.len() > cmd_width {
            command[..cmd_width].to_string()
        } else {
            command
        }
    }

    /// 格式化进程行
    ///
    /// # 参数
    /// - `process`: 进程信息
    /// - `show_cmdline`: 是否显示完整命令行
    /// - `show_container_id`: 是否显示容器 ID 列
    /// - `show_pod_name`: 是否显示 Pod 名称列
    /// - `show_namespace`: 是否显示 Namespace 列
    /// - `buffer`: 输出缓冲区
    pub fn format_process(&self, process: &ProcessInfo, show_cmdline: bool, show_container_id: bool, show_pod_name: bool, show_namespace: bool, buffer: &mut String) {
        let is_running = process.state == 'R';
        if self.interactive && is_running {
            buffer.push_str("\x1b[1m");
        }
        use std::fmt::Write;

        let virt = format_memory_value(process.virt, self.task_mem_scale, 7);
        let res = format_memory_value(process.res, self.task_mem_scale, 6);
        let shr = format_memory_value(process.shr, self.task_mem_scale, 6);
        let time = format_time(process.time);

        // 用户名截断到 8 字符
        let user = if process.user.len() > 8 {
            format!("{}+", &process.user[..7])
        } else {
            process.user.clone()
        };

        let command = self.format_command(process, show_cmdline, show_container_id, show_pod_name, show_namespace);

        let _ = write!(
            buffer,
            "{:>7} {:<8} {:>3} {:>3} {:>7} {:>6} {:>6} {} {:>5.1} {:>5.1} {:>9}",
            process.pid,
            user,
            format_priority(process.priority),
            process.nice,
            virt,
            res,
            shr,
            process.state,
            process.cpu_percent,
            process.mem_percent,
            time
        );

        // 添加容器列
        if show_container_id {
            let ctid = process.container_id.as_deref().unwrap_or("-");
            let _ = write!(buffer, " {:>12}", ctid);
        }

        if show_pod_name {
            let pod = process.pod_name.as_deref().unwrap_or("-");
            let pod_display = if pod.len() > 20 {
                format!("{}+", &pod[..19])
            } else {
                pod.to_string()
            };
            let _ = write!(buffer, " {:<20}", pod_display);
        }

        if show_namespace {
            let ns = process.namespace.as_deref().unwrap_or("-");
            let ns_display = if ns.len() > 15 {
                format!("{}+", &ns[..14])
            } else {
                ns.to_string()
            };
            let _ = write!(buffer, " {:<15}", ns_display);
        }

        let _ = write!(buffer, " {}", command);

        if self.interactive && is_running {
            buffer.push_str("\x1b[m");
        }
    }

    /// 格式化帮助屏幕
    pub fn format_help(&self) -> Vec<String> {
        vec![
            "Help for Interactive Commands - procps-ng version".to_string(),
            "".to_string(),
            "  q        Quit".to_string(),
            "  k        Kill a process".to_string(),
            "  r        Renice a process".to_string(),
            "  Space    Refresh display".to_string(),
            "  d or s   Change delay interval".to_string(),
            "  P        Sort by CPU usage".to_string(),
            "  M        Sort by memory usage".to_string(),
            "  T        Sort by time".to_string(),
            "  N        Sort by PID".to_string(),
            "  c        Toggle command line/name".to_string(),
            "  u        Filter by user".to_string(),
            "  h or ?   Show this help".to_string(),
            "".to_string(),
            "Press any key to continue...".to_string(),
        ]
    }

    /// 更新宽度
    pub fn set_width(&mut self, width: u16) {
        self.width = width;
    }

    /// 获取当前宽度
    pub fn width(&self) -> u16 {
        self.width
    }
}

// ==================== 辅助函数 ====================

/// 格式化运行时间为紧凑格式
///
/// # 示例
/// - "up 2 days, 3:45"
/// - "up 1:23"
/// - "up 5 min"
fn format_uptime_compact(uptime: Duration) -> String {
    let secs = uptime.as_secs();
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hours = rem / 3_600;
    let minutes = (rem % 3_600) / 60;

    if days > 0 {
        let day_text = if days == 1 { "day" } else { "days" };
        format!("up {:>2} {}, {:>2}:{:02}", days, day_text, hours, minutes)
    } else if hours > 0 {
        format!("up {:>2}:{:02}", hours, minutes)
    } else {
        format!("up {:>2} min", minutes)
    }
}

/// 格式化用户数
fn format_users(count: u32) -> String {
    if count == 1 {
        "1 user".to_string()
    } else {
        format!("{} users", count)
    }
}

/// 获取内存单位信息
///
/// 返回 (单位名称, 除数)
fn get_memory_unit_info(scale: MemoryScale) -> (&'static str, f64) {
    match scale {
        MemoryScale::Kibibytes => ("KiB", 1.0),
        MemoryScale::Mebibytes => ("MiB", 1024.0),
        MemoryScale::Gibibytes => ("GiB", 1024.0 * 1024.0),
        MemoryScale::Tebibytes => ("TiB", 1024.0 * 1024.0 * 1024.0),
        MemoryScale::Pebibytes => ("PiB", 1024.0 * 1024.0 * 1024.0 * 1024.0),
        MemoryScale::Exbibytes => ("EiB", 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0),
    }
}

/// 格式化内存值（用于进程列表）
///
/// 根据值大小自动选择合适的单位显示
fn format_memory_value(kib: u64, scale: MemoryScale, width: usize) -> String {
    let divisor = scale.divisor();
    let value = kib / divisor;

    // 根据任务区内存单位格式化
    match scale {
        MemoryScale::Kibibytes => {
            // KiB 模式：如果能在指定宽度内显示，直接显示数字
            let kib_str = kib.to_string();
            if kib_str.len() <= width {
                return kib_str;
            }

            // 如果超出宽度，则进行缩放
            let units = ['m', 'g', 't', 'p', 'e'];
            let mut val = kib as f64;
            let mut unit_idx = 0;

            while val >= 1000.0 && unit_idx < units.len() {
                val /= 1024.0;
                unit_idx += 1;
            }

            let unit = units.get(unit_idx.saturating_sub(1)).unwrap_or(&'e');
            
            // 根据原生 top 的习惯：< 100 的数值保留 1 位小数，>= 100 的数值取整
            let formatted = if val < 100.0 {
                format!("{:.1}{}", val, unit)
            } else {
                format!("{:.0}{}", val, unit)
            };

            // 如果仍然超宽（极其罕见），强制转为整数
            if formatted.len() > width {
                format!("{:.0}{}", val, unit)
            } else {
                formatted
            }
        }
        _ => {
            // 其他单位：直接显示转换后的值
            format!("{}", value)
        }
    }
}

/// 格式化优先级
fn format_priority(priority: i32) -> String {
    if priority == -100 {
        "rt".to_string()
    } else {
        format!("{}", priority)
    }
}

/// 格式化时间
///
/// 格式: "MM:SS.ss" 或 "HH:MM:SS" 或 "D+HH:MM"
fn format_time(duration: Duration) -> String {
    let total_secs = duration.as_secs();
    let centisecs = duration.subsec_millis() / 10;

    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;

    if hours >= 24 {
        let days = hours / 24;
        let hours = hours % 24;
        format!("{}+{:02}:{:02}", days, hours, minutes)
    } else if hours > 0 {
        format!("{:>3}:{:02}:{:02}", hours, minutes, seconds)
    } else {
        format!("{:>3}:{:02}.{:02}", minutes, seconds, centisecs)
    }
}

/// 将 KiB 转换为指定单位
pub fn convert_memory(kib: u64, scale: MemoryScale) -> f64 {
    kib as f64 / scale.divisor() as f64
}

/// 格式化内存值为字符串（带单位后缀）
pub fn format_memory_with_suffix(kib: u64, scale: MemoryScale) -> String {
    let value = convert_memory(kib, scale);
    let suffix = match scale {
        MemoryScale::Kibibytes => "K",
        MemoryScale::Mebibytes => "M",
        MemoryScale::Gibibytes => "G",
        MemoryScale::Tebibytes => "T",
        MemoryScale::Pebibytes => "P",
        MemoryScale::Exbibytes => "E",
    };

    if value >= 1000.0 {
        format!("{:.0}{}", value, suffix)
    } else if value >= 100.0 {
        format!("{:.1}{}", value, suffix)
    } else if value >= 10.0 {
        format!("{:.2}{}", value, suffix)
    } else {
        format!("{:.3}{}", value, suffix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CpuStats, MemoryStats, SwapStats, TaskStats};

    // ==================== 辅助函数 ====================

    fn create_test_summary() -> SystemSummary {
        SystemSummary {
            current_time: "15:32:52".to_string(),
            uptime: Duration::from_secs(2 * 3600 + 33 * 60), // 2:33
            users: 1,
            load_average: (1.27, 0.87, 0.67),
            tasks: TaskStats {
                total: 127,
                running: 1,
                sleeping: 126,
                stopped: 0,
                zombie: 0,
            },
            cpu: CpuStats {
                us: 9.1,
                sy: 4.5,
                ni: 0.0,
                id: 81.8,
                wa: 4.5,
                hi: 0.0,
                si: 0.0,
                st: 0.0,
            },
            memory: MemoryStats {
                total: 6787 * 1024,      // 6787 MiB in KiB
                free: 224 * 1024,        // 224 MiB
                used: 2768 * 1024,       // 2768 MiB
                buff_cache: 3992 * 1024, // 3992 MiB
            },
            swap: SwapStats {
                total: 3036 * 1024,     // 3036 MiB
                free: 3035 * 1024,      // 3035 MiB
                used: 1 * 1024,         // 1 MiB
                avail_mem: 4019 * 1024, // 4019 MiB
            },
        }
    }

    fn create_test_process() -> ProcessInfo {
        ProcessInfo {
            pid: 19339,
            user: "dev".to_string(),
            priority: 20,
            nice: 0,
            virt: 11 * 1024 * 1024, // 11 GiB in KiB
            res: 199860,            // ~195 MiB
            shr: 67388,             // ~65 MiB
            state: 'S',
            cpu_percent: 9.1,
            mem_percent: 2.9,
            time: Duration::from_secs(102) + Duration::from_millis(630), // 1:42.63
            command: "node".to_string(),
            cmdline: vec!["node".to_string(), "server.js".to_string()],
            container_id: None,
            pod_name: None,
            namespace: None,
        }
    }

    // ==================== TopFormatter 测试 ====================

    #[test]
    fn test_formatter_new() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        assert_eq!(formatter.width(), 80);
    }

    #[test]
    fn test_formatter_set_width() {
        let mut formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        formatter.set_width(120);
        assert_eq!(formatter.width(), 120);
    }

    // ==================== format_uptime_line 测试 ====================

    #[test]
    fn test_format_uptime_line_basic() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let line = formatter.format_uptime_line(&summary);

        assert!(line.starts_with("top - 15:32:52"));
        assert!(line.contains("up"));
        assert!(line.contains("1 user"));
        assert!(line.contains("load average:"));
        assert!(line.contains("1.27"));
        assert!(line.contains("0.87"));
        assert!(line.contains("0.67"));
    }

    #[test]
    fn test_format_uptime_line_multiple_users() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let mut summary = create_test_summary();
        summary.users = 5;
        let line = formatter.format_uptime_line(&summary);

        assert!(line.contains("5 users"));
    }

    // ==================== format_tasks_line 测试 ====================

    #[test]
    fn test_format_tasks_line_basic() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let config = crate::config::Config::default();
        let line = formatter.format_tasks_line(&summary, &config);

        assert!(line.starts_with("Tasks:"));
        assert!(line.contains("127 total"));
        assert!(line.contains("1 running"));
        assert!(line.contains("126 sleeping"));
        assert!(line.contains("0 stopped"));
        assert!(line.contains("0 zombie"));
    }

    #[test]
    fn test_format_tasks_line_with_zombies() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let mut summary = create_test_summary();
        summary.tasks.zombie = 3;
        let config = crate::config::Config::default();
        let line = formatter.format_tasks_line(&summary, &config);

        assert!(line.contains("3 zombie"));
    }

    // ==================== format_cpu_line 测试 ====================

    #[test]
    fn test_format_cpu_line_basic() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let line = formatter.format_cpu_line(&summary);

        assert!(line.starts_with("%Cpu(s):"));
        assert!(line.contains("us"));
        assert!(line.contains("sy"));
        assert!(line.contains("ni"));
        assert!(line.contains("id"));
        assert!(line.contains("wa"));
        assert!(line.contains("hi"));
        assert!(line.contains("si"));
        assert!(line.contains("st"));
    }

    #[test]
    fn test_format_cpu_line_values() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let line = formatter.format_cpu_line(&summary);

        assert!(line.contains("9.1 us"));
        assert!(line.contains("4.5 sy"));
        assert!(line.contains("81.8 id"));
    }

    // ==================== format_memory_line 测试 ====================

    #[test]
    fn test_format_memory_line_mib() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let line = formatter.format_memory_line(&summary);

        assert!(line.starts_with("MiB Mem"));
        assert!(line.contains("total"));
        assert!(line.contains("free"));
        assert!(line.contains("used"));
        assert!(line.contains("buff/cache"));
    }

    #[test]
    fn test_format_memory_line_gib() {
        let formatter = TopFormatter::new(80, MemoryScale::Gibibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let line = formatter.format_memory_line(&summary);

        assert!(line.starts_with("GiB Mem"));
    }

    #[test]
    fn test_format_memory_line_kib() {
        let formatter = TopFormatter::new(80, MemoryScale::Kibibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let line = formatter.format_memory_line(&summary);

        assert!(line.starts_with("KiB Mem"));
    }

    // ==================== format_swap_line 测试 ====================

    #[test]
    fn test_format_swap_line_basic() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let line = formatter.format_swap_line(&summary);

        assert!(line.starts_with("MiB Swap"));
        assert!(line.contains("total"));
        assert!(line.contains("free"));
        assert!(line.contains("used"));
        assert!(line.contains("avail Mem"));
    }

    // ==================== format_summary 测试 ====================

    #[test]
    fn test_format_summary_returns_five_lines() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let config = Config::default();
        let lines = formatter.format_summary(&summary, &config);

        assert_eq!(lines.len(), 5);
    }

    #[test]
    fn test_format_summary_line_order() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let summary = create_test_summary();
        let config = Config::default();
        let lines = formatter.format_summary(&summary, &config);

        assert!(lines[0].starts_with("top -"));
        assert!(lines[1].starts_with("Tasks:"));
        assert!(lines[2].starts_with("%Cpu(s):"));
        assert!(lines[3].contains("Mem"));
        assert!(lines[4].contains("Swap"));
    }

    // ==================== format_header 测试 ====================

    #[test]
    fn test_format_header_contains_all_columns() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let header = formatter.format_header(false, false, false);

        assert!(header.contains("PID"));
        assert!(header.contains("USER"));
        assert!(header.contains("PR"));
        assert!(header.contains("NI"));
        assert!(header.contains("VIRT"));
        assert!(header.contains("RES"));
        assert!(header.contains("SHR"));
        assert!(header.contains("S"));
        assert!(header.contains("%CPU"));
        assert!(header.contains("%MEM"));
        assert!(header.contains("TIME+"));
        assert!(header.contains("COMMAND"));
    }

    // ==================== format_process 测试 ====================

    #[test]
    fn test_format_process_basic() {
        let formatter = TopFormatter::new(120, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let process = create_test_process();
        let mut line = String::new();
        formatter.format_process(&process, false, false, false, false, &mut line);

        assert!(line.contains("19339"));
        assert!(line.contains("dev"));
        assert!(line.contains("20"));
        assert!(line.contains("S"));
        assert!(line.contains("9.1"));
        assert!(line.contains("2.9"));
        assert!(line.contains("node"));
    }

    #[test]
    fn test_format_process_with_cmdline() {
        let formatter = TopFormatter::new(120, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let process = create_test_process();
        let mut line = String::new();
        formatter.format_process(&process, true, false, false, false, &mut line);

        assert!(line.contains("node server.js"));
    }

    #[test]
    fn test_format_process_without_cmdline() {
        let formatter = TopFormatter::new(120, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let process = create_test_process();
        let mut line = String::new();
        formatter.format_process(&process, false, false, false, false, &mut line);

        assert!(line.contains("node"));
        assert!(!line.contains("server.js"));
    }

    #[test]
    fn test_format_process_long_username() {
        let formatter = TopFormatter::new(120, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let mut process = create_test_process();
        process.user = "verylongusername".to_string();
        let mut line = String::new();
        formatter.format_process(&process, false, false, false, false, &mut line);

        // 用户名应该被截断到 8 字符
        assert!(line.contains("verylon+"));
        assert!(!line.contains("verylongu"));
    }

    // ==================== format_help 测试 ====================

    #[test]
    fn test_format_help_not_empty() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let help = formatter.format_help();

        assert!(!help.is_empty());
    }

    #[test]
    fn test_format_help_contains_quit() {
        let formatter = TopFormatter::new(80, MemoryScale::Mebibytes, MemoryScale::Kibibytes, false);
        let help = formatter.format_help();
        let help_text = help.join("\n");

        assert!(help_text.contains("Quit"));
    }

    // ==================== format_uptime_compact 测试 ====================

    #[test]
    fn test_format_uptime_compact_zero() {
        let result = format_uptime_compact(Duration::ZERO);
        assert_eq!(result, "up  0 min");
    }

    #[test]
    fn test_format_uptime_compact_minutes() {
        let result = format_uptime_compact(Duration::from_secs(300));
        assert_eq!(result, "up  5 min");
    }

    #[test]
    fn test_format_uptime_compact_hours() {
        let result = format_uptime_compact(Duration::from_secs(7200));
        assert_eq!(result, "up  2:00");
    }

    #[test]
    fn test_format_uptime_compact_hours_minutes() {
        let result = format_uptime_compact(Duration::from_secs(7380));
        assert_eq!(result, "up  2:03");
    }

    #[test]
    fn test_format_uptime_compact_one_day() {
        let result = format_uptime_compact(Duration::from_secs(86400));
        assert!(result.contains("1 day"));
    }

    #[test]
    fn test_format_uptime_compact_days() {
        let result = format_uptime_compact(Duration::from_secs(172800));
        assert!(result.contains("2 days"));
    }

    // ==================== format_users 测试 ====================

    #[test]
    fn test_format_users_zero() {
        let result = format_users(0);
        assert_eq!(result, "0 users");
    }

    #[test]
    fn test_format_users_one() {
        let result = format_users(1);
        assert_eq!(result, "1 user");
    }

    #[test]
    fn test_format_users_many() {
        let result = format_users(100);
        assert_eq!(result, "100 users");
    }

    // ==================== format_time 测试 ====================

    #[test]
    fn test_format_time_zero() {
        let result = format_time(Duration::ZERO);
        assert_eq!(result, "  0:00.00");
    }

    #[test]
    fn test_format_time_seconds() {
        let result = format_time(Duration::from_secs(45));
        assert_eq!(result, "  0:45.00");
    }

    #[test]
    fn test_format_time_minutes_seconds() {
        let result = format_time(Duration::from_secs(102) + Duration::from_millis(630));
        assert_eq!(result, "  1:42.63");
    }

    #[test]
    fn test_format_time_hours() {
        let result = format_time(Duration::from_secs(3661));
        assert_eq!(result, "  1:01:01");
    }

    #[test]
    fn test_format_time_days() {
        let result = format_time(Duration::from_secs(90061)); // 1 day + 1 hour + 1 minute + 1 second
        assert!(result.contains("+"));
    }

    // ==================== format_priority 测试 ====================

    #[test]
    fn test_format_priority_normal() {
        let result = format_priority(20);
        assert_eq!(result, "20");
    }

    #[test]
    fn test_format_priority_realtime() {
        let result = format_priority(-100);
        assert_eq!(result, "rt");
    }

    #[test]
    fn test_format_priority_negative() {
        let result = format_priority(-5);
        assert_eq!(result, "-5");
    }

    // ==================== format_memory_value 测试 ====================

    #[test]
    fn test_format_memory_value_small() {
        let result = format_memory_value(512, MemoryScale::Kibibytes, 6);
        assert_eq!(result, "512");
    }

    #[test]
    fn test_format_memory_value_mib() {
        let result = format_memory_value(2048 * 1024, MemoryScale::Kibibytes, 6);
        assert!(result.contains("g") || result.contains("m"));
    }

    #[test]
    fn test_format_memory_value_gib() {
        let result = format_memory_value(2 * 1024 * 1024, MemoryScale::Kibibytes, 6);
        assert!(result.contains("g"));
    }

    // ==================== get_memory_unit_info 测试 ====================

    #[test]
    fn test_get_memory_unit_info_kib() {
        let (name, divisor) = get_memory_unit_info(MemoryScale::Kibibytes);
        assert_eq!(name, "KiB");
        assert_eq!(divisor, 1.0);
    }

    #[test]
    fn test_get_memory_unit_info_mib() {
        let (name, divisor) = get_memory_unit_info(MemoryScale::Mebibytes);
        assert_eq!(name, "MiB");
        assert_eq!(divisor, 1024.0);
    }

    #[test]
    fn test_get_memory_unit_info_gib() {
        let (name, divisor) = get_memory_unit_info(MemoryScale::Gibibytes);
        assert_eq!(name, "GiB");
        assert_eq!(divisor, 1024.0 * 1024.0);
    }

    // ==================== convert_memory 测试 ====================

    #[test]
    fn test_convert_memory_kib_to_kib() {
        let result = convert_memory(1024, MemoryScale::Kibibytes);
        assert_eq!(result, 1024.0);
    }

    #[test]
    fn test_convert_memory_kib_to_mib() {
        let result = convert_memory(1024, MemoryScale::Mebibytes);
        assert_eq!(result, 1.0);
    }

    #[test]
    fn test_convert_memory_kib_to_gib() {
        let result = convert_memory(1024 * 1024, MemoryScale::Gibibytes);
        assert_eq!(result, 1.0);
    }

    // ==================== format_memory_with_suffix 测试 ====================

    #[test]
    fn test_format_memory_with_suffix_kib() {
        let result = format_memory_with_suffix(1024, MemoryScale::Kibibytes);
        assert!(result.ends_with("K"));
    }

    #[test]
    fn test_format_memory_with_suffix_mib() {
        let result = format_memory_with_suffix(1024, MemoryScale::Mebibytes);
        assert!(result.ends_with("M"));
    }
}
