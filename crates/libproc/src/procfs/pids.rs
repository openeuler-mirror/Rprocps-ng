//! procfs::pids 模块：进程与线程信息采集
//!
//! 设计：
//! - 读取/解析分层：`read_*_raw` 仅做 I/O，`parse_*` 为纯解析
//! - 统一任务标识：`TaskId` 统一进程/线程的访问入口
//! - 兼容性优先：字段与路径严格对齐原生 procps-ng
//!
use crate::compat;
use crate::errors::{Error, Result};
use std::path::PathBuf;

/// 统一任务标识：进程或线程（任务）
///
/// 用法示例：
/// ```rust,no_run
/// use libproc::procfs::{TaskId, read_stat_for};
/// let task = TaskId::Proc(1);
/// let stat = read_stat_for(&task).unwrap();
/// assert!(stat.num_threads >= 1);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TaskId {
    Proc(i32),
    Thread { pid: i32, tid: i32 },
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Process {
    pub pid: i32,
}

/// 枚举系统中的所有进程 PID（按数值升序）
pub fn list_pids() -> Result<Vec<i32>> {
    let rd = std::fs::read_dir("/proc").map_err(|e| Error::IoPath {
        source: e,
        path: "/proc".to_string(),
    })?;
    let mut v: Vec<i32> = Vec::new();
    for ent in rd {
        let ent = ent.map_err(|_| Error::Io)?;
        let ft = ent.file_type().map_err(|_| Error::Io)?;
        if !ft.is_dir() {
            continue;
        }
        let name = ent.file_name();
        let s = name.to_string_lossy();
        if let Some(pid) = parse_pid_name(&s) {
            v.push(pid);
        }
    }
    v.sort_unstable();
    Ok(v)
}

/// 返回进程句柄列表，便于调用进程级读取函数
pub fn processes() -> Result<Vec<Process>> {
    let pids = list_pids()?;
    Ok(pids.into_iter().map(|pid| Process { pid }).collect())
}

impl Process {
    fn base(&self) -> PathBuf {
        PathBuf::from(format!("/proc/{}", self.pid))
    }

    /// 读取进程名 `/proc/<pid>/comm`
    pub fn read_comm(&self) -> Result<String> {
        let path = self.base().join("comm");
        let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath {
            source: e,
            path: path.to_string_lossy().into(),
        })?;
        Ok(parse_comm_str(&s))
    }

    /// 读取原始 stat 文本 `/proc/<pid>/stat`
    pub fn read_stat(&self) -> Result<String> {
        let path = self.base().join("stat");
        let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath {
            source: e,
            path: path.to_string_lossy().into(),
        })?;
        Ok(s)
    }

    /// 读取进程状态 `/proc/<pid>/status`
    pub fn read_status(&self) -> Result<String> {
        let path = self.base().join("status");
        let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath {
            source: e,
            path: path.to_string_lossy().into(),
        })?;
        Ok(s)
    }

    pub fn read_cmdline(&self) -> Result<Vec<String>> {
        let path = self.base().join("cmdline");
        let b = std::fs::read(&path).map_err(|e| Error::IoPath {
            source: e,
            path: path.to_string_lossy().into(),
        })?;
        Ok(parse_cmdline_bytes(&b))
    }
}

pub fn parse_cmdline_bytes(b: &[u8]) -> Vec<String> {
    if b.is_empty() {
        return Vec::new();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut start: usize = 0;
    for i in 0..b.len() {
        if b[i] == 0 {
            if i > start {
                parts.push(String::from_utf8_lossy(&b[start..i]).to_string());
            }
            start = i + 1;
        }
    }
    if start < b.len() {
        parts.push(String::from_utf8_lossy(&b[start..]).to_string());
    }
    parts
}

pub fn parse_comm_str(s: &str) -> String {
    s.trim_end_matches('\n').to_string()
}

pub fn parse_pid_name(s: &str) -> Option<i32> {
    s.parse::<i32>().ok()
}

/// 需要采集的字段项定义
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PidItem {
    Pid,
    Ppid,
    TtyNr,
    UtimeTicks,
    StimeTicks,
    StarttimeTicks,
    Session,
    Comm,
    Cmdline,
    Euid,
    Ruid,
    Rgid,
    Egid,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FetchType {
    Next,
}

/// 进程采集迭代器的状态（实现 `Iterator<Item=PidsStack>`）
#[derive(Clone, Debug, Default)]
pub struct PidsInfo {
    pub items: Vec<PidItem>,
    pub pids: Vec<i32>,
    pub idx: usize,
}

/// 单个进程/线程的一次采集结果
#[derive(Clone, Debug, Default)]
pub struct PidsStack {
    pub pid: i32,
    pub lwp: Option<i32>,
    pub nlwp: Option<i32>,
    pub pri: Option<i32>,
    pub ni: Option<i32>,
    pub flags: Option<i32>,
    pub vsize_bytes: Option<u64>,
    pub wchan: Option<String>,
    pub wchan_addr: Option<String>,
    pub state_char: Option<char>,
    pub ppid: Option<i32>,
    pub tty_nr: Option<i32>,
    pub utime_ticks: Option<u64>,
    pub stime_ticks: Option<u64>,
    pub cutime_ticks: Option<u64>,
    pub cstime_ticks: Option<u64>,
    pub starttime_ticks: Option<u64>,
    pub session: Option<i32>,
    pub stat: Option<String>,
    pub comm: Option<String>,
    pub cmdline: Option<Vec<String>>,
    pub time_fmt: Option<String>,
    pub tty_name: Option<String>,
    pub euid: Option<u32>,
    pub ruid: Option<u32>,
    pub rgid: Option<u32>,
    pub egid: Option<u32>,
}

pub fn pids_new(items: &[PidItem]) -> PidsInfo {
    let pids = list_pids().unwrap_or_default();
    PidsInfo {
        items: items.to_vec(),
        pids,
        idx: 0,
    }
}

pub fn pids_new_from_list(items: &[PidItem], list: &[i32]) -> PidsInfo {
    PidsInfo {
        items: items.to_vec(),
        pids: list.to_vec(),
        idx: 0,
    }
}

/// 线程采集迭代器的状态（实现 `Iterator<Item=PidsStack>`）
#[derive(Clone, Debug, Default)]
pub struct ThreadsInfo {
    pub items: Vec<PidItem>,
    pub pairs: Vec<(i32, i32)>,
    pub idx: usize,
}

/// 枚举所有线程 `(pid, tid)` 并创建迭代器
pub fn threads_new(items: &[PidItem]) -> ThreadsInfo {
    let mut pairs: Vec<(i32, i32)> = Vec::new();
    let pids = list_pids().unwrap_or_default();
    for pid in pids {
        let path = format!("/proc/{}/task", pid);
        if let Ok(rd) = std::fs::read_dir(&path) {
            for ent in rd.flatten() {
                let ft = match ent.file_type() {
                    Ok(f) => f,
                    Err(_) => continue,
                };
                if !ft.is_dir() {
                    continue;
                }
                let name = ent.file_name();
                let s = name.to_string_lossy();
                if let Some(tid) = parse_pid_name(&s) {
                    pairs.push((pid, tid));
                }
            }
        }
    }
    pairs.sort_unstable();
    ThreadsInfo {
        items: items.to_vec(),
        pairs,
        idx: 0,
    }
}

impl Iterator for PidsInfo {
    type Item = PidsStack;
    fn next(&mut self) -> Option<Self::Item> {
        pids_get(self, FetchType::Next)
    }
}

impl Iterator for ThreadsInfo {
    type Item = PidsStack;
    fn next(&mut self) -> Option<Self::Item> {
        threads_get(self, FetchType::Next)
    }
}

pub fn threads_get(info: &mut ThreadsInfo, fetch: FetchType) -> Option<PidsStack> {
    match fetch {
        FetchType::Next => {
            if info.idx >= info.pairs.len() {
                return None;
            }
            let (pid, tid) = info.pairs[info.idx];
            info.idx += 1;
            let mut st = PidsStack {
                pid,
                ..Default::default()
            };
            st.lwp = Some(tid);
            let need_stat = info.items.iter().any(|i| {
                matches!(
                    i,
                    PidItem::TtyNr
                        | PidItem::UtimeTicks
                        | PidItem::StimeTicks
                        | PidItem::StarttimeTicks
                        | PidItem::Session
                        | PidItem::Ppid
                )
            });
            if need_stat {
                let mut si_task_opt: Option<StatInfo> = None;
                if let Ok(si_task) = read_task_stat(pid, tid) {
                    si_task_opt = Some(si_task);
                }
                if let Ok(si_proc) = read_proc_stat(pid) {
                    st.nlwp = Some(si_proc.num_threads);
                    st.pri = Some(si_proc.priority);
                    st.ni = Some(si_proc.nice);
                    st.flags = Some(si_proc.flags);
                    st.vsize_bytes = Some(si_proc.vsize_bytes);
                    st.state_char = Some(si_proc.state);
                    if info.items.iter().any(|i| matches!(i, PidItem::Ppid)) {
                        st.ppid = Some(si_proc.ppid);
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::TtyNr)) {
                        st.tty_nr = Some(si_proc.tty_nr);
                    }
                    if let Some(si_task) = si_task_opt.as_ref() {
                        if info.items.iter().any(|i| matches!(i, PidItem::UtimeTicks)) {
                            st.utime_ticks = Some(si_task.utime_ticks);
                        }
                        if info.items.iter().any(|i| matches!(i, PidItem::StimeTicks)) {
                            st.stime_ticks = Some(si_task.stime_ticks);
                        }
                        if info
                            .items
                            .iter()
                            .any(|i| matches!(i, PidItem::StarttimeTicks))
                        {
                            st.starttime_ticks = Some(si_task.starttime_ticks);
                        }
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::Session)) {
                        st.session = Some(si_proc.session);
                    }
                    st.time_fmt = compute_time_fmt(st.utime_ticks, st.stime_ticks, &info.items);
                    if info.items.iter().any(|i| matches!(i, PidItem::TtyNr)) {
                        st.tty_name = derive_tty_name_for(pid, st.tty_nr);
                    }
                    let has_tty = has_tty(st.tty_nr, &st.tty_name);
                    st.stat = Some(stat_string(&si_proc, pid, has_tty, st.session));
                }
                if let Ok(w) = read_proc_wchan(pid) {
                    st.wchan = w;
                }
            }
            if info.items.iter().any(|i| matches!(i, PidItem::Comm)) {
                if let Ok(c) = read_task_comm(pid, tid) {
                    st.comm = Some(c);
                }
            }
            if info.items.iter().any(|i| matches!(i, PidItem::Cmdline)) {
                if let Ok(v) = read_proc_cmdline(pid) {
                    st.cmdline = Some(v);
                }
            }
            if info.items.iter().any(|i| {
                matches!(
                    i,
                    PidItem::Euid | PidItem::Ruid | PidItem::Rgid | PidItem::Egid
                )
            }) {
                if let Ok(status) = read_task_status(pid, tid) {
                    let (ruid, euid, rgid, egid) = extract_ids_from_status(&status);
                    if info.items.iter().any(|i| matches!(i, PidItem::Ruid)) {
                        st.ruid = ruid;
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::Euid)) {
                        st.euid = euid;
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::Rgid)) {
                        st.rgid = rgid;
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::Egid)) {
                        st.egid = egid;
                    }
                }
            }
            Some(st)
        }
    }
}

/// 列出某进程的所有线程 TID（按数值升序）
pub fn list_task_tids(pid: i32) -> Result<Vec<i32>> {
    let path = format!("/proc/{}/task", pid);
    let mut v: Vec<i32> = Vec::new();
    let rd = std::fs::read_dir(&path).map_err(|e| Error::IoPath {
        source: e,
        path: path.clone(),
    })?;
    for ent in rd {
        let ent = ent.map_err(|_| Error::Io)?;
        let ft = ent.file_type().map_err(|_| Error::Io)?;
        if !ft.is_dir() {
            continue;
        }
        let name = ent.file_name();
        let s = name.to_string_lossy();
        if let Some(tid) = parse_pid_name(&s) {
            v.push(tid);
        }
    }
    v.sort_unstable();
    Ok(v)
}

pub fn thread_stack_for(pid: i32, tid: i32, items: &[PidItem]) -> Option<PidsStack> {
    let mut st = PidsStack {
        pid,
        ..Default::default()
    };
    st.lwp = Some(tid);
    let need_stat = items.iter().any(|i| {
        matches!(
            i,
            PidItem::TtyNr
                | PidItem::UtimeTicks
                | PidItem::StimeTicks
                | PidItem::StarttimeTicks
                | PidItem::Session
                | PidItem::Ppid
        )
    });
    if need_stat {
        let mut si_task_opt: Option<StatInfo> = None;
        if let Ok(si_task) = read_task_stat(pid, tid) {
            si_task_opt = Some(si_task);
        }
        if let Ok(si_proc) = read_proc_stat(pid) {
            st.nlwp = Some(si_proc.num_threads);
            st.pri = Some(si_proc.priority);
            st.ni = Some(si_proc.nice);
            if items.iter().any(|i| matches!(i, PidItem::Ppid)) {
                st.ppid = Some(si_proc.ppid);
            }
            if items.iter().any(|i| matches!(i, PidItem::TtyNr)) {
                st.tty_nr = Some(si_proc.tty_nr);
            }
            if let Some(si_task) = si_task_opt.as_ref() {
                if items.iter().any(|i| matches!(i, PidItem::UtimeTicks)) {
                    st.utime_ticks = Some(si_task.utime_ticks);
                }
                if items.iter().any(|i| matches!(i, PidItem::StimeTicks)) {
                    st.stime_ticks = Some(si_task.stime_ticks);
                }
                if items.iter().any(|i| matches!(i, PidItem::StarttimeTicks)) {
                    st.starttime_ticks = Some(si_task.starttime_ticks);
                }
            }
            if items.iter().any(|i| matches!(i, PidItem::Session)) {
                st.session = Some(si_proc.session);
            }
            if items
                .iter()
                .any(|i| matches!(i, PidItem::UtimeTicks | PidItem::StimeTicks))
            {
                let ut = st.utime_ticks.unwrap_or(0);
                let stt = st.stime_ticks.unwrap_or(0);
                st.time_fmt = Some(compat::format_cputime_ticks(ut, stt));
            }
            if items.iter().any(|i| matches!(i, PidItem::TtyNr)) {
                if let Ok(name) = read_proc_tty_name(pid) {
                    st.tty_name = name;
                }
                if st.tty_name.is_none() {
                    if let Some(nr) = st.tty_nr {
                        st.tty_name = tty_name_from_nr(nr);
                    }
                }
            }
            let has_tty = match (st.tty_nr, &st.tty_name) {
                (Some(n), _) if n != 0 => true,
                (_, Some(_)) => true,
                _ => false,
            };
            st.stat = Some(stat_string(&si_proc, pid, has_tty, st.session));
        }
    }
    if items.iter().any(|i| matches!(i, PidItem::Comm)) {
        if let Ok(c) = read_task_comm(pid, tid) {
            st.comm = Some(c);
        }
    }
    if items.iter().any(|i| matches!(i, PidItem::Cmdline)) {
        if let Ok(v) = read_proc_cmdline(pid) {
            st.cmdline = Some(v);
        }
    }
    if items.iter().any(|i| {
        matches!(
            i,
            PidItem::Euid | PidItem::Ruid | PidItem::Rgid | PidItem::Egid
        )
    }) {
        if let Ok(status) = read_task_status(pid, tid) {
            for line in status.lines() {
                if let Some(rest) = line.strip_prefix("Uid:") {
                    let toks: Vec<&str> = rest.split_whitespace().collect();
                    if !toks.is_empty() {
                        if let Ok(r) = toks[0].parse::<u32>() {
                            st.ruid = Some(r);
                        }
                    }
                    if toks.len() >= 2 {
                        if let Ok(e) = toks[1].parse::<u32>() {
                            st.euid = Some(e);
                        }
                    }
                }
                if let Some(rest) = line.strip_prefix("Gid:") {
                    let toks: Vec<&str> = rest.split_whitespace().collect();
                    if !toks.is_empty() {
                        if let Ok(r) = toks[0].parse::<u32>() {
                            st.rgid = Some(r);
                        }
                    }
                    if toks.len() >= 2 {
                        if let Ok(e) = toks[1].parse::<u32>() {
                            st.egid = Some(e);
                        }
                    }
                }
            }
        }
    }
    Some(st)
}

pub fn read_task_stat(pid: i32, tid: i32) -> Result<StatInfo> {
    let s = read_task_stat_raw(pid, tid)?;
    parse_stat_str(&s)
}

pub fn read_task_status(pid: i32, tid: i32) -> Result<String> {
    let path = format!("/proc/{}/task/{}/status", pid, tid);
    let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath { source: e, path })?;
    Ok(s)
}

pub fn read_task_comm(pid: i32, tid: i32) -> Result<String> {
    let path = format!("/proc/{}/task/{}/comm", pid, tid);
    let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath { source: e, path })?;
    let mut comm = parse_comm_str(&s);
    if is_zombie_task(pid, tid) {
        comm.push_str(" <defunct>");
    }
    Ok(comm)
}

pub fn read_proc_wchan(pid: i32) -> Result<Option<String>> {
    match std::fs::read_to_string(format!("/proc/{}/wchan", pid)) {
        Ok(s) => {
            let t = s.trim();
            if t.is_empty() || t == "0" || t == "-" {
                Ok(Some("-".to_string()))
            } else {
                Ok(Some(t.to_string()))
            }
        }
        Err(_) => Ok(Some("-".to_string())),
    }
}

pub fn pids_get(info: &mut PidsInfo, fetch: FetchType) -> Option<PidsStack> {
    match fetch {
        FetchType::Next => {
            if info.idx >= info.pids.len() {
                return None;
            }
            let pid = info.pids[info.idx];
            info.idx += 1;
            let mut st = PidsStack {
                pid,
                ..Default::default()
            };
            let need_stat = info.items.iter().any(|i| {
                matches!(
                    i,
                    PidItem::TtyNr
                        | PidItem::UtimeTicks
                        | PidItem::StimeTicks
                        | PidItem::StarttimeTicks
                        | PidItem::Session
                        | PidItem::Ppid
                )
            });
            if need_stat {
                if let Ok(si) = read_proc_stat(pid) {
                    st.pri = Some(si.priority);
                    st.ni = Some(si.nice);
                    st.flags = Some(si.flags);
                    st.vsize_bytes = Some(si.vsize_bytes);
                    st.state_char = Some(si.state);
                    if info.items.iter().any(|i| matches!(i, PidItem::Ppid)) {
                        st.ppid = Some(si.ppid);
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::TtyNr)) {
                        st.tty_nr = Some(si.tty_nr);
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::UtimeTicks)) {
                        st.utime_ticks = Some(si.utime_ticks);
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::StimeTicks)) {
                        st.stime_ticks = Some(si.stime_ticks);
                    }
                    // child times are useful for cumulative output; set them unconditionally
                    st.cutime_ticks = Some(si.cutime_ticks);
                    st.cstime_ticks = Some(si.cstime_ticks);
                    if info
                        .items
                        .iter()
                        .any(|i| matches!(i, PidItem::StarttimeTicks))
                    {
                        st.starttime_ticks = Some(si.starttime_ticks);
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::Session)) {
                        st.session = Some(si.session);
                    }
                    st.time_fmt = compute_time_fmt(st.utime_ticks, st.stime_ticks, &info.items);
                    if info.items.iter().any(|i| matches!(i, PidItem::TtyNr)) {
                        st.tty_name = derive_tty_name_for(pid, st.tty_nr);
                    }
                    let has_tty = has_tty(st.tty_nr, &st.tty_name);
                    st.stat = Some(stat_string(&si, pid, has_tty, st.session));
                    st.wchan_addr = si.wchan_addr.clone();
                }
                if let Ok(w) = read_proc_wchan(pid) {
                    st.wchan = w;
                }
            }
            if info.items.iter().any(|i| matches!(i, PidItem::Comm)) {
                if let Ok(c) = read_proc_comm(pid) {
                    st.comm = Some(c);
                }
            }
            if info.items.iter().any(|i| matches!(i, PidItem::Cmdline)) {
                if let Ok(v) = read_proc_cmdline(pid) {
                    st.cmdline = Some(v);
                }
            }
            if info.items.iter().any(|i| {
                matches!(
                    i,
                    PidItem::Euid | PidItem::Ruid | PidItem::Rgid | PidItem::Egid
                )
            }) {
                if let Ok(status) = read_proc_status(pid) {
                    let (ruid, euid, rgid, egid) = extract_ids_from_status(&status);
                    if info.items.iter().any(|i| matches!(i, PidItem::Ruid)) {
                        st.ruid = ruid;
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::Euid)) {
                        st.euid = euid;
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::Rgid)) {
                        st.rgid = rgid;
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::Egid)) {
                        st.egid = egid;
                    }
                }
            }
            if info.items.iter().any(|i| matches!(i, PidItem::Pid)) {
                let _ = st.pid;
            }
            Some(st)
        }
    }
}

pub fn tty_name_from_nr(tty_nr: i32) -> Option<String> {
    if tty_nr == 0 {
        return None;
    }
    let dev = tty_nr as u64;
    let major = (dev >> 8) & 0xfff;
    let minor = (dev & 0xff) | ((dev >> 12) & 0xfffff00);
    if major == 136 {
        Some(format!("pts/{}", minor))
    } else if major == 4 {
        Some(format!("tty{}", minor))
    } else {
        None
    }
}

#[derive(Clone, Debug, Default)]
pub struct StatInfo {
    pub state: char,
    pub ppid: i32,
    pub pgrp: i32,
    pub tpgid: i32,
    pub tty_nr: i32,
    pub flags: i32,
    pub utime_ticks: u64,
    pub stime_ticks: u64,
    pub cutime_ticks: u64,
    pub cstime_ticks: u64,
    pub starttime_ticks: u64,
    pub session: i32,
    pub priority: i32,
    pub nice: i32,
    pub num_threads: i32,
    pub vsize_bytes: u64,
    pub wchan_addr: Option<String>,
}

pub fn read_proc_stat(pid: i32) -> Result<StatInfo> {
    let s = read_proc_stat_raw(pid)?;
    parse_stat_str(&s)
}

/// 解析 `/proc/<pid>/stat` 文本到 `StatInfo`
pub fn parse_stat_str(s: &str) -> Result<StatInfo> {
    let close = match s.rfind(')') {
        Some(i) => i,
        None => {
            return Err(Error::ParseField {
                field: "comm_close_paren".to_string(),
                message: None,
            })
        }
    };
    let rest = s[close + 1..].trim_start();
    let toks: Vec<&str> = rest.split_whitespace().collect();
    if toks.len() < 20 {
        return Err(Error::ParseField {
            field: "stat.fields".to_string(),
            message: Some(format!("len={}", toks.len())),
        });
    }
    let state = toks[0].chars().next().ok_or(Error::ParseField {
        field: "state".to_string(),
        message: None,
    })?;
    let ppid = toks[1].parse::<i32>().map_err(|e| Error::ParseField {
        field: "ppid".to_string(),
        message: Some(e.to_string()),
    })?;
    let pgrp = toks[2].parse::<i32>().map_err(|e| Error::ParseField {
        field: "pgrp".to_string(),
        message: Some(e.to_string()),
    })?;
    let session = toks[3].parse::<i32>().map_err(|e| Error::ParseField {
        field: "session".to_string(),
        message: Some(e.to_string()),
    })?;
    let tty_nr = toks[4].parse::<i32>().map_err(|e| Error::ParseField {
        field: "tty_nr".to_string(),
        message: Some(e.to_string()),
    })?;
    let tpgid = toks[5].parse::<i32>().map_err(|e| Error::ParseField {
        field: "tpgid".to_string(),
        message: Some(e.to_string()),
    })?;
    let flags = toks[6].parse::<i32>().map_err(|e| Error::ParseField {
        field: "flags".to_string(),
        message: Some(e.to_string()),
    })?;
    let utime_ticks = toks[11].parse::<u64>().map_err(|e| Error::ParseField {
        field: "utime_ticks".to_string(),
        message: Some(e.to_string()),
    })?;
    let stime_ticks = toks[12].parse::<u64>().map_err(|e| Error::ParseField {
        field: "stime_ticks".to_string(),
        message: Some(e.to_string()),
    })?;
    let cutime_ticks = toks
        .get(13)
        .and_then(|x| x.parse::<u64>().ok())
        .unwrap_or(0);
    let cstime_ticks = toks
        .get(14)
        .and_then(|x| x.parse::<u64>().ok())
        .unwrap_or(0);
    let starttime_ticks = toks[19].parse::<u64>().map_err(|e| Error::ParseField {
        field: "starttime_ticks".to_string(),
        message: Some(e.to_string()),
    })?;
    let priority = toks[15].parse::<i32>().map_err(|e| Error::ParseField {
        field: "priority".to_string(),
        message: Some(e.to_string()),
    })?;
    let nice = toks[16].parse::<i32>().map_err(|e| Error::ParseField {
        field: "nice".to_string(),
        message: Some(e.to_string()),
    })?;
    let num_threads = toks[17].parse::<i32>().map_err(|e| Error::ParseField {
        field: "num_threads".to_string(),
        message: Some(e.to_string()),
    })?;
    let vsize_bytes = toks
        .get(20)
        .and_then(|x| x.parse::<u64>().ok())
        .unwrap_or(0);
    let wchan_addr = toks.get(32).map(|x| x.to_string());
    Ok(StatInfo {
        state,
        ppid,
        pgrp,
        tpgid,
        tty_nr,
        flags,
        utime_ticks,
        stime_ticks,
        cutime_ticks,
        cstime_ticks,
        starttime_ticks,
        session,
        priority,
        nice,
        num_threads,
        vsize_bytes,
        wchan_addr,
    })
}

fn stat_string(si: &StatInfo, pid: i32, has_tty: bool, session: Option<i32>) -> String {
    let mut s = String::new();
    let base = si.state;
    s.push(base);
    if si.nice < 0 {
        s.push('<');
    }
    if si.nice > 0 {
        s.push('N');
    }
    if let Ok(status) = read_proc_status(pid) {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmLck:") {
                let digits: String = rest.chars().filter(|c| c.is_ascii_digit()).collect();
                if let Ok(val) = digits.parse::<u64>() {
                    if val > 0 {
                        s.push('L');
                    }
                }
                break;
            }
        }
    }
    if let Some(sess) = session {
        if sess == pid {
            s.push('s');
        }
    }
    if has_tty && si.tpgid >= 0 && si.tpgid == si.pgrp {
        s.push('+');
    }
    if si.num_threads > 1 {
        s.push('l');
    }
    s
}

pub fn read_proc_status(pid: i32) -> Result<String> {
    let path = format!("/proc/{}/status", pid);
    let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath { source: e, path })?;
    Ok(s)
}

pub fn read_proc_statm(pid: i32) -> Result<String> {
    let path = format!("/proc/{}/statm", pid);
    let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath { source: e, path })?;
    Ok(s)
}

pub fn read_proc_cmdline(pid: i32) -> Result<Vec<String>> {
    let b = read_proc_cmdline_bytes(pid)?;
    Ok(parse_cmdline_bytes(&b))
}

pub fn read_proc_environ(pid: i32) -> Result<Vec<String>> {
    let b = read_proc_environ_bytes(pid)?;
    Ok(parse_cmdline_bytes(&b))
}

pub fn read_proc_comm(pid: i32) -> Result<String> {
    let path = format!("/proc/{}/comm", pid);
    let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath { source: e, path })?;
    let mut comm = parse_comm_str(&s);
    if is_zombie_pid(pid) {
        comm.push_str(" <defunct>");
    }
    Ok(comm)
}

/// 读取 `/proc/<pid>/stat` 原始文本，不做解析
pub fn read_proc_stat_raw(pid: i32) -> Result<String> {
    let path = format!("/proc/{}/stat", pid);
    let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath { source: e, path })?;
    Ok(s)
}

/// 读取 `/proc/<pid>/task/<tid>/stat` 原始文本，不做解析
pub fn read_task_stat_raw(pid: i32, tid: i32) -> Result<String> {
    let path = format!("/proc/{}/task/{}/stat", pid, tid);
    let s = std::fs::read_to_string(&path).map_err(|e| Error::IoPath { source: e, path })?;
    Ok(s)
}

/// 读取 `/proc/<pid>/cmdline` 原始字节，不做解析
pub fn read_proc_cmdline_bytes(pid: i32) -> Result<Vec<u8>> {
    let path = format!("/proc/{}/cmdline", pid);
    let b = std::fs::read(&path).map_err(|e| Error::IoPath { source: e, path })?;
    Ok(b)
}

/// 读取 `/proc/<pid>/environ` 原始字节，不做解析
pub fn read_proc_environ_bytes(pid: i32) -> Result<Vec<u8>> {
    let path = format!("/proc/{}/environ", pid);
    let b = std::fs::read(&path).map_err(|e| Error::IoPath { source: e, path })?;
    Ok(b)
}

/// `/proc/<pid>/statm` 解析后的结构化信息（单位：页）
#[derive(Clone, Debug, Default)]
pub struct StatmInfo {
    pub size_pages: u64,
    pub resident_pages: u64,
    pub shared_pages: u64,
    pub text_pages: u64,
    pub lib_pages: u64,
    pub data_pages: u64,
    pub dt: u64,
}

/// 解析 `/proc/<pid>/statm` 字符串为 `StatmInfo`
pub fn parse_statm_str(s: &str) -> Result<StatmInfo> {
    let mut it = s.split_whitespace();
    let size_pages = it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let resident_pages = it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let shared_pages = it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let text_pages = it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let lib_pages = it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let data_pages = it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let dt = it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    Ok(StatmInfo {
        size_pages,
        resident_pages,
        shared_pages,
        text_pages,
        lib_pages,
        data_pages,
        dt,
    })
}

/// 读取并解析 `/proc/<pid>/statm` 为结构化信息
pub fn read_proc_statm_info(pid: i32) -> Result<StatmInfo> {
    let s = read_proc_statm(pid)?;
    parse_statm_str(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cmdline_bytes_basic() {
        let b = b"bash\0-c\0echo\0";
        let v = parse_cmdline_bytes(b);
        assert_eq!(v, vec!["bash", "-c", "echo"]);
    }

    #[test]
    fn test_tty_name_from_nr_major4_minor1() {
        let dev = (4 << 8) | 1;
        let s = tty_name_from_nr(dev);
        assert_eq!(s, Some("tty1".to_string()));
    }

    #[test]
    fn test_tty_name_from_nr_major136_minor3() {
        let dev = (136 << 8) | 3;
        let s = tty_name_from_nr(dev);
        assert_eq!(s, Some("pts/3".to_string()));
    }

    #[test]
    fn test_parse_statm_str_basic() {
        let s = "100 20 5 10 0 15 7";
        let m = parse_statm_str(s).unwrap();
        assert_eq!(m.size_pages, 100);
        assert_eq!(m.resident_pages, 20);
        assert_eq!(m.shared_pages, 5);
        assert_eq!(m.text_pages, 10);
        assert_eq!(m.lib_pages, 0);
        assert_eq!(m.data_pages, 15);
        assert_eq!(m.dt, 7);
    }

    #[test]
    fn test_parse_stat_str_basic() {
        let rest = "R 1 2 3 1025 5 6 0 0 0 0 11 12 13 14 15 16 17 0 19 1048576 0 0 0 0 0 0 0 0 0 0 0 wchan_val";
        let s = format!("1234 (bash) {}", rest);
        let si = parse_stat_str(&s).unwrap();
        assert_eq!(si.state, 'R');
        assert_eq!(si.ppid, 1);
        assert_eq!(si.pgrp, 2);
        assert_eq!(si.session, 3);
        assert_eq!(si.tty_nr, 1025);
        assert_eq!(si.tpgid, 5);
        assert_eq!(si.flags, 6);
        assert_eq!(si.utime_ticks, 11);
        assert_eq!(si.stime_ticks, 12);
        assert_eq!(si.cutime_ticks, 13);
        assert_eq!(si.cstime_ticks, 14);
        assert_eq!(si.priority, 15);
        assert_eq!(si.nice, 16);
        assert_eq!(si.num_threads, 17);
        assert_eq!(si.starttime_ticks, 19);
        assert_eq!(si.vsize_bytes, 1048576);
        assert_eq!(si.wchan_addr, Some("wchan_val".to_string()));
    }

    #[test]
    fn test_parse_stat_str_error_close_paren() {
        let s = "1234 bash R 1 2 3 0 0 0 0 0 11 12 13 14 15 16 17 0 19 0";
        let err = parse_stat_str(&s).unwrap_err();
        match err {
            Error::ParseField { field, .. } => assert_eq!(field, "comm_close_paren"),
            _ => panic!("unexpected error variant"),
        }
    }
}

pub fn read_proc_tty_name(pid: i32) -> Result<Option<String>> {
    for fd in [0, 1, 2] {
        let link = format!("/proc/{}/fd/{}", pid, fd);
        if let Ok(p) = std::fs::read_link(&link) {
            let s = p.to_string_lossy();
            if s.starts_with("/dev/") && s != "/dev/null" {
                return Ok(Some(s.to_string()));
            }
        }
    }
    Ok(None)
}

fn is_zombie_pid(pid: i32) -> bool {
    match read_proc_status(pid) {
        Ok(status) => status
            .lines()
            .find_map(|line| {
                line.strip_prefix("State:")
                    .map(|rest| rest.trim_start().starts_with('Z'))
            })
            .unwrap_or(false),
        Err(_) => match std::fs::read_to_string(format!("/proc/{}/stat", pid)) {
            Ok(stat) => {
                let close = stat.rfind(')').unwrap_or(0);
                let rest = stat[close + 1..].trim_start();
                rest.chars().next().map(|ch| ch == 'Z').unwrap_or(false)
            }
            Err(_) => false,
        },
    }
}

fn is_zombie_task(pid: i32, tid: i32) -> bool {
    match read_task_status(pid, tid) {
        Ok(status) => status
            .lines()
            .find_map(|line| {
                line.strip_prefix("State:")
                    .map(|rest| rest.trim_start().starts_with('Z'))
            })
            .unwrap_or(false),
        Err(_) => match std::fs::read_to_string(format!("/proc/{}/task/{}/stat", pid, tid)) {
            Ok(stat) => {
                let close = stat.rfind(')').unwrap_or(0);
                let rest = stat[close + 1..].trim_start();
                rest.chars().next().map(|ch| ch == 'Z').unwrap_or(false)
            }
            Err(_) => false,
        },
    }
}

fn compute_time_fmt(
    utime_ticks: Option<u64>,
    stime_ticks: Option<u64>,
    items: &[PidItem],
) -> Option<String> {
    if items
        .iter()
        .any(|i| matches!(i, PidItem::UtimeTicks | PidItem::StimeTicks))
    {
        let ut = utime_ticks.unwrap_or(0);
        let stt = stime_ticks.unwrap_or(0);
        Some(compat::format_cputime_ticks(ut, stt))
    } else {
        None
    }
}

fn derive_tty_name_for(pid: i32, tty_nr: Option<i32>) -> Option<String> {
    if let Ok(Some(n)) = read_proc_tty_name(pid) {
        return Some(n);
    }
    if let Some(nr) = tty_nr {
        return tty_name_from_nr(nr);
    }
    None
}

pub fn read_stat_for(task: &TaskId) -> Result<StatInfo> {
    match *task {
        TaskId::Proc(pid) => read_proc_stat(pid),
        TaskId::Thread { pid, tid } => read_task_stat(pid, tid),
    }
}

pub fn read_status_for(task: &TaskId) -> Result<String> {
    match *task {
        TaskId::Proc(pid) => read_proc_status(pid),
        TaskId::Thread { pid, tid } => read_task_status(pid, tid),
    }
}

pub fn read_comm_for(task: &TaskId) -> Result<String> {
    match *task {
        TaskId::Proc(pid) => read_proc_comm(pid),
        TaskId::Thread { pid, tid } => read_task_comm(pid, tid),
    }
}

pub fn read_cmdline_for(task: &TaskId) -> Result<Vec<String>> {
    match *task {
        TaskId::Proc(pid) => read_proc_cmdline(pid),
        TaskId::Thread { pid, .. } => read_proc_cmdline(pid),
    }
}

fn has_tty(tty_nr: Option<i32>, tty_name: &Option<String>) -> bool {
    match (tty_nr, tty_name) {
        (Some(n), _) if n != 0 => true,
        (_, Some(_)) => true,
        _ => false,
    }
}

fn extract_ids_from_status(status: &str) -> (Option<u32>, Option<u32>, Option<u32>, Option<u32>) {
    let mut ruid: Option<u32> = None;
    let mut euid: Option<u32> = None;
    let mut rgid: Option<u32> = None;
    let mut egid: Option<u32> = None;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let toks: Vec<&str> = rest.split_whitespace().collect();
            if !toks.is_empty() {
                if let Ok(r) = toks[0].parse::<u32>() {
                    ruid = Some(r);
                }
            }
            if toks.len() >= 2 {
                if let Ok(e) = toks[1].parse::<u32>() {
                    euid = Some(e);
                }
            }
        }
        if let Some(rest) = line.strip_prefix("Gid:") {
            let toks: Vec<&str> = rest.split_whitespace().collect();
            if !toks.is_empty() {
                if let Ok(r) = toks[0].parse::<u32>() {
                    rgid = Some(r);
                }
            }
            if toks.len() >= 2 {
                if let Ok(e) = toks[1].parse::<u32>() {
                    egid = Some(e);
                }
            }
        }
    }
    (ruid, euid, rgid, egid)
}
