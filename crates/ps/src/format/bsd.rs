//! BSD 输出风格模块：列布局与渲染逻辑
//!
//! - BSD 简表（`j`/BSD job 控制格式的近似）：显示 PID/TTY/STAT/TIME + COMMAND
//! - BSD 长表：在默认列基础上加入 VSZ/RSS/WCHAN 等资源列
//! - BSD 长表（含 CLS）：在长表上额外展示调度类 CLS
//!
//! 兼容性策略：列宽、对齐与分隔严格复现原生 procps-ng；命令体在 BSD 样式下按屏幕宽度截断。
//! 其中 VSZ 与 RSS 两列之间按上游实现紧邻排列（不插入空格），以保证输出对齐一致。
use super::layout::{
    cmd_body, display_stat, fit_end, flags_sum, Align, CellSpec, Formatter, LayoutSpec, Style,
};
use super::Row;
// BSD 简表的列规格：右对齐 PID，TTY/STAT 左对齐，TIME 右对齐。
// 宽度取值与上游一致，保证固定列宽下的对齐效果。
const BSD_A_SPECS: [CellSpec; 4] = [
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 8,
        align: Align::Left,
    },
    CellSpec {
        width: 4,
        align: Align::Left,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
];
// 列分隔符：各列之间插入单个空格。
const BSD_A_SEPS: [&str; 3] = [" ", " ", " "];
/// BSD 简表布局（PID/TTY/STAT/TIME + COMMAND）
pub const BSD_A: LayoutSpec = LayoutSpec {
    specs: &BSD_A_SPECS,
    seps: &BSD_A_SEPS,
};
// BSD 长表的列规格：包含 F/UID/PID/PPID/PRI/NI/VSZ/RSS/WCHAN/STAT/TTY/TIME。
// WCHAN/STAT/TTY 左对齐，数值型列右对齐，宽度按上游固定值。
const BSD_LONG_SPECS: [CellSpec; 12] = [
    CellSpec {
        width: 1,
        align: Align::Right,
    },
    CellSpec {
        width: 5,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 3,
        align: Align::Right,
    },
    CellSpec {
        width: 3,
        align: Align::Right,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
    CellSpec {
        width: 6,
        align: Align::Left,
    },
    CellSpec {
        width: 4,
        align: Align::Left,
    },
    CellSpec {
        width: 8,
        align: Align::Left,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
];
// 列分隔符：除 VSZ 与 RSS 两列紧邻外，其余列之间插入单个空格。
// 空字符串位置对应 VSZ→RSS，以复原上游的无空格间隔。
const BSD_LONG_SEPS: [&str; 11] = [" ", " ", " ", " ", " ", " ", "", " ", " ", " ", " "];
/// BSD 长表布局（含 VSZ/RSS/WCHAN 等）
pub const BSD_LONG: LayoutSpec = LayoutSpec {
    specs: &BSD_LONG_SPECS,
    seps: &BSD_LONG_SEPS,
};
// BSD 长表（含 CLS）的列规格：在长表基础上加入 CLS 列。
const BSD_LONG_C_SPECS: [CellSpec; 13] = [
    CellSpec {
        width: 1,
        align: Align::Right,
    },
    CellSpec {
        width: 5,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 7,
        align: Align::Right,
    },
    CellSpec {
        width: 3,
        align: Align::Left,
    },
    CellSpec {
        width: 3,
        align: Align::Right,
    },
    CellSpec {
        width: 3,
        align: Align::Right,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
    CellSpec {
        width: 6,
        align: Align::Left,
    },
    CellSpec {
        width: 4,
        align: Align::Left,
    },
    CellSpec {
        width: 8,
        align: Align::Left,
    },
    CellSpec {
        width: 6,
        align: Align::Right,
    },
];
// 同样在 VSZ 与 RSS 两列之间不插入空格，其余均为单个空格分隔。
const BSD_LONG_C_SEPS: [&str; 12] = [" ", " ", " ", " ", " ", " ", "", " ", " ", " ", " ", " "];
/// BSD 长表布局（含调度类 CLS）
pub const BSD_LONG_C: LayoutSpec = LayoutSpec {
    specs: &BSD_LONG_C_SPECS,
    seps: &BSD_LONG_C_SEPS,
};

pub const BSD_A_HDRS: [&str; 4] = ["PID", "TTY", "STAT", "TIME"];
pub const BSD_LONG_HDRS: [&str; 12] = [
    "F", "UID", "PID", "PPID", "PRI", "NI", "VSZ", "RSS", "WCHAN", "STAT", "TTY", "TIME",
];
pub const BSD_LONG_C_HDRS: [&str; 13] = [
    "F", "UID", "PID", "PPID", "CLS", "PRI", "NI", "VSZ", "RSS", "WCHAN", "STAT", "TTY", "TIME",
];

// BSD 风格统一在尾部拼接 "COMMAND"，并启用截断以适配终端列宽。
pub const BSD_A_STYLE: Style = Style {
    spec: &BSD_A,
    labels: &BSD_A_HDRS,
    tail: "COMMAND",
    truncate: true,
};
pub const BSD_LONG_STYLE: Style = Style {
    spec: &BSD_LONG,
    labels: &BSD_LONG_HDRS,
    tail: "COMMAND",
    truncate: true,
};
pub const BSD_LONG_C_STYLE: Style = Style {
    spec: &BSD_LONG_C,
    labels: &BSD_LONG_C_HDRS,
    tail: "COMMAND",
    truncate: true,
};

/// 打印 BSD 简表（PID/TTY/STAT/TIME + COMMAND）
pub(crate) struct BsdAFormatter;

impl Formatter for BsdAFormatter {
    fn style(&self) -> &Style {
        &BSD_A_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        // PID/TTY/STAT/TIME：STAT 缺失时显示为空字符串，保持与上游一致。
        let mut v = Vec::with_capacity(4);
        v.push(r.pid.to_string());
        v.push(r.tty.clone());
        v.push(display_stat(r));
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        // 命令体优先完整命令行，否则使用短命令。
        cmd_body(r)
    }
}

pub(crate) static BSD_A_FORMATTER: BsdAFormatter = BsdAFormatter;

/// 打印 BSD 长表（含 VSZ/RSS/WCHAN 等）
pub(crate) struct BsdLongFormatter;

impl Formatter for BsdLongFormatter {
    fn style(&self) -> &Style {
        &BSD_LONG_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        // F 列由 flags 汇总；WCHAN 尾截断到 6 字符；其余数值列按固定宽度右对齐。
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let pri_disp = r.pri.unwrap_or(0);
        let ni = r.ni.unwrap_or(0);
        let vsz = r.vsz_kib.unwrap_or(0);
        let rss = r.rss_kib.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        let mut v = Vec::with_capacity(12);
        v.push(flags_sum(r.flags).to_string());
        v.push(uid.to_string());
        v.push(r.pid.to_string());
        v.push(ppid.to_string());
        v.push(pri_disp.to_string());
        v.push(ni.to_string());
        v.push(vsz.to_string());
        v.push(rss.to_string());
        v.push(w);
        v.push(display_stat(r));
        v.push(r.tty.clone());
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        // 命令体遵循 BSD 截断策略，由样式控制。
        cmd_body(r)
    }
}

pub(crate) static BSD_LONG_FORMATTER: BsdLongFormatter = BsdLongFormatter;

/// 打印 BSD 长表（含调度类 CLS）
pub(crate) struct BsdLongCFormatter;

impl Formatter for BsdLongCFormatter {
    fn style(&self) -> &Style {
        &BSD_LONG_C_STYLE
    }
    fn values(&self, r: &Row) -> Vec<String> {
        // 在长表基础上加入 CLS 列；其余处理与长表一致。
        let uid = r.uid.unwrap_or(0);
        let ppid = r.ppid.unwrap_or(0);
        let cls = r.cls.as_deref().unwrap_or("-");
        let pri_disp = r.pri.unwrap_or(0);
        let ni = r.ni.unwrap_or(0);
        let vsz = r.vsz_kib.unwrap_or(0);
        let rss = r.rss_kib.unwrap_or(0);
        let w = fit_end(r.wchan.as_deref().unwrap_or("-"), 6);
        let mut v = Vec::with_capacity(13);
        v.push(flags_sum(r.flags).to_string());
        v.push(uid.to_string());
        v.push(r.pid.to_string());
        v.push(ppid.to_string());
        v.push(cls.to_string());
        v.push(pri_disp.to_string());
        v.push(ni.to_string());
        v.push(vsz.to_string());
        v.push(rss.to_string());
        v.push(w);
        v.push(display_stat(r));
        v.push(r.tty.clone());
        v.push(r.time.clone());
        v
    }
    fn body(&self, r: &Row) -> String {
        cmd_body(r)
    }
}

pub(crate) static BSD_LONG_C_FORMATTER: BsdLongCFormatter = BsdLongCFormatter;
