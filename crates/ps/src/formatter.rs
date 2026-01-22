//! 输出格式化模块
//!
//! 本模块负责将进程信息格式化为输出字符串。
//!
//! # 功能
//!
//! - 支持多种预定义格式（默认、完整、长格式、用户导向等）
//! - 支持自定义格式字符串（-o 选项）
//! - 支持进程树格式化（--forest 选项）
//! - 正确处理列对齐（数字右对齐，文本左对齐）
//!
//! # 示例
//!
//! ```rust,no_run
//! use ps::formatter::Formatter;
//! use ps::config::{FormatConfig, OutputConfig};
//!
//! let format_config = FormatConfig::default();
//! let output_config = OutputConfig::default();
//! let formatter = Formatter::new(format_config, output_config).unwrap();
//! ```

use std::collections::HashMap;

use crate::config::{FormatConfig, FormatStyle, OutputConfig};
use crate::error::{PsError, Result};
use crate::types::{Alignment, FormatSpecifier, ProcessInfo};

/// 进程格式化器
///
/// 负责将进程信息格式化为不同的输出格式。
/// 支持预定义格式和自定义格式。
pub struct Formatter {
    /// 列定义列表
    columns: Vec<Column>,
    /// 输出配置
    output_config: OutputConfig,
    /// 格式配置
    format_config: FormatConfig,
    /// 系统启动时间（用于计算运行时间）
    boot_time: u64,
    /// 时钟频率（HZ）
    hz: u64,
}

/// 列定义
///
/// 定义输出中的一列，包括格式说明符、表头、宽度和对齐方式。
#[derive(Debug, Clone)]
pub struct Column {
    /// 格式说明符
    pub specifier: FormatSpecifier,
    /// 表头名称
    pub header: String,
    /// 列宽度（0 表示无限宽度）
    pub width: usize,
    /// 对齐方式
    pub align: Alignment,
    /// 自定义表头（如果有）
    pub custom_header: Option<String>,
    /// 用户指定的宽度（如果有）
    pub user_width: Option<usize>,
}

impl Column {
    /// 从格式说明符创建列
    ///
    /// # 参数
    ///
    /// - `specifier`: 格式说明符
    ///
    /// # 返回值
    ///
    /// 新创建的列定义
    pub fn from_specifier(specifier: FormatSpecifier) -> Self {
        Self {
            specifier,
            header: specifier.header().to_string(),
            width: specifier.default_width(),
            align: specifier.alignment(),
            custom_header: None,
            user_width: None,
        }
    }

    /// 设置自定义表头
    ///
    /// # 参数
    ///
    /// - `header`: 自定义表头名称
    ///
    /// # 返回值
    ///
    /// 修改后的列定义
    pub fn with_header(mut self, header: String) -> Self {
        self.custom_header = Some(header);
        self
    }

    /// 设置列宽度
    ///
    /// # 参数
    ///
    /// - `width`: 列宽度
    ///
    /// # 返回值
    ///
    /// 修改后的列定义
    pub fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    /// 设置用户指定的列宽度
    ///
    /// # 参数
    ///
    /// - `width`: 用户指定的列宽度
    ///
    /// # 返回值
    ///
    /// 修改后的列定义
    pub fn with_user_width(mut self, width: usize) -> Self {
        self.user_width = Some(width);
        self.width = width;
        self
    }

    /// 获取显示的表头
    ///
    /// 如果设置了自定义表头，返回自定义表头；否则返回默认表头。
    pub fn display_header(&self) -> &str {
        self.custom_header.as_deref().unwrap_or(&self.header)
    }

    /// 检查是否是最后一列（命令列）
    ///
    /// 命令列通常不需要固定宽度。
    pub fn is_command_column(&self) -> bool {
        matches!(
            self.specifier,
            FormatSpecifier::Args
                | FormatSpecifier::Comm
                | FormatSpecifier::Cmd
                | FormatSpecifier::CmdFull
        )
    }
}

impl Formatter {
    /// 创建新的格式化器
    ///
    /// # 参数
    ///
    /// - `format_config`: 格式配置
    /// - `output_config`: 输出配置
    ///
    /// # 返回值
    ///
    /// 成功时返回格式化器实例，失败时返回错误
    ///
    /// # 错误
    ///
    /// 如果格式字符串无效，返回 `PsError::InvalidFormat`
    pub fn new(format_config: FormatConfig, output_config: OutputConfig) -> Result<Self> {
        let columns = Self::build_columns(&format_config, &output_config)?;
        let boot_time = Self::get_boot_time();
        let hz = Self::get_hz();

        Ok(Self {
            columns,
            output_config,
            format_config,
            boot_time,
            hz,
        })
    }

    /// 获取系统启动时间
    fn get_boot_time() -> u64 {
        // 从 /proc/stat 读取 btime
        if let Ok(content) = std::fs::read_to_string("/proc/stat") {
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("btime ") {
                    if let Ok(btime) = rest.trim().parse::<u64>() {
                        return btime;
                    }
                }
            }
        }
        0
    }

    /// 获取系统时钟频率
    fn get_hz() -> u64 {
        // 通常 Linux 系统的 HZ 是 100
        // 可以通过 sysconf(_SC_CLK_TCK) 获取，这里简化处理
        100
    }

    /// 构建列定义
    fn build_columns(config: &FormatConfig, _output_config: &OutputConfig) -> Result<Vec<Column>> {
        if config.style == FormatStyle::Custom {
            if let Some(ref format_str) = config.custom_format {
                return Self::parse_format_string(format_str);
            }
        }

        let mut specifiers = config.style.columns();

        // 处理 -S 选项对默认格式的影响
        // -S 选项会修改默认格式：PID TTY TIME CMD -> PID TTY STAT TIME COMMAND
        if config.show_all_tty_format && config.style == FormatStyle::Default {
            // 在 TTY 后插入 STAT 列
            if let Some(tty_pos) = specifiers.iter().position(|s| *s == FormatSpecifier::Tty) {
                specifiers.insert(tty_pos + 1, FormatSpecifier::Stat);
            }
            // 将最后一列 CMD 改为 Args（COMMAND，完整命令）
            if let Some(last) = specifiers.last_mut() {
                if *last == FormatSpecifier::Cmd {
                    *last = FormatSpecifier::Args;
                }
            }
        }

        // 处理 -O 选项（预加载格式）
        // -O 选项在默认格式的 PID 后插入指定的列，并将最后一列改为 COMMAND
        if let Some(ref preload_str) = config.preload_format {
            // 解析预加载的列
            let preload_columns = Self::parse_format_string(preload_str)?;
            let preload_specifiers: Vec<FormatSpecifier> =
                preload_columns.iter().map(|c| c.specifier).collect();

            // 找到 PID 的位置
            if let Some(pid_pos) = specifiers.iter().position(|s| *s == FormatSpecifier::Pid) {
                // 在 PID 后插入预加载的列
                for (i, spec) in preload_specifiers.iter().enumerate() {
                    specifiers.insert(pid_pos + 1 + i, *spec);
                }
            }

            // 添加 State 列（在预加载列后）
            if let Some(pid_pos) = specifiers.iter().position(|s| *s == FormatSpecifier::Pid) {
                let insert_pos = pid_pos + 1 + preload_specifiers.len();
                specifiers.insert(insert_pos, FormatSpecifier::State);
            }

            // 将最后一列改为 Args（COMMAND，完整命令行）
            if let Some(last) = specifiers.last_mut() {
                if *last == FormatSpecifier::Cmd {
                    *last = FormatSpecifier::Args;
                }
            }
        }

        // 如果启用了 true_command (c 选项)，将显示完整命令行的列改为显示命令名
        // 这会将 Args (COMMAND) 和 CmdFull (CMD) 改为 Comm (COMMAND)
        if config.true_command {
            for spec in specifiers.iter_mut() {
                match spec {
                    FormatSpecifier::Args | FormatSpecifier::CmdFull => {
                        *spec = FormatSpecifier::Comm;
                    }
                    _ => {}
                }
            }
        }

        // 如果启用了 show_class (-c 选项)，在 PID 后添加 CLS 和 PRI 列
        if config.show_class {
            if let Some(pid_pos) = specifiers.iter().position(|s| *s == FormatSpecifier::Pid) {
                // 在 PID 后插入 CLS 和 PRI
                specifiers.insert(pid_pos + 1, FormatSpecifier::Cls);
                specifiers.insert(pid_pos + 2, FormatSpecifier::Pri);
            }
        }

        // 如果启用了 show_spid (-T 选项)，在 PID 后添加 SPID 列
        if config.show_spid {
            if let Some(pid_pos) = specifiers.iter().position(|s| *s == FormatSpecifier::Pid) {
                // 在 PID 后插入 SPID (使用 Lwp 说明符，但表头为 SPID)
                specifiers.insert(pid_pos + 1, FormatSpecifier::Lwp);
            }
        }

        // 如果启用了 -L（显示 LWP/NLWP 列）
        // 默认格式：在 PID 后插入 LWP
        // 完整格式：插入 LWP 与 NLWP，位置参考原生 ps
        if config.show_lwp {
            match config.style {
                FormatStyle::Default => {
                    if let Some(pid_pos) =
                        specifiers.iter().position(|s| *s == FormatSpecifier::Pid)
                    {
                        specifiers.insert(pid_pos + 1, FormatSpecifier::Lwp);
                    }
                }
                FormatStyle::Full => {
                    // 在 PPID 后插入 LWP
                    if let Some(ppid_pos) =
                        specifiers.iter().position(|s| *s == FormatSpecifier::Ppid)
                    {
                        specifiers.insert(ppid_pos + 1, FormatSpecifier::Lwp);
                    }
                    // 在 C 后插入 NLWP
                    if let Some(c_pos) = specifiers.iter().position(|s| *s == FormatSpecifier::C) {
                        specifiers.insert(c_pos + 1, FormatSpecifier::Nlwp);
                    }
                }
                _ => {}
            }
        }

        let mut columns: Vec<Column> = specifiers.into_iter().map(Column::from_specifier).collect();

        // 如果启用了 show_spid，将 LWP 列的表头改为 SPID，宽度改为 7
        if config.show_spid {
            for column in &mut columns {
                if column.specifier == FormatSpecifier::Lwp {
                    column.header = "SPID".to_string();
                    column.width = 7; // SPID 宽度为 7
                }
            }
        }

        // 在非自定义格式中，TTY 列应该显示为 "TTY" 而不是 "TT"
        // 只有在自定义格式 (-o tty) 中才显示 "TT"
        if config.style != FormatStyle::Custom {
            for column in &mut columns {
                if column.specifier == FormatSpecifier::Tty {
                    column.header = "TTY".to_string();
                }
            }
        }

        Ok(columns)
    }

    /// 解析格式字符串
    ///
    /// 支持以下格式：
    /// - 逗号分隔：`pid,comm,args`
    /// - 空格分隔：`pid comm args`
    /// - 自定义表头：`pid=PID,comm=COMMAND` 或 `pid:PID,comm:COMMAND`
    /// - 宽度指定：`pid:5,comm:15`（数字表示宽度）
    fn parse_format_string(format_str: &str) -> Result<Vec<Column>> {
        let mut columns = Vec::new();

        for part in format_str.split([',', ' ']) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }

            // 检查是否有自定义表头或宽度 (format=header 或 format:header)
            let (spec_str, custom_header, custom_width) = if let Some(pos) = part.find(['=', ':']) {
                let (spec, header) = part.split_at(pos);
                let header_str = &header[1..];
                // 如果 header 是纯数字，可能是宽度指定
                if header_str.chars().all(|c| c.is_ascii_digit()) {
                    let width = header_str.parse::<usize>().ok();
                    (spec, None, width)
                } else {
                    (spec, Some(header_str.to_string()), None)
                }
            } else {
                (part, None, None)
            };

            let specifier: FormatSpecifier = spec_str
                .parse()
                .map_err(|_| PsError::InvalidFormat(spec_str.to_string()))?;

            let mut column = Column::from_specifier(specifier);
            if let Some(header) = custom_header {
                column = column.with_header(header);
            }
            if let Some(width) = custom_width {
                column = column.with_user_width(width);
            }

            columns.push(column);
        }

        if columns.is_empty() {
            return Err(PsError::InvalidFormat(format_str.to_string()));
        }

        Ok(columns)
    }

    /// 获取列定义
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// 检查是否显示表头
    pub fn show_headers(&self) -> bool {
        !self.output_config.no_headers
    }

    /// 格式化进程列表
    ///
    /// # 参数
    ///
    /// - `processes`: 进程信息列表
    ///
    /// # 返回值
    ///
    /// 格式化后的字符串
    pub fn format(&self, processes: &[ProcessInfo]) -> String {
        if self.format_config.show_forest || self.format_config.show_hierarchy {
            return self.format_forest(processes);
        }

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
    ///
    /// 根据表头和数据内容计算每列的实际宽度。
    ///
    /// # 列宽计算规则
    ///
    /// 1. **固定宽度列**：使用默认宽度，不根据数据自动扩展
    ///    - WCHAN: 6 字符，超过时截断
    ///    - ADDR: 4 字符，显示 `-`
    ///    - SZ: 5 字符，数据可向左扩展（不增加列宽）
    ///    - F: 1 字符
    ///    - C: 2 字符
    ///    - S/STAT: 1/4 字符
    ///    - TIME: 8 字符
    ///
    /// 2. **动态宽度列**：取表头长度和数据最大长度的较大值
    ///    - 初始宽度 = max(表头长度, 默认宽度, 最小宽度)
    ///    - 最终宽度 = max(初始宽度, 数据最大长度)
    ///    - PID, PPID, PGID, SID: 可扩展
    ///    - USER: 可扩展（或截断加 `+`）
    ///    - VSZ, RSS: 可扩展
    ///
    /// 3. **命令列**：最后一列如果是命令列，宽度设为 0（无限宽度）
    ///
    /// 4. **默认格式特殊处理**：
    ///    - PID 列使用 7 字符宽度（与原生 ps 一致）
    ///    - TTY 列使用 9 字符宽度（与原生 ps 一致）
    fn calculate_widths(&self, processes: &[ProcessInfo]) -> Vec<usize> {
        // 初始宽度：使用表头长度和默认宽度的最大值
        let mut widths: Vec<usize> = self
            .columns
            .iter()
            .map(|c| {
                let header_len = c.display_header().len();
                let default_width = c.width;
                let min_width = c.specifier.min_width();
                // 动态列宽取表头长度和默认宽度的最大值，但不小于最小宽度
                header_len.max(default_width).max(min_width)
            })
            .collect();

        // 默认格式特殊处理：使用与原生 ps 一致的列宽
        if self.format_config.style == FormatStyle::Default
            && self.format_config.preload_format.is_none()
        {
            // 检查是否是 BSD 默认格式（带 STAT 列）
            let is_bsd_default = self.format_config.show_all_tty_format;

            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // PID 列在默认格式下使用 7 字符宽度
                    FormatSpecifier::Pid => widths[i] = 7,
                    // LWP 列在 -L 选项下使用 7 字符宽度（与原生 ps 一致）
                    FormatSpecifier::Lwp => {
                        if self.format_config.show_lwp || self.format_config.show_spid {
                            widths[i] = 7;
                        }
                    }
                    // TTY 列宽度：默认格式 8（加上分隔空格后总共 9）
                    // 注意：表头使用硬编码字符串，TTY 字段是 13 字符
                    // 但数据行的 TTY 列宽度是 8，加上分隔空格后总共 9 字符
                    FormatSpecifier::Tty => {
                        widths[i] = 8;
                    }
                    // TIME 列宽度：UNIX 默认格式 8，BSD 默认格式 6
                    FormatSpecifier::Time => {
                        widths[i] = if is_bsd_default { 6 } else { 8 };
                    }
                    // CLS 列宽度：3
                    FormatSpecifier::Cls => widths[i] = 3,
                    // PRI 列宽度：3
                    FormatSpecifier::Pri => widths[i] = 3,
                    _ => {}
                }
            }
        }

        // -O 选项（预加载格式）特殊处理
        // 使用默认格式的宽度规则，但适用于插入的列
        if self.format_config.style == FormatStyle::Default
            && self.format_config.preload_format.is_some()
        {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // PID 列使用 7 字符宽度
                    FormatSpecifier::Pid => widths[i] = 7,
                    // TTY 列使用 8 字符宽度
                    FormatSpecifier::Tty => widths[i] = 8,
                    // TIME 列使用 8 字符宽度
                    FormatSpecifier::Time => widths[i] = 8,
                    // STAT/S 列使用 1 字符宽度 (S)
                    FormatSpecifier::State => widths[i] = 1,
                    // Args 列使用 0 字符宽度
                    FormatSpecifier::Args => widths[i] = 0,
                    // LWP 列使用 7 字符宽度
                    FormatSpecifier::Lwp => widths[i] = 7,
                    _ => {}
                }
            }
        }

        // UNIX 完整格式 (-f) 特殊处理：使用与原生 ps -f 一致的列宽
        // 表头: UID          PID    PPID  C STIME TTY          TIME CMD
        // 数据行的列宽与表头不同，需要特殊处理
        // 原生 ps -f 数据行列宽分析：
        // UID: 宽度 10（包含分隔空格），左对齐
        // PID: 宽度 6，右对齐
        // PPID: 宽度 7，右对齐
        // C: 宽度 2，右对齐
        // STIME: 宽度 5，左对齐
        // TTY: 宽度 9，左对齐
        // TIME: 宽度 8，右对齐
        if self.format_config.style == FormatStyle::Full {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // UID 列（Fuser）使用 9 字符宽度（原生 ps -f 使用 9 字符宽度 + 1 个分隔空格）
                    FormatSpecifier::Fuser => widths[i] = 9,
                    // PID 列使用 6 字符宽度
                    FormatSpecifier::Pid => widths[i] = 6,
                    // PPID 列使用 7 字符宽度
                    FormatSpecifier::Ppid => widths[i] = 7,
                    // C 列使用 2 字符宽度
                    FormatSpecifier::C => widths[i] = 2,
                    // STIME 列使用 5 字符宽度
                    FormatSpecifier::Stime => widths[i] = 5,
                    // TTY 列使用 8 字符宽度
                    FormatSpecifier::Tty => widths[i] = 8,
                    // TIME 列使用 8 字符宽度
                    FormatSpecifier::Time => widths[i] = 8,
                    _ => {}
                }
            }
        }

        // UNIX 额外完整格式 (-F) 特殊处理：使用与原生 ps -F 一致的列宽
        // 表头: UID          PID    PPID  C    SZ   RSS PSR STIME TTY          TIME CMD
        // 原生 ps -F 数据行列宽分析（与 -f 格式相同的基础列宽）：
        // UID: 宽度 10，左对齐
        // PID: 宽度 6，右对齐
        // PPID: 宽度 7，右对齐
        // C: 宽度 2，右对齐
        // SZ: 宽度 5，右对齐
        // RSS: 宽度 5，右对齐
        // PSR: 宽度 3，右对齐
        // STIME: 宽度 5，左对齐
        // TTY: 宽度 9，左对齐
        // TIME: 宽度 8，右对齐
        if self.format_config.style == FormatStyle::ExtraFull {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // UID 列（Fuser）使用 10 字符宽度
                    FormatSpecifier::Fuser => widths[i] = 10,
                    // PID 列使用 5 字符宽度
                    FormatSpecifier::Pid => widths[i] = 5,
                    // PPID 列使用 7 字符宽度
                    FormatSpecifier::Ppid => widths[i] = 7,
                    // C 列使用 2 字符宽度
                    FormatSpecifier::C => widths[i] = 2,
                    // SZ 列使用 5 字符宽度
                    FormatSpecifier::Sz => widths[i] = 5,
                    // RSS 列使用 5 字符宽度
                    FormatSpecifier::Rss => widths[i] = 5,
                    // PSR 列使用 3 字符宽度
                    FormatSpecifier::Psr => widths[i] = 3,
                    // STIME 列使用 5 字符宽度
                    FormatSpecifier::Stime => widths[i] = 5,
                    // TTY 列使用 8 字符宽度
                    FormatSpecifier::Tty => widths[i] = 8,
                    // TIME 列使用 8 字符宽度
                    FormatSpecifier::Time => widths[i] = 8,
                    _ => {}
                }
            }
        }

        // UNIX 长格式 (-l) 特殊处理：使用与原生 ps -l 一致的列宽
        // 表头: F S   UID     PID    PPID  C PRI  NI ADDR SZ WCHAN  TTY          TIME CMD
        // 原生 ps -l 数据行列宽分析：
        // F: 宽度 1，右对齐
        // S: 宽度 6，左对齐（以空格结尾，不会添加额外分隔空格）
        // UID: 宽度 8，右对齐（以空格结尾，不会添加额外分隔空格）
        // PID: 宽度 8，右对齐（以空格结尾，不会添加额外分隔空格）
        // PPID: 宽度 3，右对齐（以空格结尾，不会添加额外分隔空格）
        // C: 宽度 3，右对齐（以空格结尾，不会添加额外分隔空格）
        // PRI: 宽度 5，右对齐（以空格结尾，不会添加额外分隔空格）
        // NI: 宽度 2，右对齐（以空格结尾，不会添加额外分隔空格）
        // ADDR: 宽度 3，右对齐（以空格结尾，不会添加额外分隔空格）
        // SZ: 宽度 5，右对齐（以空格结尾，不会添加额外分隔空格）
        // WCHAN: 宽度 7，左对齐（以空格结尾，不会添加额外分隔空格）
        // TTY: 宽度 9，左对齐（以空格结尾，不会添加额外分隔空格）
        // TIME: 宽度 9，右对齐（以空格结尾，不会添加额外分隔空格）
        if self.format_config.style == FormatStyle::Long {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // F 列使用 1 字符宽度
                    FormatSpecifier::Flags => widths[i] = 1,
                    // S 列使用 6 字符宽度
                    FormatSpecifier::State => widths[i] = 6,
                    // UID 列使用 8 字符宽度
                    FormatSpecifier::Uid => widths[i] = 8,
                    // PID 列使用 8 字符宽度
                    FormatSpecifier::Pid => widths[i] = 8,
                    // PPID 列使用 3 字符宽度
                    FormatSpecifier::Ppid => widths[i] = 3,
                    // C 列使用 3 字符宽度
                    FormatSpecifier::C => widths[i] = 3,
                    // PRI 列使用 5 字符宽度
                    FormatSpecifier::Pri => widths[i] = 5,
                    // NI 列使用 2 字符宽度
                    FormatSpecifier::Nice => widths[i] = 2,
                    // ADDR 列使用 3 字符宽度
                    FormatSpecifier::Addr => widths[i] = 3,
                    // SZ 列使用 5 字符宽度
                    FormatSpecifier::Sz => widths[i] = 5,
                    // WCHAN 列使用 7 字符宽度
                    FormatSpecifier::Wchan => widths[i] = 7,
                    // TTY 列使用 9 字符宽度
                    FormatSpecifier::Tty => widths[i] = 9,
                    // TIME 列使用 9 字符宽度
                    FormatSpecifier::Time => widths[i] = 9,
                    _ => {}
                }
            }
        }

        // UNIX 长完整格式 (-l -f) 特殊处理
        if self.format_config.style == FormatStyle::LongFull {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // F 列使用 1 字符宽度
                    FormatSpecifier::Flags => widths[i] = 1,
                    // S 列使用 1 字符宽度 (不同于 Long 的 6)
                    FormatSpecifier::State => widths[i] = 1,
                    // UID 列使用 10 字符宽度 (from Full)
                    FormatSpecifier::Uid => widths[i] = 10,
                    // PID 列使用 6 字符宽度 (from Full)
                    FormatSpecifier::Pid => widths[i] = 6,
                    // PPID 列使用 7 字符宽度 (from Full)
                    FormatSpecifier::Ppid => widths[i] = 7,
                    // C 列使用 2 字符宽度 (from Full)
                    FormatSpecifier::C => widths[i] = 2,
                    // PRI 列使用 5 字符宽度
                    FormatSpecifier::Pri => widths[i] = 5,
                    // NI 列使用 2 字符宽度
                    FormatSpecifier::Nice => widths[i] = 2,
                    // ADDR 列使用 3 字符宽度
                    FormatSpecifier::Addr => widths[i] = 3,
                    // SZ 列使用 5 字符宽度
                    FormatSpecifier::Sz => widths[i] = 5,
                    // WCHAN 列使用 6 字符宽度 (不同于 Long 的 7，为了匹配紧凑的布局？)
                    // 暂时设为 6，根据测试调整
                    FormatSpecifier::Wchan => widths[i] = 6,
                    // STIME 列使用 5 字符宽度
                    FormatSpecifier::Stime => widths[i] = 5,
                    // TTY 列使用 9 字符宽度
                    FormatSpecifier::Tty => widths[i] = 9,
                    // TIME 列使用 8 字符宽度 (from Full)
                    FormatSpecifier::Time => widths[i] = 8,
                    _ => {}
                }
            }
        }

        // UNIX 作业格式 (-j) 特殊处理：使用与原生 ps -j 一致的列宽
        // 表头:     PID    PGID     SID TTY          TIME CMD
        if self.format_config.style == FormatStyle::Jobs {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // PID/PGID/SID 列使用 7 字符宽度
                    FormatSpecifier::Pid | FormatSpecifier::Pgid | FormatSpecifier::Sid => {
                        widths[i] = 7
                    }
                    // TTY 列使用 9 字符宽度
                    FormatSpecifier::Tty => widths[i] = 9,
                    _ => {}
                }
            }
        }

        // BSD 作业格式 (j) 特殊处理：使用与原生 ps j 一致的列宽
        if self.format_config.style == FormatStyle::BsdJobs {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // PPID/PID/PGID/SID 列使用 7 字符宽度
                    FormatSpecifier::Ppid
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Pgid
                    | FormatSpecifier::Sid => widths[i] = 7,
                    // TTY 列使用 10 字符宽度（Native 使用 11，但这里设为 9 以配合分隔符达到一致效果）
                    FormatSpecifier::Tty => widths[i] = 9,
                    // TIME 列使用 6 字符宽度
                    FormatSpecifier::Time => widths[i] = 6,
                    _ => {}
                }
            }
        }

        // BSD 长格式 (l) 特殊处理：使用与原生 ps l 一致的列宽
        // 表头: F   UID     PID    PPID PRI  NI    VSZ   RSS WCHAN  STAT TTY        TIME COMMAND
        if self.format_config.style == FormatStyle::BsdLong {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // F 列使用 1 字符宽度
                    FormatSpecifier::Flags => widths[i] = 1,
                    // UID 列使用 5 字符宽度
                    FormatSpecifier::Uid => widths[i] = 5,
                    // PID/PPID 列使用 7 字符宽度
                    FormatSpecifier::Pid | FormatSpecifier::Ppid => widths[i] = 7,
                    // PRI/NI 列使用 3 字符宽度
                    FormatSpecifier::Pri | FormatSpecifier::Nice => widths[i] = 3,
                    // VSZ 列使用 6 字符宽度
                    FormatSpecifier::Vsz => widths[i] = 6,
                    // RSS 列使用 5 字符宽度
                    FormatSpecifier::Rss => widths[i] = 5,
                    // WCHAN 列使用 6 字符宽度
                    FormatSpecifier::Wchan => widths[i] = 6,
                    // STAT 列使用 4 字符宽度
                    FormatSpecifier::Stat => widths[i] = 4,
                    // TTY 列使用 8 字符宽度
                    FormatSpecifier::Tty => widths[i] = 8,
                    // TIME 列使用 6 字符宽度
                    FormatSpecifier::Time => widths[i] = 6,
                    _ => {}
                }
            }
        }

        // 信号格式 (s) 特殊处理：使用与原生 ps s 一致的列宽
        // 表头:   UID     PID          PENDING          BLOCKED          IGNORED           CAUGHT STAT TTY        TIME COMMAND
        if self.format_config.style == FormatStyle::Signal {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // UID 列使用 5 字符宽度
                    FormatSpecifier::Uid => widths[i] = 5,
                    // PID 列使用 7 字符宽度
                    FormatSpecifier::Pid => widths[i] = 7,
                    // 信号掩码列使用 16 字符宽度
                    FormatSpecifier::Pending
                    | FormatSpecifier::Blocked
                    | FormatSpecifier::Ignored
                    | FormatSpecifier::Caught => widths[i] = 16,
                    // STAT 列使用 4 字符宽度
                    FormatSpecifier::Stat => widths[i] = 4,
                    // TTY 列使用 8 字符宽度
                    FormatSpecifier::Tty => widths[i] = 8,
                    // TIME 列使用 6 字符宽度
                    FormatSpecifier::Time => widths[i] = 6,
                    _ => {}
                }
            }
        }

        // 虚拟内存格式 (v) 特殊处理：使用与原生 ps v 一致的列宽
        // 表头:     PID TTY      STAT   TIME  MAJFL   TRS   DRS   RSS %MEM COMMAND
        if self.format_config.style == FormatStyle::VirtualMemory {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // PID 列使用 7 字符宽度
                    FormatSpecifier::Pid => widths[i] = 7,
                    // TTY 列使用 8 字符宽度
                    FormatSpecifier::Tty => widths[i] = 8,
                    // STAT 列使用 4 字符宽度
                    FormatSpecifier::Stat => widths[i] = 4,
                    // TIME 列使用 6 字符宽度
                    FormatSpecifier::Time => widths[i] = 6,
                    // MAJFL 列使用 6 字符宽度
                    FormatSpecifier::Majflt => widths[i] = 6,
                    // TRS 列使用 5 字符宽度
                    FormatSpecifier::Trs => widths[i] = 5,
                    // DRS 列使用 5 字符宽度
                    FormatSpecifier::Drs => widths[i] = 5,
                    // RSS 列使用 5 字符宽度
                    FormatSpecifier::Rss => widths[i] = 5,
                    // %MEM 列使用 4 字符宽度
                    FormatSpecifier::Pmem => widths[i] = 4,
                    _ => {}
                }
            }
        }

        // 用户导向格式特殊处理：使用与原生 ps u 一致的列宽
        // 表头: USER         PID %CPU %MEM    VSZ   RSS TTY      STAT START   TIME COMMAND
        // 原生 ps u 的数据行格式分析（通过 cat -A 查看实际空格）：
        // 每列的格式：数据宽度 + 后面的空格数
        // USER: 左对齐 8 字符，后面 5 个空格
        // PID: 右对齐 1 字符，后面 2 个空格
        // %CPU: 右对齐 3 字符，后面 2 个空格
        // %MEM: 右对齐 3 字符，后面 2 个空格
        // VSZ: 右对齐 5 字符，后面 1 个空格
        // RSS: 右对齐 5 字符，后面 1 个空格
        // TTY: 左对齐 8 字符，后面 1 个空格
        // STAT: 左对齐 4 字符，后面 1 个空格
        // START: 左对齐 5 字符，后面 3 个空格
        // TIME: 右对齐 4 字符，后面 1 个空格
        // COMMAND: 无限宽度
        if self.format_config.style == FormatStyle::UserOriented {
            for (i, column) in self.columns.iter().enumerate() {
                match column.specifier {
                    // USER 列：总宽度 11
                    FormatSpecifier::User | FormatSpecifier::Euser | FormatSpecifier::Ruser => {
                        widths[i] = 11
                    }
                    FormatSpecifier::Pid => {
                        // PID: 最小宽度 7（5 字符数据 + 2 个空格）
                        // 但需要根据实际数据动态扩展
                        widths[i] = widths[i].max(7);
                    }
                    // %CPU 列：总宽度 5
                    FormatSpecifier::Pcpu => widths[i] = 5,
                    // %MEM 列：总宽度 4
                    FormatSpecifier::Pmem => widths[i] = 4,
                     // VSZ 列：总宽度 6
                     FormatSpecifier::Vsz => widths[i] = 6,
                     // RSS 列：总宽度 7
                     FormatSpecifier::Rss => widths[i] = 7,
                     // TTY 列：总宽度 9
                     FormatSpecifier::Tty => widths[i] = 9,
                     // STAT 列：总宽度 5
                     FormatSpecifier::Stat => widths[i] = 5,
                     // START 列：总宽度 8
                     FormatSpecifier::Start => widths[i] = 8,
                     // TIME 列：总宽度 5
                     FormatSpecifier::Time => widths[i] = 5,
                    _ => {}
                }
            }
        }

        // 自定义格式 (-o) 特殊处理：使用与原生 ps -o 一致的列宽
        // 原生 ps 在自定义格式中使用特定的列宽规则
        if self.format_config.style == FormatStyle::Custom {
            let is_single_column = self.columns.len() == 1;

            for (i, column) in self.columns.iter().enumerate() {
                let is_last = i == self.columns.len() - 1;

                // 如果用户指定了宽度，直接使用
                if let Some(user_width) = column.user_width {
                    // 在自定义格式中，除了最后一列，都需要添加 1 个空格的分隔符
                    // 无论是通过增加列宽还是其他方式
                    // 这里我们模仿现有逻辑，对于右对齐列，format_process 会消耗 1 个字符作为空格
                    // 对于左对齐列，我们需要手动增加 1 个宽度的空间
                    widths[i] = if is_last { user_width } else { user_width + 1 };
                    continue;
                }

                // 最后一列如果是 Args/CmdFull（完整命令行），宽度设为 0（无限宽度）
                // Comm/Cmd（命令名）即使在最后一列也有固定宽度
                let is_unlimited = is_last
                    && matches!(
                        column.specifier,
                        FormatSpecifier::Args | FormatSpecifier::CmdFull
                    );

                if is_unlimited {
                    widths[i] = 0;
                } else if is_single_column {
                    // 单列格式：使用特殊的列宽规则
                    // PID/PPID 等数字列：宽度为 7（右对齐，包含前导空格）
                    // 其他列：宽度为表头长度（不添加额外空格）
                    match column.specifier {
                        FormatSpecifier::Pid
                        | FormatSpecifier::Ppid
                        | FormatSpecifier::Pgid
                        | FormatSpecifier::Sid => {
                            widths[i] = 7;
                        }
                        FormatSpecifier::Start => {
                            // START 列单列时宽度为 8（包含 1 个前导空格 + 7 字符表头）
                            widths[i] = 8;
                        }
                        _ => {
                            // 其他列：宽度为表头长度
                            widths[i] = column.display_header().len();
                        }
                    }
                } else {
                    // 多列格式：使用固定的列宽规则
                    // 列宽包含列内容和右侧的填充空格（不再依赖额外的分隔空格）
                    // 最后一列不添加尾随空格
                    match column.specifier {
                        // PID 相关列：固定宽度
                        // PID: 如果是第一列，宽度根据下一列对齐方式决定
                        //      如果下一列左对齐，宽度为 8
                        //      如果下一列右对齐，宽度为 11
                        //      如果不是第一列，宽度为 4
                        // PPID/PGID/SID: 4 字符（4 字符表头，无额外空格）
                        FormatSpecifier::Pid => {
                            widths[i] = if is_last {
                                3
                            } else if i == 0 {
                                // 检查下一列的对齐方式
                                let next_align = self
                                    .columns
                                    .get(i + 1)
                                    .map(|c| c.align)
                                    .unwrap_or(Alignment::Left);
                                if next_align == Alignment::Left {
                                    8
                                } else {
                                    11
                                }
                            } else {
                                4 // 非第一列：正常宽度
                            };
                        }
                        FormatSpecifier::Ppid | FormatSpecifier::Pgid | FormatSpecifier::Sid => {
                            widths[i] = if is_last { 4 } else { 5 }; // PPID/PGID/SID 列：最后一列时宽度 4，否则宽度 5（包含 1 个尾随空格）
                        }
                        // USER 列：宽度 = 13（4 字符表头 + 9 个填充空格）
                        FormatSpecifier::User | FormatSpecifier::Euser | FormatSpecifier::Ruser => {
                            widths[i] = if is_last { 4 } else { 13 };
                        }
                        // TT 列：宽度 = 9（2 字符表头 + 7 个填充空格）
                        FormatSpecifier::Tty => {
                            widths[i] = if is_last { 2 } else { 9 };
                        }
                        // STAT 列：宽度 = 6（4 字符表头 + 2 个填充空格）
                        FormatSpecifier::Stat => {
                            widths[i] = if is_last { 4 } else { 6 };
                        }
                        // STARTED 列：宽度 = 12（7 字符表头 + 5 个填充空格）
                        FormatSpecifier::Start => {
                            widths[i] = if is_last { 7 } else { 12 };
                        }
                        // COMMAND 列（Comm/Cmd）：宽度 = 16（7 字符表头 + 9 个填充空格）
                        FormatSpecifier::Comm | FormatSpecifier::Cmd => {
                            widths[i] = if is_last { 7 } else { 16 };
                        }
                        // %CPU 列：宽度 = 5（4 字符表头 + 1 个填充空格）
                        FormatSpecifier::Pcpu => {
                            widths[i] = if is_last { 4 } else { 5 };
                        }
                        // %MEM 列：宽度 = 5（4 字符表头 + 1 个填充空格）
                        FormatSpecifier::Pmem => {
                            widths[i] = if is_last { 4 } else { 5 };
                        }
                        // VSZ 列：宽度 = 7（3 字符表头 + 4 个填充空格）
                        FormatSpecifier::Vsz => {
                            widths[i] = if is_last { 3 } else { 7 };
                        }
                        // RSS 列：宽度 = 6（3 字符表头 + 3 个填充空格）
                        FormatSpecifier::Rss => {
                            widths[i] = if is_last { 3 } else { 6 };
                        }
                        // TIME 列：宽度 = 5（4 字符表头 + 1 个填充空格）
                        FormatSpecifier::Time => {
                            widths[i] = if is_last { 4 } else { 5 };
                        }
                        // STIME 列：宽度 = 表头长度（不添加填充）
                        FormatSpecifier::Stime => {
                            widths[i] = column.display_header().len();
                        }
                        // 其他数字列（右对齐）：宽度 = 表头长度（最后一列不添加填充）
                        _ if column.align == Alignment::Right => {
                            widths[i] = column.display_header().len();
                        }
                        // 其他文本列（左对齐）：宽度 = 表头长度（最后一列不添加填充）
                        _ => {
                            widths[i] = column.display_header().len();
                        }
                    }
                }
            }
        }

        // 根据数据调整宽度
        for process in processes {
            for (i, column) in self.columns.iter().enumerate() {
                // 判断是否是固定宽度列
                let is_fixed = self.is_fixed_width_column(column);

                if is_fixed {
                    // 固定宽度列不根据数据扩展
                    continue;
                }

                // 动态宽度列：取表头和数据最大值
                let value = self.format_field(process, &column.specifier);
                // 对于用户导向格式的 PID 和 VSZ 列，需要考虑额外的空格
                if self.format_config.style == FormatStyle::UserOriented {
                    match column.specifier {
                        FormatSpecifier::Pid => {
                            // PID 列：数据长度 + 2 个空格
                            widths[i] = widths[i].max(value.len() + 2);
                        }
                        FormatSpecifier::Vsz => {
                            // VSZ 列：数据长度 + 1 个空格
                            widths[i] = widths[i].max(value.len() + 1);
                        }
                        _ => {
                            widths[i] = widths[i].max(value.len());
                        }
                    }
                } else {
                    widths[i] = widths[i].max(value.len());
                }
            }
        }

        // 最后一列如果是命令列，不需要固定宽度
        if let Some(last_col) = self.columns.last() {
            if last_col.is_command_column() {
                if let Some(last_width) = widths.last_mut() {
                    *last_width = 0;
                }
            }
        }

        widths
    }

    /// 判断列是否使用固定宽度
    ///
    /// 固定宽度列不会根据数据内容自动扩展列宽。
    /// 不同格式风格下，固定宽度列的定义可能不同。
    fn is_fixed_width_column(&self, column: &Column) -> bool {
        match self.format_config.style {
            // 自定义格式：所有列都使用固定宽度（不根据数据扩展）
            FormatStyle::Custom => true,

            // 长格式：使用 FormatSpecifier 定义的固定宽度属性
            FormatStyle::Long => matches!(
                column.specifier,
                FormatSpecifier::Wchan
                    | FormatSpecifier::Addr
                    | FormatSpecifier::Flags
                    | FormatSpecifier::State
                    | FormatSpecifier::Stat
                    | FormatSpecifier::Time
                    | FormatSpecifier::C
                    | FormatSpecifier::Sz
                    | FormatSpecifier::Uid
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Ppid
                    | FormatSpecifier::Tty
            ),

            // 长完整格式 (-l -f)：特定列使用固定宽度
            FormatStyle::LongFull => matches!(
                column.specifier,
                FormatSpecifier::Wchan
                    | FormatSpecifier::Addr
                    | FormatSpecifier::Flags
                    | FormatSpecifier::State
                    | FormatSpecifier::Stat
                    | FormatSpecifier::Time
                    | FormatSpecifier::C
                    | FormatSpecifier::Sz
                    | FormatSpecifier::Uid
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Ppid
                    | FormatSpecifier::Stime
                    | FormatSpecifier::Tty
            ),

            // BSD 长格式：特定列使用固定宽度
            FormatStyle::BsdLong => matches!(
                column.specifier,
                FormatSpecifier::Wchan
                    | FormatSpecifier::Addr
                    | FormatSpecifier::Flags
                    | FormatSpecifier::State
                    | FormatSpecifier::Stat
                    | FormatSpecifier::Time
                    | FormatSpecifier::C
                    | FormatSpecifier::Uid
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Ppid
                    | FormatSpecifier::Tty
                    | FormatSpecifier::Vsz
                    | FormatSpecifier::Rss
            ),

            // 完整格式 (-f)：特定列使用固定宽度
            FormatStyle::Full => matches!(
                column.specifier,
                FormatSpecifier::Fuser
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Ppid
                    | FormatSpecifier::C
                    | FormatSpecifier::Stime
                    | FormatSpecifier::Tty
                    | FormatSpecifier::Time
            ),

            // 额外完整格式 (-F)：特定列使用固定宽度
            FormatStyle::ExtraFull => matches!(
                column.specifier,
                FormatSpecifier::Fuser
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Ppid
                    | FormatSpecifier::C
                    | FormatSpecifier::Sz
                    | FormatSpecifier::Rss
                    | FormatSpecifier::Psr
                    | FormatSpecifier::Stime
                    | FormatSpecifier::Tty
                    | FormatSpecifier::Time
            ),

            // 作业格式 (-j)：特定列使用固定宽度
            FormatStyle::Jobs => matches!(
                column.specifier,
                FormatSpecifier::Pid
                    | FormatSpecifier::Pgid
                    | FormatSpecifier::Sid
                    | FormatSpecifier::Tty
                    | FormatSpecifier::Time
            ),

            // BSD 作业格式 (j)：特定列使用固定宽度
            FormatStyle::BsdJobs => matches!(
                column.specifier,
                FormatSpecifier::Ppid
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Pgid
                    | FormatSpecifier::Sid
                    | FormatSpecifier::Tty
                    | FormatSpecifier::Time
            ),

            // 用户导向格式：特定列使用固定宽度
            // PID 和 VSZ 列不再是固定宽度，允许根据数据扩展
            FormatStyle::UserOriented => matches!(
                column.specifier,
                FormatSpecifier::Wchan
                    | FormatSpecifier::Addr
                    | FormatSpecifier::Flags
                    | FormatSpecifier::State
                    | FormatSpecifier::Stat
                    | FormatSpecifier::Time
                    | FormatSpecifier::Start
                    | FormatSpecifier::C
                    | FormatSpecifier::User
                    | FormatSpecifier::Euser
                    | FormatSpecifier::Ruser
                    | FormatSpecifier::Pcpu
                    | FormatSpecifier::Pmem
                    | FormatSpecifier::Rss
                    | FormatSpecifier::Tty
            ),

            // 默认格式：PID、TTY 和 TIME 列使用固定宽度
            FormatStyle::Default => matches!(
                column.specifier,
                FormatSpecifier::Wchan
                    | FormatSpecifier::Addr
                    | FormatSpecifier::Flags
                    | FormatSpecifier::State
                    | FormatSpecifier::Stat
                    | FormatSpecifier::Time
                    | FormatSpecifier::C
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Tty
            ),

            // 信号格式 (s)：特定列使用固定宽度
            FormatStyle::Signal => matches!(
                column.specifier,
                FormatSpecifier::Uid
                    | FormatSpecifier::Pid
                    | FormatSpecifier::Pending
                    | FormatSpecifier::Blocked
                    | FormatSpecifier::Ignored
                    | FormatSpecifier::Caught
                    | FormatSpecifier::Stat
                    | FormatSpecifier::Tty
                    | FormatSpecifier::Time
            ),

            // 虚拟内存格式 (v)：特定列使用固定宽度
            FormatStyle::VirtualMemory => matches!(
                column.specifier,
                FormatSpecifier::Pid
                    | FormatSpecifier::Tty
                    | FormatSpecifier::Stat
                    | FormatSpecifier::Time
                    | FormatSpecifier::Majflt
                    | FormatSpecifier::Trs
                    | FormatSpecifier::Drs
                    | FormatSpecifier::Rss
                    | FormatSpecifier::Pmem
            ),
        }
    }

    /// 计算向左扩展的字符数
    ///
    /// 某些列（如 SZ）在数据超过列宽时，会向左扩展而不是增加列宽。
    /// 这会影响前一列（如 ADDR）的填充空格数。
    ///
    /// # 参数
    ///
    /// - `column`: 当前列
    /// - `value_len`: 数据长度
    /// - `width`: 列宽
    ///
    /// # 返回值
    ///
    /// 向左扩展的字符数
    fn calculate_left_expansion(&self, column: &Column, value_len: usize, width: usize) -> usize {
        // SZ, RSS, PID 列允许向左扩展
        if (column.specifier == FormatSpecifier::Sz
            || column.specifier == FormatSpecifier::Rss
            || column.specifier == FormatSpecifier::Pid)
            && value_len > width
        {
            value_len - width
        } else {
            0
        }
    }

    /// 检查是否应使用自定义格式规则
    fn use_custom_rules(&self) -> bool {
        self.format_config.style == FormatStyle::Custom || self.format_config.style == FormatStyle::UserOriented
    }

    /// 格式化表头
    ///
    /// # 参数
    ///
    /// - `widths`: 列宽度列表
    ///
    /// # 返回值
    ///
    /// 格式化后的表头字符串
    pub fn format_header(&self, widths: &[usize]) -> String {
        // 对于特定格式，使用硬编码的表头字符串以确保与原生 ps 完全一致
        match self.format_config.style {
            FormatStyle::UserOriented => {
                return "USER         PID %CPU %MEM    VSZ   RSS TTY      STAT START   TIME COMMAND"
                    .to_string();
            }
            FormatStyle::Full => {
                return "UID          PID    PPID  C STIME TTY          TIME CMD".to_string();
            }
            FormatStyle::ExtraFull => {
                return "UID          PID    PPID  C    SZ   RSS PSR STIME TTY          TIME CMD"
                    .to_string();
            }
            FormatStyle::Long => {
                return "F S   UID     PID    PPID  C PRI  NI ADDR SZ WCHAN  TTY          TIME CMD"
                    .to_string();
            }
            FormatStyle::LongFull => {
                return "F S UID          PID    PPID  C PRI  NI ADDR SZ WCHAN  STIME TTY          TIME CMD"
                    .to_string();
            }
            FormatStyle::Jobs => {
                return "    PID    PGID     SID TTY          TIME CMD".to_string();
            }
            FormatStyle::BsdLong => {
                return "F   UID     PID    PPID PRI  NI    VSZ   RSS WCHAN  STAT TTY        TIME COMMAND".to_string();
            }
            FormatStyle::BsdJobs => {
                return "   PPID     PID    PGID     SID TTY        TPGID STAT   UID   TIME COMMAND".to_string();
            }
            FormatStyle::Signal => {
                return "  UID     PID          PENDING          BLOCKED          IGNORED           CAUGHT STAT TTY        TIME COMMAND".to_string();
            }
            FormatStyle::VirtualMemory => {
                return "    PID TTY      STAT   TIME  MAJFL   TRS   DRS   RSS %MEM COMMAND"
                    .to_string();
            }
            FormatStyle::Default => {
                // 如果设置了 preload_format，不使用硬编码表头
                if self.format_config.preload_format.is_some() {
                    // Fall through to dynamic header generation
                } else if self.format_config.show_all_tty_format {
                    return "    PID TTY      STAT   TIME COMMAND".to_string();
                } else if self.format_config.show_spid {
                    return "    PID    SPID TTY          TIME CMD".to_string();
                } else if self.format_config.show_lwp {
                    return "    PID     LWP TTY          TIME CMD".to_string();
                } else if self.format_config.show_class {
                    return "    PID CLS PRI TTY          TIME CMD".to_string();
                } else {
                    // UNIX 默认格式使用硬编码表头
                    return "    PID TTY          TIME CMD".to_string();
                }
            }
            _ => {}
        }

        let mut out = String::new();
        let is_single_column = self.columns.len() == 1;

        for (i, column) in self.columns.iter().enumerate() {
            let header = column.display_header();
            let width = widths.get(i).copied().unwrap_or(column.width);
            let is_last = i == self.columns.len() - 1;

            // 在自定义格式中，列宽已经包含了右侧的空格，不需要额外的分隔空格
            // 在其他格式中，添加分隔空格（除了第一列）
            if i > 0 && !self.use_custom_rules() {
                out.push(' ');
            }

            if width == 0 {
                // 无限宽度列（最后一列命令列）
                out.push_str(header);
            } else if is_single_column {
                // 单列格式：不添加尾随空格，只根据对齐方式添加前导空格
                // START 列在单列格式中特殊处理：右对齐
                if column.specifier == FormatSpecifier::Start {
                    out.push_str(&format!("{:>width$}", header, width = width));
                } else {
                    match column.align {
                        Alignment::Right => {
                            out.push_str(&format!("{:>width$}", header, width = width))
                        }
                        Alignment::Left => out.push_str(header),
                    }
                }
            } else if is_last {
                // 最后一列：不添加尾随空格
                match column.align {
                    Alignment::Right => out.push_str(&format!("{:>width$}", header, width = width)),
                    Alignment::Left => out.push_str(header),
                }
            } else {
                // 中间列：添加尾随空格以达到指定宽度
                // 在自定义格式中，第一列如果是数字列，使用特殊格式化：
                // 先右对齐到数据宽度，然后左对齐到表头宽度
                if self.use_custom_rules()
                    && i == 0
                    && column.align == Alignment::Right
                    && column.user_width.is_none()
                {
                    // 第一列数字列表头：先右对齐到数据宽度（7），然后左对齐到表头宽度
                    let data_width = 7; // PID 等数字列的数据宽度
                    let right_aligned = format!("{:>width$}", header, width = data_width);
                    out.push_str(&format!("{:<width$}", right_aligned, width = width));
                } else if self.use_custom_rules() && column.user_width.is_some() {
                    match column.align {
                        Alignment::Right => {
                            let data_width = width.saturating_sub(1);
                            out.push_str(&format!("{:>width$} ", header, width = data_width));
                        }
                        Alignment::Left => {
                            out.push_str(&format!("{:<width$}", header, width = width))
                        }
                    }
                } else if self.use_custom_rules() && column.align == Alignment::Right {
                    // 自定义格式右对齐列：右对齐到（列宽 - 1），然后添加 1 个尾随空格
                    // 保持与 format_process 一致
                    let data_width = width.saturating_sub(1);
                    out.push_str(&format!("{:>width$} ", header, width = data_width));
                } else {
                    // 其他列：根据对齐方式对齐
                    match column.align {
                        Alignment::Right => {
                            out.push_str(&format!("{:>width$}", header, width = width))
                        }
                        Alignment::Left => {
                            out.push_str(&format!("{:<width$}", header, width = width))
                        }
                    }
                }
            }
        }
        out
    }

    /// 格式化单个进程
    ///
    /// # 参数
    ///
    /// - `process`: 进程信息
    /// - `widths`: 列宽度列表
    ///
    /// # 返回值
    ///
    /// 格式化后的进程行字符串
    pub fn format_process(&self, process: &ProcessInfo, widths: &[usize]) -> String {
        let mut out = String::new();
        let is_single_column = self.columns.len() == 1;
        // UserOriented 格式的列宽已经包含了分隔空格，不需要额外添加
        let use_embedded_spacing = self.format_config.style == FormatStyle::UserOriented;
        // 跟踪列溢出（正值表示溢出，负值表示有额外空间）
        let mut overflow: isize = 0;

        for (i, column) in self.columns.iter().enumerate() {
            let value = self.format_field(process, &column.specifier);
            let original_width = widths.get(i).copied().unwrap_or(column.width);
            
            // 计算有效宽度：原始宽度减去之前的溢出
            // 只有在非自定义且非嵌入空格模式下才应用溢出逻辑
            let effective_width = if !self.use_custom_rules() && !use_embedded_spacing && original_width > 0 {
                (original_width as isize).saturating_sub(overflow).max(0) as usize
            } else {
                original_width
            };

            let is_last = i == self.columns.len() - 1;

            // 检查下一列是否允许向左扩展（如 SZ 列）
            let next_expansion = if let Some(next_col) = self.columns.get(i + 1) {
                if next_col.specifier == FormatSpecifier::Sz
                    || next_col.specifier == FormatSpecifier::Rss
                    || next_col.specifier == FormatSpecifier::Pid
                {
                    let next_value = self.format_field(process, &next_col.specifier);
                    let next_width = widths.get(i + 1).copied().unwrap_or(next_col.width);
                    self.calculate_left_expansion(next_col, next_value.len(), next_width)
                } else {
                    0
                }
            } else {
                0
            };

            // 检查当前列是否允许向左扩展（如 ADDR 列）
            let allows_left_expansion = column.specifier.allows_left_expansion();

            // 在自定义格式和 UserOriented 格式中，列宽已经包含了右侧的空格，不需要额外的分隔空格
            // 在其他格式中，添加分隔空格（除了第一列）
            if i > 0 && !self.use_custom_rules() && !use_embedded_spacing {
                out.push(' ');
            }

            let printed_len;

            if original_width == 0 {
                // 无限宽度列（如命令列）
                out.push_str(&value);
                printed_len = value.len();
            } else if allows_left_expansion && next_expansion > 0 {
                // 当前列允许向左扩展，且下一列需要向左扩展
                // 减少当前列的填充空格
                let actual_width = effective_width.saturating_sub(next_expansion);
                if actual_width > value.len() {
                    let formatted = format!("{:<width$}", value, width = actual_width);
                    out.push_str(&formatted);
                    printed_len = formatted.len();
                } else {
                    out.push_str(&value);
                    printed_len = value.len();
                }
            } else if is_single_column {
                // 单列格式：不添加尾随空格，只根据对齐方式添加前导空格
                // START 列在单列格式中特殊处理：右对齐
                if column.specifier == FormatSpecifier::Start {
                    let formatted = format!("{:>width$}", value, width = effective_width);
                    out.push_str(&formatted);
                    printed_len = formatted.len();
                } else {
                    match column.align {
                        Alignment::Right => {
                            let formatted = format!("{:>width$}", value, width = effective_width);
                            out.push_str(&formatted);
                            printed_len = formatted.len();
                        }
                        Alignment::Left => {
                            out.push_str(&value);
                            printed_len = value.len();
                        }
                    }
                }
            } else if is_last {
                // 最后一列：不添加尾随空格
                match column.align {
                    Alignment::Right => {
                        let formatted = format!("{:>width$}", value, width = effective_width);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    Alignment::Left => {
                        out.push_str(&value);
                        printed_len = value.len();
                    }
                }
            } else if use_embedded_spacing {
                // UserOriented 格式：每列有固定的数据宽度和后面的空格数
                // 根据列类型添加不同数量的空格
                match column.specifier {
                    FormatSpecifier::User | FormatSpecifier::Euser | FormatSpecifier::Ruser => {
                        // USER: 左对齐
                        // USER 列的宽度 = 16 - PID 位数
                        // 当 PID 是 1 位数时，USER 宽度是 15
                        // 当 PID 是 5 位数时，USER 宽度是 11
                        // 当 PID 是 6 位数时，USER 宽度是 10
                        let pid_value = self.format_field(process, &FormatSpecifier::Pid);
                        let pid_len = pid_value.len();
                        let user_width = 16_usize.saturating_sub(pid_len);
                        let formatted = format!("{:<width$}", value, width = user_width);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Pid => {
                        // PID: 直接输出 PID 值，不需要额外的宽度
                        // 原生 ps 的行为：USER + PID 的总宽度是固定的 16 个字符
                        // USER 列的宽度已经根据 PID 长度调整过了
                        // PID 后面的空格数量取决于 %CPU 的长度
                        // 当 %CPU 是两位数（如 70.5）时，PID 后面只有 1 个空格
                        // 否则，PID 后面有 2 个空格
                        let pcpu_value = self.format_field(process, &FormatSpecifier::Pcpu);
                        let pcpu_len = pcpu_value.len();
                        let pid_trailing_spaces: usize = if pcpu_len >= 4 { 1 } else { 2 };
                        let formatted = format!("{}{}", value, " ".repeat(pid_trailing_spaces));
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Pcpu => {
                        // %CPU: 右对齐到实际长度（最小 3 字符），后面的空格数量取决于 %MEM 的长度
                        // 当 %MEM 是 4 位数时，%CPU 后面只有 1 个空格
                        // 否则，%CPU 后面有 2 个空格
                        let pmem_value = self.format_field(process, &FormatSpecifier::Pmem);
                        let pmem_len = pmem_value.len();
                        let pcpu_len = value.len();
                        let pcpu_width = pcpu_len.max(3);
                        // 尾随空格数：%MEM >= 4 字符时为 1，否则为 2
                        let pcpu_trailing_spaces: usize = if pmem_len >= 4 { 1 } else { 2 };
                        let formatted = format!("{:>width$}{}", value, " ".repeat(pcpu_trailing_spaces), width = pcpu_width);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Pmem => {
                        // %MEM: 右对齐到实际长度，后面 1 个空格
                        let pmem_len = value.len();
                        let pmem_width = pmem_len.max(3);
                        let formatted = format!("{:>width$} ", value, width = pmem_width);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Vsz => {
                        // VSZ: 右对齐到指定宽度，后面 1 个空格
                        // 当 VSZ 长度大于 6 时，宽度会相应增加
                        let vsz_len = value.len();
                        let vsz_width = vsz_len.max(6);
                        let formatted = format!("{:>width$} ", value, width = vsz_width);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Rss => {
                        // RSS: 右对齐到实际长度，后面 1 个空格
                        let rss_len = value.len();
                        let rss_width = rss_len.max(5);
                        let formatted = format!("{:>width$} ", value, width = rss_width);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Tty => {
                        // TTY: 左对齐到指定宽度
                        // 当当前进程的 VSZ 长度大于 6 或 RSS 长度大于 5 时，
                        // TTY 列的宽度会相应减少以保持总宽度不变
                        // 计算当前进程的 VSZ 长度
                        let vsz_value = self.format_field(process, &FormatSpecifier::Vsz);
                        let vsz_len = vsz_value.len();
                        // 计算当前进程的 RSS 长度
                        let rss_value = self.format_field(process, &FormatSpecifier::Rss);
                        let rss_len = rss_value.len();
                        // TTY 列的实际宽度计算：
                        // 基础宽度 = 9
                        // 当 VSZ 长度超过 6 时，减少 (vsz_len - 6)
                        // 当 RSS 长度超过 5 时，减少 (rss_len - 5)
                        let mut tty_width = 9_usize;
                        if vsz_len > 6 {
                            tty_width = tty_width.saturating_sub(vsz_len - 6);
                        }
                        if rss_len > 5 {
                            tty_width = tty_width.saturating_sub(rss_len - 5);
                        }
                        let formatted = format!("{:<width$}", value, width = tty_width);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Stat => {
                        // STAT: 左对齐 4 字符，后面 1 个空格
                        let formatted = format!("{:<4} ", value);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Start => {
                        // START: 左对齐 5 字符，后面的空格数量取决于 TIME 的长度
                        // 当 TIME 是 5 位数时，START 后面只有 2 个空格
                        // 否则，START 后面有 3 个空格
                        let time_value = self.format_field(process, &FormatSpecifier::Time);
                        let time_len = time_value.len();
                        let start_trailing_spaces = if time_len >= 5 { 2 } else { 3 };
                        let formatted = format!("{:<5}{}", value, " ".repeat(start_trailing_spaces));
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    FormatSpecifier::Time => {
                        // TIME: 右对齐到实际长度，后面 1 个空格
                        let time_len = value.len();
                        let time_width = time_len.max(4);
                        let formatted = format!("{:>width$} ", value, width = time_width);
                        out.push_str(&formatted);
                        printed_len = formatted.len();
                    }
                    _ => {
                        // 其他列：根据对齐方式对齐到列宽
                        match column.align {
                            Alignment::Right => {
                                let formatted = format!("{:>width$}", value, width = original_width);
                                out.push_str(&formatted);
                                printed_len = formatted.len();
                            }
                            Alignment::Left => {
                                let formatted = format!("{:<width$}", value, width = original_width);
                                out.push_str(&formatted);
                                printed_len = formatted.len();
                            }
                        }
                    }
                }
            } else {
                // 中间列：添加尾随空格以达到指定宽度
                // 在自定义格式中，第一列如果是数字列，使用特殊格式化：
                // 先右对齐到数据宽度，然后左对齐到列宽
                if self.use_custom_rules()
                    && i == 0
                    && column.align == Alignment::Right
                    && column.user_width.is_none()
                {
                    // 第一列数字列数据：先右对齐到数据宽度（7），然后左对齐到列宽
                    let data_width = 7; // PID 等数字列的数据宽度
                    let right_aligned = format!("{:>width$}", value, width = data_width);
                    let formatted = format!("{:<width$}", right_aligned, width = original_width);
                    out.push_str(&formatted);
                    printed_len = formatted.len();
                } else if self.use_custom_rules() && column.align == Alignment::Right {
                    // 其他右对齐列：右对齐到（列宽 - 1），然后添加 1 个尾随空格
                    let data_width = original_width.saturating_sub(1);
                    let formatted = format!("{:>width$} ", value, width = data_width);
                    out.push_str(&formatted);
                    printed_len = formatted.len();
                } else if column.align == Alignment::Right {
                    // 非自定义格式的右对齐列：右对齐到列宽
                    let formatted = format!("{:>width$}", value, width = effective_width);
                    out.push_str(&formatted);
                    printed_len = formatted.len();
                } else {
                    // 左对齐列：左对齐到列宽
                    let formatted = format!("{:<width$}", value, width = effective_width);
                    out.push_str(&formatted);
                    printed_len = formatted.len();
                }
            }
            
            // 更新溢出值
            if !self.use_custom_rules() && !use_embedded_spacing && original_width > 0 {
                overflow = overflow + printed_len as isize - original_width as isize;
            }
        }

        out
    }

    /// 格式化单个进程（带树形前缀）
    ///
    /// # 参数
    ///
    /// - `process`: 进程信息
    /// - `widths`: 列宽度列表
    /// - `prefix`: 树形前缀
    ///
    /// # 返回值
    ///
    /// 格式化后的进程行字符串
    pub fn format_process_with_prefix(
        &self,
        process: &ProcessInfo,
        widths: &[usize],
        prefix: &str,
    ) -> String {
        // 对于 UserOriented 格式，使用与 format_process 相同的格式化逻辑
        // 只是在命令列添加树形前缀
        if self.format_config.style == FormatStyle::UserOriented {
            return self.format_process_with_prefix_user_oriented(process, widths, prefix);
        }

        let mut parts = Vec::new();

        for (i, column) in self.columns.iter().enumerate() {
            let mut value = self.format_field(process, &column.specifier);
            let width = widths.get(i).copied().unwrap_or(column.width);

            // 对于命令列，添加树形前缀
            if column.is_command_column() && !prefix.is_empty() {
                value = format!("{}{}", prefix, value);
            }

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

    /// 格式化单个进程（带树形前缀）- UserOriented 格式专用
    ///
    /// 使用与 format_process 相同的 UserOriented 格式化逻辑，
    /// 只是在命令列添加树形前缀。
    fn format_process_with_prefix_user_oriented(
        &self,
        process: &ProcessInfo,
        widths: &[usize],
        prefix: &str,
    ) -> String {
        let mut out = String::new();

        for (i, column) in self.columns.iter().enumerate() {
            let mut value = self.format_field(process, &column.specifier);
            let width = widths.get(i).copied().unwrap_or(column.width);
            let is_last = i == self.columns.len() - 1;

            // 对于命令列，添加树形前缀
            if column.is_command_column() && !prefix.is_empty() {
                value = format!("{}{}", prefix, value);
            }

            if width == 0 {
                // 无限宽度列（如命令列）
                out.push_str(&value);
            } else if is_last {
                // 最后一列：不添加尾随空格
                match column.align {
                    Alignment::Right => out.push_str(&format!("{:>width$}", value, width = width)),
                    Alignment::Left => out.push_str(&value),
                }
            } else {
                // UserOriented 格式：每列有固定的数据宽度和后面的空格数
                // 根据列类型添加不同数量的空格
                match column.specifier {
                    FormatSpecifier::User | FormatSpecifier::Euser | FormatSpecifier::Ruser => {
                        // USER: 左对齐
                        // USER 列的宽度 = 16 - PID 位数
                        // 当 PID 是 1 位数时，USER 宽度是 15
                        // 当 PID 是 5 位数时，USER 宽度是 11
                        // 当 PID 是 6 位数时，USER 宽度是 10
                        let pid_value = self.format_field(process, &FormatSpecifier::Pid);
                        let pid_len = pid_value.len();
                        let user_width = 16_usize.saturating_sub(pid_len);
                        out.push_str(&format!("{:<width$}", value, width = user_width));
                    }
                    FormatSpecifier::Pid => {
                        // PID: 直接输出 PID 值，不需要额外的宽度
                        // 原生 ps 的行为：USER + PID 的总宽度是固定的 16 个字符
                        // USER 列的宽度已经根据 PID 长度调整过了
                        // PID 后面的空格数量取决于 %CPU 的长度
                        // 当 %CPU 是两位数（如 70.5）时，PID 后面只有 1 个空格
                        // 否则，PID 后面有 2 个空格
                        let pcpu_value = self.format_field(process, &FormatSpecifier::Pcpu);
                        let pcpu_len = pcpu_value.len();
                        let pid_trailing_spaces: usize = if pcpu_len >= 4 { 1 } else { 2 };
                        out.push_str(&format!("{}{}", value, " ".repeat(pid_trailing_spaces)));
                    }
                    FormatSpecifier::Pcpu => {
                        // %CPU: 右对齐到实际长度（最小 3 字符），后面的空格数量取决于 %MEM 的长度
                        // 当 %MEM 是 4 位数时，%CPU 后面只有 1 个空格
                        // 否则，%CPU 后面有 2 个空格
                        let pmem_value = self.format_field(process, &FormatSpecifier::Pmem);
                        let pmem_len = pmem_value.len();
                        let pcpu_len = value.len();
                        let pcpu_width = pcpu_len.max(3);
                        // 尾随空格数：%MEM >= 4 字符时为 1，否则为 2
                        let pcpu_trailing_spaces: usize = if pmem_len >= 4 { 1 } else { 2 };
                        out.push_str(&format!("{:>width$}{}", value, " ".repeat(pcpu_trailing_spaces), width = pcpu_width));
                    }
                    FormatSpecifier::Pmem => {
                        // %MEM: 右对齐到实际长度，后面 1 个空格
                        let pmem_len = value.len();
                        let pmem_width = pmem_len.max(3);
                        out.push_str(&format!("{:>width$} ", value, width = pmem_width));
                    }
                    FormatSpecifier::Vsz => {
                        // VSZ: 右对齐到指定宽度，后面 1 个空格
                        // 当 VSZ 长度大于 6 时，宽度会相应增加
                        let vsz_len = value.len();
                        let vsz_width = vsz_len.max(6);
                        out.push_str(&format!("{:>width$} ", value, width = vsz_width));
                    }
                    FormatSpecifier::Rss => {
                        // RSS: 右对齐到实际长度，后面 1 个空格
                        let rss_len = value.len();
                        let rss_width = rss_len.max(5);
                        out.push_str(&format!("{:>width$} ", value, width = rss_width));
                    }
                    FormatSpecifier::Tty => {
                        // TTY: 左对齐到指定宽度
                        // 当当前进程的 VSZ 长度大于 6 或 RSS 长度大于 5 时，
                        // TTY 列的宽度会相应减少以保持总宽度不变
                        // 计算当前进程的 VSZ 长度
                        let vsz_value = self.format_field(process, &FormatSpecifier::Vsz);
                        let vsz_len = vsz_value.len();
                        // 计算当前进程的 RSS 长度
                        let rss_value = self.format_field(process, &FormatSpecifier::Rss);
                        let rss_len = rss_value.len();
                        // TTY 列的实际宽度计算：
                        // 基础宽度 = 9
                        // 当 VSZ 长度超过 6 时，减少 (vsz_len - 6)
                        // 当 RSS 长度超过 5 时，减少 (rss_len - 5)
                        let mut tty_width = 9_usize;
                        if vsz_len > 6 {
                            tty_width = tty_width.saturating_sub(vsz_len - 6);
                        }
                        if rss_len > 5 {
                            tty_width = tty_width.saturating_sub(rss_len - 5);
                        }
                        out.push_str(&format!("{:<width$}", value, width = tty_width));
                    }
                    FormatSpecifier::Stat => {
                        // STAT: 左对齐 4 字符，后面 1 个空格
                        out.push_str(&format!("{:<4} ", value));
                    }
                    FormatSpecifier::Start => {
                        // START: 左对齐 5 字符，后面的空格数量取决于 TIME 的长度
                        // 当 TIME 是 5 位数时，START 后面只有 2 个空格
                        // 否则，START 后面有 3 个空格
                        let time_value = self.format_field(process, &FormatSpecifier::Time);
                        let time_len = time_value.len();
                        let start_trailing_spaces = if time_len >= 5 { 2 } else { 3 };
                        out.push_str(&format!("{:<5}{}", value, " ".repeat(start_trailing_spaces)));
                    }
                    FormatSpecifier::Time => {
                        // TIME: 右对齐到实际长度，后面 1 个空格
                        let time_len = value.len();
                        let time_width = time_len.max(4);
                        out.push_str(&format!("{:>width$} ", value, width = time_width));
                    }
                    _ => {
                        // 其他列：根据对齐方式对齐到列宽
                        match column.align {
                            Alignment::Right => {
                                out.push_str(&format!("{:>width$}", value, width = width))
                            }
                            Alignment::Left => {
                                out.push_str(&format!("{:<width$}", value, width = width))
                            }
                        }
                    }
                }
            }
        }

        out
    }

    /// 格式化单个字段
    ///
    /// # 参数
    ///
    /// - `process`: 进程信息
    /// - `specifier`: 格式说明符
    ///
    /// # 返回值
    ///
    /// 格式化后的字段值字符串
    fn format_field(&self, process: &ProcessInfo, specifier: &FormatSpecifier) -> String {
        match specifier {
            FormatSpecifier::Pid => {
                if process.hide_pid {
                    "-".to_string()
                } else {
                    process.pid.to_string()
                }
            }
            FormatSpecifier::Ppid => process.ppid.to_string(),
            FormatSpecifier::Pgid => process.pgid.to_string(),
            FormatSpecifier::Sid => process.sid.to_string(),
            FormatSpecifier::Tpgid => process.tpgid.to_string(),
            FormatSpecifier::Uid => process.uid.to_string(),
            FormatSpecifier::Ruid => process.uid.to_string(),
            FormatSpecifier::Euid => process.euid.to_string(),
            FormatSpecifier::User | FormatSpecifier::Euser | FormatSpecifier::Fuser => {
                if self.format_config.numeric {
                    process.euid.to_string()
                } else {
                    process.user.clone()
                }
            }
            FormatSpecifier::Ruser => {
                if self.format_config.numeric {
                    process.uid.to_string()
                } else {
                    process.real_user().to_string()
                }
            }
            FormatSpecifier::Gid => process.gid.to_string(),
            FormatSpecifier::Rgid => process.gid.to_string(),
            FormatSpecifier::Egid => process.egid.to_string(),
            FormatSpecifier::Group | FormatSpecifier::Egroup => {
                if self.format_config.numeric {
                    process.egid.to_string()
                } else {
                    process.group.clone()
                }
            }
            FormatSpecifier::Rgroup => {
                if self.format_config.numeric {
                    process.gid.to_string()
                } else {
                    process.real_group().to_string()
                }
            }
            FormatSpecifier::Tty => {
                if process.hide_tty {
                    "-".to_string()
                } else {
                    self.format_tty(process)
                }
            }
            FormatSpecifier::Stat => {
                if process.hide_stat {
                    "-".to_string()
                } else {
                    self.format_stat(process)
                }
            }
            FormatSpecifier::State => process.state.to_char().to_string(),
            FormatSpecifier::Time => self.format_cpu_time(process.cpu_time),
            FormatSpecifier::Etime => self.format_elapsed_time(process.start_time),
            FormatSpecifier::Stime => self.format_start_time(process.start_time),
            FormatSpecifier::Start => self.format_start_time(process.start_time),
            FormatSpecifier::Comm => {
                if process.hide_command {
                    "-".to_string()
                } else {
                    process.comm.clone()
                }
            }
            FormatSpecifier::Args | FormatSpecifier::CmdFull => {
                if process.hide_command {
                    "-".to_string()
                } else if self.format_config.show_env {
                    process.cmdline_with_environ()
                } else {
                    process.cmdline_string()
                }
            }
            FormatSpecifier::Cmd => {
                if process.hide_command {
                    "-".to_string()
                } else {
                    process.comm.clone()
                }
            }
            FormatSpecifier::Pcpu => {
                let pcpu = (process.cpu_percent * 10.0).trunc() / 10.0;
                format!("{:.1}", pcpu)
            }
            // %MEM 列：原生 ps 使用截断而不是四舍五入
            FormatSpecifier::Pmem => {
                let pmem = (process.mem_percent * 10.0).trunc() / 10.0;
                format!("{:.1}", pmem)
            }
            FormatSpecifier::Vsz => (process.vsize / 1024).to_string(),
            FormatSpecifier::Rss => (process.rss / 1024).to_string(),
            FormatSpecifier::Sz => (process.vsize / 4096).to_string(),
            FormatSpecifier::Nice => process.nice.to_string(),
            // PRI 列：直接显示 priority
            FormatSpecifier::Pri => process.priority.to_string(),
            FormatSpecifier::Nlwp => process.num_threads.to_string(),
            FormatSpecifier::Lwp => {
                // 如果 lwp 有值，使用它；否则使用 pid（对于 -T 选项显示 SPID）
                process
                    .lwp
                    .map_or_else(|| process.pid.to_string(), |l| l.to_string())
            }
            // WCHAN 列：原生 ps -l 格式截断为 6 字符
            FormatSpecifier::Wchan => {
                let wchan = process.wchan.as_deref().unwrap_or("-");
                if wchan.len() > 6 {
                    wchan[..6].to_string()
                } else {
                    wchan.to_string()
                }
            }
            FormatSpecifier::Flags => format!("{}", process.flags & 0xf),
            FormatSpecifier::C => self.format_c_value(process),
            FormatSpecifier::Cls => self.format_scheduling_class(process),
            FormatSpecifier::Psr => process.processor.map_or("-".to_string(), |p| p.to_string()),
            FormatSpecifier::Addr => "-".to_string(),
            // 信号掩码：16 位十六进制格式
            FormatSpecifier::Pending => format!("{:016x}", process.sig_pending),
            FormatSpecifier::Blocked => format!("{:016x}", process.sig_blocked),
            FormatSpecifier::Ignored => format!("{:016x}", process.sig_ignored),
            FormatSpecifier::Caught => format!("{:016x}", process.sig_caught),
            // 虚拟内存格式字段
            // TRS 以页为单位存储，需要转换为 KB（页大小 4096 字节）
            // DRS = VSZ - TRS（虚拟内存大小减去文本段大小）
            FormatSpecifier::Majflt => process.majflt.to_string(),
            FormatSpecifier::Trs => (process.trs * 4).to_string(),
            FormatSpecifier::Drs => {
                let vsz_kb = process.vsize / 1024;
                let trs_kb = process.trs * 4;
                vsz_kb.saturating_sub(trs_kb).to_string()
            }
        }
    }

    /// 格式化 TTY 名称
    fn format_tty(&self, process: &ProcessInfo) -> String {
        process.tty_name.as_deref().unwrap_or("?").to_string()
    }

    /// 格式化进程状态（STAT 列）
    ///
    /// 状态字符串包含主状态字符和附加标志：
    /// - 主状态：R(运行), S(睡眠), D(不可中断睡眠), Z(僵尸), T(停止), t(跟踪停止)
    /// - 附加标志（按原生 ps 顺序）：
    ///   - `s`: 会话领导者
    ///   - `L`: 有页面被锁定在内存中
    ///   - `<`: 高优先级（nice < 0）
    ///   - `N`: 低优先级（nice > 0）
    ///   - `l`: 多线程
    ///   - `+`: 前台进程组
    fn format_stat(&self, process: &ProcessInfo) -> String {
        let mut stat = String::new();
        stat.push(process.state.to_char());

        // 添加额外的状态标志（顺序与原生 ps S<sl 保持一致）
        // 顺序：< N L s l +

        if process.nice < 0 {
            stat.push('<'); // 高优先级
        } else if process.nice > 0 {
            stat.push('N'); // 低优先级
        }

        // 'L' 表示进程有页面被锁定在内存中
        if process.vm_lck > 0 {
            stat.push('L');
        }

        if process.is_session_leader() {
            stat.push('s'); // 会话领导者
        }

        if process.num_threads > 1 {
            stat.push('l'); // 多线程
        }

        // '+' 表示进程在前台进程组中（放在最后）
        // 当进程的进程组 ID 等于终端的前台进程组 ID 时
        if process.has_tty() && process.tpgid > 0 && process.pgid == process.tpgid {
            stat.push('+');
        }

        stat
    }

    /// 格式化 CPU 时间
    ///
    /// 格式：与原生 ps 一致
    /// - 用户导向格式（u）和 BSD 默认格式：M:SS（如 0:00, 59:59）
    /// - 其他格式：HH:MM:SS（如 00:00:00, 01:00:00）
    fn format_cpu_time(&self, ticks: u64) -> String {
        let total_seconds = ticks / self.hz;
        let hours = total_seconds / 3600;
        let minutes = (total_seconds % 3600) / 60;
        let seconds = total_seconds % 60;

        // 用户导向格式和 BSD 默认格式使用 M:SS 格式
        let use_short_format = self.format_config.style == FormatStyle::UserOriented
            || (self.format_config.style == FormatStyle::Default
                && self.format_config.show_all_tty_format)
            || self.format_config.style == FormatStyle::BsdJobs
            || self.format_config.style == FormatStyle::BsdLong
            || self.format_config.style == FormatStyle::Signal
            || self.format_config.style == FormatStyle::VirtualMemory;

        if use_short_format {
            if hours > 0 {
                format!("{}:{:02}:{:02}", hours, minutes, seconds)
            } else {
                format!("{}:{:02}", minutes, seconds)
            }
        } else {
            format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
        }
    }

    /// 格式化运行时间（ELAPSED）
    ///
    /// 格式：[[DD-]HH:]MM:SS
    fn format_elapsed_time(&self, start_time: u64) -> String {
        // 计算进程启动的 Unix 时间戳
        let process_start_unix = self.boot_time + (start_time / self.hz);

        // 获取当前时间
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        // 计算运行时间（秒）
        let elapsed = now.saturating_sub(process_start_unix);

        let days = elapsed / 86400;
        let hours = (elapsed % 86400) / 3600;
        let minutes = (elapsed % 3600) / 60;
        let seconds = elapsed % 60;

        if days > 0 {
            format!("{:02}-{:02}:{:02}:{:02}", days, hours, minutes, seconds)
        } else if hours > 0 {
            format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
        } else {
            format!("{:02}:{:02}", minutes, seconds)
        }
    }

    /// 格式化启动时间（STIME/START）
    ///
    /// 格式化进程启动时间
    ///
    /// 根据 procps-ng 的规则：
    /// - 如果是今天启动的，显示 HH:MM 格式
    /// - 如果不是今天但是今年启动的，显示 MmmDD 格式（如 Jan15）
    /// - 如果不是今年启动的，显示年份
    fn format_start_time(&self, start_time: u64) -> String {
        // 计算进程启动的 Unix 时间戳
        let process_start_unix = self.boot_time + (start_time / self.hz);

        // 使用 libc 获取进程启动的本地时间
        let start_timestamp = process_start_unix as libc::time_t;
        let mut start_tm: libc::tm = unsafe { std::mem::zeroed() };
        unsafe {
            libc::localtime_r(&start_timestamp, &mut start_tm);
        }

        // 获取当前本地时间
        let now_timestamp = unsafe { libc::time(std::ptr::null_mut()) };
        let mut now_tm: libc::tm = unsafe { std::mem::zeroed() };
        unsafe {
            libc::localtime_r(&now_timestamp, &mut now_tm);
        }

        // 判断是否是今天启动
        let is_today = start_tm.tm_year == now_tm.tm_year && start_tm.tm_yday == now_tm.tm_yday;

        // 判断是否是今年启动
        let is_this_year = start_tm.tm_year == now_tm.tm_year;

        if is_today {
            // 今天启动：显示 HH:MM
            format!("{:02}:{:02}", start_tm.tm_hour, start_tm.tm_min)
        } else if is_this_year {
            // 今年启动但不是今天：显示 MmmDD（如 Jan15）
            let month_names = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ];
            let month = month_names[start_tm.tm_mon as usize];
            format!("{}{:02}", month, start_tm.tm_mday)
        } else {
            // 不是今年启动：显示年份
            format!("{}", 1900 + start_tm.tm_year)
        }
    }

    /// 格式化 C 值（CPU 使用率整数）
    fn format_c_value(&self, process: &ProcessInfo) -> String {
        // C 值是 CPU 使用率的整数部分
        let c = process.cpu_percent as u32;
        if c > 99 {
            "99".to_string()
        } else {
            c.to_string()
        }
    }

    /// 格式化调度类
    fn format_scheduling_class(&self, process: &ProcessInfo) -> String {
        match process.policy {
            Some(0) => "TS".to_string(),  // SCHED_NORMAL/SCHED_OTHER
            Some(1) => "FF".to_string(),  // SCHED_FIFO
            Some(2) => "RR".to_string(),  // SCHED_RR
            Some(3) => "B".to_string(),   // SCHED_BATCH
            Some(5) => "IDL".to_string(), // SCHED_IDLE
            Some(6) => "DL".to_string(),  // SCHED_DEADLINE
            _ => "-".to_string(),
        }
    }

    /// 格式化进程树
    ///
    /// 以 ASCII 艺术树形式显示进程层级关系。
    ///
    /// # 参数
    ///
    /// - `processes`: 进程信息列表
    ///
    /// # 返回值
    ///
    /// 格式化后的进程树字符串
    pub fn format_forest(&self, processes: &[ProcessInfo]) -> String {
        let mut output = String::new();

        // 计算实际列宽
        let widths = self.calculate_widths(processes);

        // 输出表头
        if !self.output_config.no_headers {
            output.push_str(&self.format_header(&widths));
            output.push('\n');
        }

        // 构建进程树
        let tree = ProcessTree::build(processes, self.format_config.sort_roots_descending);

        // 根据模式选择前缀样式
        // -H 选项使用空格缩进，--forest 使用 ASCII 艺术
        let use_spaces = self.format_config.show_hierarchy && !self.format_config.show_forest;

        // 输出进程树
        for (process, prefix) in tree.iter_with_prefix(use_spaces) {
            output.push_str(&self.format_process_with_prefix(process, &widths, &prefix));
            output.push('\n');
        }

        output
    }
}

/// 进程树节点
struct ProcessTreeNode<'a> {
    /// 进程信息
    process: &'a ProcessInfo,
    /// 子进程列表
    children: Vec<ProcessTreeNode<'a>>,
    /// 是否是 PID 1 的直接子进程（用于特殊处理树形前缀）
    is_pid1_child: bool,
}

/// 进程树
struct ProcessTree<'a> {
    /// 根节点列表（没有父进程或父进程不在列表中的进程）
    roots: Vec<ProcessTreeNode<'a>>,
}

impl<'a> ProcessTree<'a> {
    /// 构建进程树
    fn build(processes: &'a [ProcessInfo], sort_descending: bool) -> Self {
        // 创建 PID 到进程的映射
        let pid_map: HashMap<i32, &ProcessInfo> = processes.iter().map(|p| (p.pid, p)).collect();

        // 创建 PPID 到子进程列表的映射
        let mut children_map: HashMap<i32, Vec<&ProcessInfo>> = HashMap::new();
        for process in processes {
            children_map.entry(process.ppid).or_default().push(process);
        }

        // 找出根进程（父进程不在列表中的进程）
        let mut roots: Vec<&ProcessInfo> = processes
            .iter()
            .filter(|p| !pid_map.contains_key(&p.ppid))
            .collect();

        // 排序根进程
        // 原生 ps 的排序规则：
        // 1. 内核线程（PGID=0 且 SID=0 且 PID > 1，如 kthreadd）优先
        // 2. 然后按 PID 升序排序
        // 这样 PID 2 (kthreadd) 会在 PID 1 (systemd) 之前输出
        if sort_descending {
            // BSD 风格排序：先按 PPID 倒序（将同一父进程的子进程分组），再按 PID 倒序
            roots.sort_by(|a, b| {
                a.ppid
                    .cmp(&b.ppid)
                    .reverse()
                    .then(a.pid.cmp(&b.pid).reverse())
            });
        } else {
            // 默认排序：内核线程优先，然后按 PID 升序
            roots.sort_by(|a, b| {
                // 判断是否是内核线程（PGID=0 且 SID=0 且 PID > 1）
                let a_is_kernel = a.pgid == 0 && a.sid == 0 && a.pid > 1;
                let b_is_kernel = b.pgid == 0 && b.sid == 0 && b.pid > 1;
                
                // 内核线程优先
                match (a_is_kernel, b_is_kernel) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.pid.cmp(&b.pid),
                }
            });
        }

        // 递归构建树
        let root_nodes: Vec<ProcessTreeNode> = roots
            .into_iter()
            .map(|p| Self::build_node(p, &children_map, sort_descending))
            .collect();

        Self { roots: root_nodes }
    }

    /// 递归构建树节点
    fn build_node(
        process: &'a ProcessInfo,
        children_map: &HashMap<i32, Vec<&'a ProcessInfo>>,
        sort_descending: bool,
    ) -> ProcessTreeNode<'a> {
        Self::build_node_with_parent(process, children_map, sort_descending, None)
    }

    /// 递归构建树节点（带父进程 PID）
    fn build_node_with_parent(
        process: &'a ProcessInfo,
        children_map: &HashMap<i32, Vec<&'a ProcessInfo>>,
        sort_descending: bool,
        parent_pid: Option<i32>,
    ) -> ProcessTreeNode<'a> {
        // 判断是否是 PID 1 的直接子进程
        let is_pid1_child = parent_pid == Some(1);

        let children: Vec<ProcessTreeNode> = children_map
            .get(&process.pid)
            .map(|kids| {
                let mut sorted_kids = kids.clone();
                // 同级子进程按 PID 排序
                if sort_descending {
                    sorted_kids.sort_by_key(|p| std::cmp::Reverse(p.pid));
                } else {
                    sorted_kids.sort_by_key(|p| p.pid);
                }
                sorted_kids
                    .into_iter()
                    .map(|p| Self::build_node_with_parent(p, children_map, sort_descending, Some(process.pid)))
                    .collect()
            })
            .unwrap_or_default();

        ProcessTreeNode { process, children, is_pid1_child }
    }

    /// 迭代进程树，返回进程和对应的树形前缀
    fn iter_with_prefix(&self, use_spaces: bool) -> Vec<(&'a ProcessInfo, String)> {
        let mut result = Vec::new();
        for (i, root) in self.roots.iter().enumerate() {
            let is_last = i == self.roots.len() - 1;
            Self::collect_with_prefix(root, "", is_last, true, use_spaces, &mut result);
        }
        result
    }

    /// 递归收集进程和前缀
    fn collect_with_prefix(
        node: &ProcessTreeNode<'a>,
        prefix: &str,
        is_last: bool,
        is_root: bool,
        use_spaces: bool,
        result: &mut Vec<(&'a ProcessInfo, String)>,
    ) {
        // 判断是否应该被视为"根进程"（不显示树形前缀）
        // 原生 ps 的行为：PID 1 的直接子进程被视为根进程，不显示树形前缀
        let treat_as_root = is_root || node.is_pid1_child;

        // 构建当前进程的前缀
        // -H 选项使用空格缩进（每级 2 个空格）
        // --forest 使用 ASCII 艺术树形字符
        let current_prefix = if treat_as_root {
            String::new()
        } else if use_spaces {
            // -H 模式：使用空格缩进
            prefix.to_string()
        } else {
            // --forest 模式：使用树形字符
            format!("{} \\_ ", prefix)
        };

        result.push((node.process, current_prefix));

        // 构建子进程的前缀
        let child_prefix = if treat_as_root {
            if use_spaces {
                "  ".to_string() // -H 模式：根进程的子进程缩进 2 个空格
            } else {
                String::new()
            }
        } else if use_spaces {
            // -H 模式：每级增加 2 个空格
            format!("{}  ", prefix)
        } else if is_last {
            // 如果当前节点是最后一个，它的子节点不需要继承竖线
            format!("{}    ", prefix)
        } else {
            // 如果当前节点不是最后一个，它的子节点需要继承竖线
            // 使用 " |  " (空格+竖线+2空格) 以便竖线与上一级的 ` \_` 中的 `\` 对齐
            format!("{} |  ", prefix)
        };

        // 递归处理子进程
        for (i, child) in node.children.iter().enumerate() {
            let child_is_last = i == node.children.len() - 1;
            Self::collect_with_prefix(
                child,
                &child_prefix,
                child_is_last,
                false,
                use_spaces,
                result,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ProcessState;

    fn create_test_process(pid: i32, comm: &str, user: &str) -> ProcessInfo {
        ProcessInfo {
            pid,
            ppid: 1,
            pgid: pid,
            sid: pid,
            uid: 1000,
            euid: 1000,
            gid: 1000,
            egid: 1000,
            user: user.to_string(),
            group: "users".to_string(),
            state: ProcessState::Running,
            nice: 0,
            priority: 20,
            start_time: 0,
            cpu_time: 100,
            cpu_percent: 1.5,
            vsize: 1024 * 1024,
            rss: 512 * 1024,
            mem_percent: 0.5,
            tty_name: Some("pts/0".to_string()),
            comm: comm.to_string(),
            cmdline: vec![comm.to_string()],
            num_threads: 1,
            ..Default::default()
        }
    }

    #[test]
    fn test_formatter_new_default() {
        let format_config = FormatConfig::default();
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config);
        assert!(formatter.is_ok());
    }

    #[test]
    fn test_formatter_new_custom_format() {
        let format_config = FormatConfig {
            style: FormatStyle::Custom,
            custom_format: Some("pid,comm,args".to_string()),
            ..Default::default()
        };
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config);
        assert!(formatter.is_ok());

        let formatter = formatter.unwrap();
        assert_eq!(formatter.columns().len(), 3);
    }

    #[test]
    fn test_formatter_invalid_format() {
        let format_config = FormatConfig {
            style: FormatStyle::Custom,
            custom_format: Some("invalid_specifier".to_string()),
            ..Default::default()
        };
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config);
        assert!(formatter.is_err());
    }

    #[test]
    fn test_format_header() {
        let format_config = FormatConfig::default();
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();

        let widths = vec![7, 8, 8, 15];
        let header = formatter.format_header(&widths);

        assert!(header.contains("PID"));
        assert!(header.contains("TTY"));
        assert!(header.contains("TIME"));
        assert!(header.contains("CMD"));
    }

    #[test]
    fn test_format_process() {
        let format_config = FormatConfig::default();
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();

        let process = create_test_process(1234, "bash", "testuser");
        let widths = vec![5, 8, 8, 15];
        let line = formatter.format_process(&process, &widths);

        assert!(line.contains("1234"));
        assert!(line.contains("pts/0"));
        assert!(line.contains("bash"));
    }

    #[test]
    fn test_format_no_headers() {
        let format_config = FormatConfig::default();
        let output_config = OutputConfig {
            no_headers: true,
            ..Default::default()
        };
        let formatter = Formatter::new(format_config, output_config).unwrap();

        let processes = vec![create_test_process(1234, "bash", "testuser")];
        let output = formatter.format(&processes);

        // 不应该包含表头
        assert!(!output.contains("PID"));
        // 应该包含进程数据
        assert!(output.contains("1234"));
    }

    #[test]
    fn test_bsd_user_oriented_header_snapshot() {
        let format_config = FormatConfig {
            style: FormatStyle::UserOriented,
            ..Default::default()
        };
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();

        let mut widths: Vec<usize> = formatter.columns().iter().map(|c| c.width).collect();
        if let Some(last) = formatter.columns().last() {
            if last.is_command_column() {
                if let Some(w) = widths.last_mut() {
                    *w = 0;
                }
            }
        }

        let header = formatter.format_header(&widths);
        assert_eq!(
            header,
            "USER         PID %CPU %MEM    VSZ   RSS TTY      STAT START   TIME COMMAND"
        );
    }

    #[test]
    fn test_bsd_jobs_header_snapshot() {
        let format_config = FormatConfig {
            style: FormatStyle::BsdJobs,
            ..Default::default()
        };
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();
        let mut widths: Vec<usize> = formatter.columns().iter().map(|c| c.width).collect();
        if let Some(w) = widths.last_mut() {
            *w = 0;
        }
        let header = formatter.format_header(&widths);
        assert!(header.contains("PID"));
        assert!(header.contains("PGID"));
        assert!(header.contains("SID"));
        assert!(header.contains("TTY"));
        assert!(header.contains("STAT"));
        assert!(header.contains("TIME"));
        assert!(header.contains("COMMAND"));
    }

    #[test]
    fn test_bsd_long_header_snapshot() {
        let format_config = FormatConfig {
            style: FormatStyle::BsdLong,
            ..Default::default()
        };
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();
        let mut widths: Vec<usize> = formatter.columns().iter().map(|c| c.width).collect();
        if let Some(w) = widths.last_mut() {
            *w = 0;
        }
        let header = formatter.format_header(&widths);
        // BSD 长格式表头：F   UID     PID    PPID PRI  NI    VSZ   RSS WCHAN  STAT TTY        TIME COMMAND
        assert!(header.contains("F"));
        assert!(header.contains("STAT"));
        assert!(header.contains("UID"));
        assert!(header.contains("PID"));
        assert!(header.contains("PPID"));
        assert!(header.contains("PRI"));
        assert!(header.contains("NI"));
        assert!(header.contains("VSZ"));
        assert!(header.contains("RSS"));
        assert!(header.contains("WCHAN"));
        assert!(header.contains("TTY"));
        assert!(header.contains("TIME"));
        assert!(header.contains("COMMAND"));
    }

    #[test]
    fn test_format_multiple_processes() {
        let format_config = FormatConfig::default();
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();

        let processes = vec![
            create_test_process(1, "init", "root"),
            create_test_process(1234, "bash", "testuser"),
            create_test_process(5678, "vim", "testuser"),
        ];
        let output = formatter.format(&processes);

        // 应该包含表头和所有进程
        assert!(output.contains("PID"));
        assert!(output.contains("init"));
        assert!(output.contains("bash"));
        assert!(output.contains("vim"));
    }

    #[test]
    fn test_format_thread_placeholder_default() {
        let format_config = FormatConfig::default();
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();

        let mut thread = create_test_process(1234, "bash", "testuser");
        thread.is_thread = true;
        thread.lwp = Some(1235);
        thread.cpu_time = 0;
        // 线程应该隐藏 PID、TTY 和命令（显示为 -）
        thread.hide_pid = true;
        thread.hide_tty = true;
        thread.hide_command = true;

        // 使用实际的列宽计算
        let widths = formatter.calculate_widths(&[thread.clone()]);
        let line = formatter.format_process(&thread, &widths);

        assert!(line.contains("00:00:00"));
        assert!(line.contains("-"));
        assert!(!line.contains("1234"));
        assert!(!line.contains("pts/0"));
        assert!(!line.contains("bash"));
    }
    #[test]
    fn test_column_from_specifier() {
        let column = Column::from_specifier(FormatSpecifier::Pid);
        assert_eq!(column.header, "PID");
        assert_eq!(column.width, 5); // 原生 ps 默认宽度为 5
        assert_eq!(column.align, Alignment::Right);
    }

    #[test]
    fn test_column_with_custom_header() {
        let column =
            Column::from_specifier(FormatSpecifier::Pid).with_header("PROCESS_ID".to_string());
        assert_eq!(column.display_header(), "PROCESS_ID");
    }

    #[test]
    fn test_parse_format_string_comma_separated() {
        let columns = Formatter::parse_format_string("pid,comm,args").unwrap();
        assert_eq!(columns.len(), 3);
        assert_eq!(columns[0].specifier, FormatSpecifier::Pid);
        assert_eq!(columns[1].specifier, FormatSpecifier::Comm);
        assert_eq!(columns[2].specifier, FormatSpecifier::Args);
    }

    #[test]
    fn test_parse_format_string_space_separated() {
        let columns = Formatter::parse_format_string("pid comm args").unwrap();
        assert_eq!(columns.len(), 3);
    }

    #[test]
    fn test_parse_format_string_with_custom_header() {
        let columns = Formatter::parse_format_string("pid=PID,comm=COMMAND").unwrap();
        assert_eq!(columns.len(), 2);
        assert_eq!(columns[0].custom_header, Some("PID".to_string()));
        assert_eq!(columns[1].custom_header, Some("COMMAND".to_string()));
    }

    #[test]
    fn test_format_cpu_time() {
        let format_config = FormatConfig::default();
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();

        // 100 ticks at 100 Hz = 1 second
        let time = formatter.format_cpu_time(100);
        assert_eq!(time, "00:00:01");

        // 3661 * 100 ticks = 1 hour, 1 minute, 1 second
        let time = formatter.format_cpu_time(366100);
        assert_eq!(time, "01:01:01");
    }

    #[test]
    fn test_format_stat() {
        let format_config = FormatConfig::default();
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();

        // 运行中的进程
        let process = ProcessInfo {
            state: ProcessState::Running,
            nice: 0,
            pid: 1234,
            sid: 1000,
            pgid: 1234,
            num_threads: 1,
            ..Default::default()
        };
        let stat = formatter.format_stat(&process);
        assert!(stat.starts_with('R'));

        // 高优先级进程
        let process = ProcessInfo {
            state: ProcessState::Sleeping,
            nice: -5,
            ..Default::default()
        };
        let stat = formatter.format_stat(&process);
        assert!(stat.contains('<'));

        // 低优先级进程
        let process = ProcessInfo {
            state: ProcessState::Sleeping,
            nice: 10,
            ..Default::default()
        };
        let stat = formatter.format_stat(&process);
        assert!(stat.contains('N'));

        // 会话领导者
        let process = ProcessInfo {
            state: ProcessState::Sleeping,
            pid: 1234,
            sid: 1234,
            ..Default::default()
        };
        let stat = formatter.format_stat(&process);
        assert!(stat.contains('s'));

        // 多线程进程
        let process = ProcessInfo {
            state: ProcessState::Sleeping,
            num_threads: 4,
            ..Default::default()
        };
        let stat = formatter.format_stat(&process);
        assert!(stat.contains('l'));
    }

    #[test]
    fn test_format_forest() {
        let format_config = FormatConfig {
            show_forest: true,
            ..Default::default()
        };
        let output_config = OutputConfig::default();
        let formatter = Formatter::new(format_config, output_config).unwrap();

        // 创建父子进程关系
        let parent = ProcessInfo {
            pid: 1,
            ppid: 0,
            comm: "init".to_string(),
            cmdline: vec!["init".to_string()],
            ..Default::default()
        };
        let child = ProcessInfo {
            pid: 100,
            ppid: 1,
            comm: "bash".to_string(),
            cmdline: vec!["bash".to_string()],
            ..Default::default()
        };

        let processes = vec![parent, child];
        let output = formatter.format_forest(&processes);

        // 应该包含树形结构
        assert!(output.contains("init"));
        assert!(output.contains("bash"));
    }
}
