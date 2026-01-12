//! 输出格式化模块
//!
//! 本模块负责将进程信息格式化为输出字符串。

use crate::config::{FormatConfig, FormatStyle, OutputConfig};
use crate::error::{PsError, Result};
use crate::types::{Alignment, FormatSpecifier, ProcessInfo};

/// 进程格式化器
pub struct Formatter {
    columns: Vec<Column>,
    output_config: OutputConfig,
    format_config: FormatConfig,
}

/// 列定义
#[derive(Debug, Clone)]
pub struct Column {
    /// 格式说明符
    pub specifier: FormatSpecifier,
    /// 表头名称
    pub header: String,
    /// 列宽度
    pub width: usize,
    /// 对齐方式
    pub align: Alignment,
    /// 自定义表头（如果有）
    pub custom_header: Option<String>,
}

impl Column {
    /// 从格式说明符创建列
    pub fn from_specifier(specifier: FormatSpecifier) -> Self {
        Self {
            specifier,
            header: specifier.header().to_string(),
            width: specifier.default_width(),
            align: if specifier.is_right_aligned() {
                Alignment::Right
            } else {
                Alignment::Left
            },
            custom_header: None,
        }
    }

    /// 设置自定义表头
    pub fn with_header(mut self, header: String) -> Self {
        self.custom_header = Some(header);
        self
    }

    /// 获取显示的表头
    pub fn display_header(&self) -> &str {
        self.custom_header.as_deref().unwrap_or(&self.header)
    }
}

impl Formatter {
    /// 创建新的格式化器
    pub fn new(format_config: FormatConfig, output_config: OutputConfig) -> Result<Self> {
        let columns = Self::build_columns(&format_config)?;

        Ok(Self {
            columns,
            output_config,
            format_config,
        })
    }

    /// 构建列定义
    fn build_columns(config: &FormatConfig) -> Result<Vec<Column>> {
        if config.style == FormatStyle::Custom {
            if let Some(ref format_str) = config.custom_format {
                return Self::parse_format_string(format_str);
            }
        }

        let specifiers = config.style.columns();
        Ok(specifiers
            .into_iter()
            .map(Column::from_specifier)
            .collect())
    }

    /// 解析格式字符串
    fn parse_format_string(format_str: &str) -> Result<Vec<Column>> {
        let mut columns = Vec::new();

        for part in format_str.split([',', ' ']) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }

            // 检查是否有自定义表头 (format=header 或 format:header)
            let (spec_str, custom_header) = if let Some(pos) = part.find(['=', ':']) {
                let (spec, header) = part.split_at(pos);
                (spec, Some(header[1..].to_string()))
            } else {
                (part, None)
            };

            let specifier: FormatSpecifier = spec_str
                .parse()
                .map_err(|_| PsError::InvalidFormat(spec_str.to_string()))?;

            let mut column = Column::from_specifier(specifier);
            if let Some(header) = custom_header {
                column = column.with_header(header);
            }

            columns.push(column);
        }

        Ok(columns)
    }

    /// 格式化进程列表
    pub fn format(&self, processes: &[ProcessInfo]) -> String {
        let mut output = String::new();

        // 计算实际列宽
        let widths = self.calculate_widths(processes);

        // 输出表头
        if !self.output_config.no_headers {
            output.push_str(&self.format_header(&widths));
            output.push('\n');
        }

        // 输出进程
        for process in processes {
            output.push_str(&self.format_process(process, &widths));
            output.push('\n');
        }

        output
    }

    /// 计算列宽度
    fn calculate_widths(&self, processes: &[ProcessInfo]) -> Vec<usize> {
        let mut widths: Vec<usize> = self
            .columns
            .iter()
            .map(|c| c.display_header().len().max(c.width))
            .collect();

        // 根据数据调整宽度
        for process in processes {
            for (i, column) in self.columns.iter().enumerate() {
                let value = self.format_field(process, &column.specifier);
                widths[i] = widths[i].max(value.len());
            }
        }

        // 最后一列不需要固定宽度
        if let Some(last) = widths.last_mut() {
            if !self.columns.is_empty() {
                let last_spec = &self.columns.last().unwrap().specifier;
                if matches!(last_spec, FormatSpecifier::Args | FormatSpecifier::Comm) {
                    *last = 0;
                }
            }
        }

        widths
    }

    /// 格式化表头
    pub fn format_header(&self, widths: &[usize]) -> String {
        let mut parts = Vec::new();

        for (i, column) in self.columns.iter().enumerate() {
            let header = column.display_header();
            let width = widths.get(i).copied().unwrap_or(column.width);

            if width == 0 {
                parts.push(header.to_string());
            } else {
                let formatted = match column.align {
                    Alignment::Right => format!("{:>width$}", header, width = width),
                    Alignment::Left => format!("{:<width$}", header, width = width),
                };
                parts.push(formatted);
            }
        }

        parts.join(" ")
    }

    /// 格式化单个进程
    pub fn format_process(&self, process: &ProcessInfo, widths: &[usize]) -> String {
        let mut parts = Vec::new();

        for (i, column) in self.columns.iter().enumerate() {
            let value = self.format_field(process, &column.specifier);
            let width = widths.get(i).copied().unwrap_or(column.width);

            if width == 0 {
                parts.push(value);
            } else {
                let formatted = match column.align {
                    Alignment::Right => format!("{:>width$}", value, width = width),
                    Alignment::Left => format!("{:<width$}", value, width = width),
                };
                parts.push(formatted);
            }
        }

        parts.join(" ")
    }

    /// 格式化单个字段
    fn format_field(&self, process: &ProcessInfo, specifier: &FormatSpecifier) -> String {
        match specifier {
            FormatSpecifier::Pid => process.pid.to_string(),
            FormatSpecifier::Ppid => process.ppid.to_string(),
            FormatSpecifier::Pgid => process.pgid.to_string(),
            FormatSpecifier::Sid => process.sid.to_string(),
            FormatSpecifier::Uid | FormatSpecifier::Ruid => process.uid.to_string(),
            FormatSpecifier::Euid => process.euid.to_string(),
            FormatSpecifier::User | FormatSpecifier::Euser | FormatSpecifier::Ruser => {
                if self.format_config.numeric {
                    process.euid.to_string()
                } else {
                    process.user.clone()
                }
            }
            FormatSpecifier::Gid | FormatSpecifier::Rgid => process.gid.to_string(),
            FormatSpecifier::Egid => process.egid.to_string(),
            FormatSpecifier::Group | FormatSpecifier::Egroup | FormatSpecifier::Rgroup => {
                if self.format_config.numeric {
                    process.egid.to_string()
                } else {
                    process.group.clone()
                }
            }
            FormatSpecifier::Tty => process
                .tty_name
                .as_deref()
                .unwrap_or("?")
                .to_string(),
            FormatSpecifier::Stat => self.format_stat(process),
            FormatSpecifier::State => process.state.to_char().to_string(),
            FormatSpecifier::Time => self.format_time(process.cpu_time),
            FormatSpecifier::Etime => self.format_elapsed(process.start_time),
            FormatSpecifier::Stime => self.format_start_time(process.start_time),
            FormatSpecifier::Comm => {
                if self.format_config.true_command {
                    process.comm.clone()
                } else {
                    process.comm.clone()
                }
            }
            FormatSpecifier::Args => {
                let cmd = process.cmdline_string();
                if self.format_config.show_env {
                    // TODO: 添加环境变量
                    cmd
                } else {
                    cmd
                }
            }
            FormatSpecifier::Pcpu => format!("{:.1}", process.cpu_percent),
            FormatSpecifier::Pmem => format!("{:.1}", process.mem_percent),
            FormatSpecifier::Vsz => (process.vsize / 1024).to_string(),
            FormatSpecifier::Rss => (process.rss / 1024).to_string(),
            FormatSpecifier::Sz => (process.vsize / 4096).to_string(),
            FormatSpecifier::Nice => process.nice.to_string(),
            FormatSpecifier::Pri => process.priority.to_string(),
            FormatSpecifier::Nlwp => process.num_threads.to_string(),
            FormatSpecifier::Lwp => process.lwp.map_or("-".to_string(), |l| l.to_string()),
            FormatSpecifier::Wchan => process
                .wchan
                .as_deref()
                .unwrap_or("-")
                .to_string(),
            FormatSpecifier::Flags => format!("{}", process.flags & 0xf),
            FormatSpecifier::C => "0".to_string(), // TODO: 计算 CPU 使用率整数
            FormatSpecifier::Cls => "-".to_string(), // TODO: 调度类
            FormatSpecifier::Psr => process
                .processor
                .map_or("-".to_string(), |p| p.to_string()),
            FormatSpecifier::Addr => "-".to_string(),
        }
    }

    /// 格式化进程状态
    fn format_stat(&self, process: &ProcessInfo) -> String {
        let mut stat = String::new();
        stat.push(process.state.to_char());

        // 添加额外的状态标志
        if process.nice < 0 {
            stat.push('<'); // 高优先级
        } else if process.nice > 0 {
            stat.push('N'); // 低优先级
        }

        if process.is_session_leader() {
            stat.push('s'); // 会话领导者
        }

        if process.num_threads > 1 {
            stat.push('l'); // 多线程
        }

        if !process.has_tty() {
            // 没有控制终端的进程可能在后台
        }

        stat
    }

    /// 格式化 CPU 时间
    fn format_time(&self, ticks: u64) -> String {
        // 假设 HZ = 100
        let total_seconds = ticks / 100;
        let hours = total_seconds / 3600;
        let minutes = (total_seconds % 3600) / 60;
        let seconds = total_seconds % 60;

        if hours > 0 {
            format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
        } else {
            format!("{:02}:{:02}", minutes, seconds)
        }
    }

    /// 格式化运行时间
    fn format_elapsed(&self, _start_time: u64) -> String {
        // TODO: 计算实际运行时间
        "00:00:00".to_string()
    }

    /// 格式化启动时间
    fn format_start_time(&self, _start_time: u64) -> String {
        // TODO: 格式化实际启动时间
        "00:00".to_string()
    }

    /// 格式化进程树
    pub fn format_forest(&self, processes: &[ProcessInfo]) -> String {
        // TODO: 实现进程树格式化
        self.format(processes)
    }
}
